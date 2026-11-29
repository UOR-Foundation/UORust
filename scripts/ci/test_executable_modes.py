"""#66: every script a workflow, the Justfile or another script runs by its
path is tracked executable, so a runner never stops at `Permission denied`
(exit 126, as core and std did at scripts/ci/land-register.sh).

A literal `scripts/**.sh` path that starts a command needs the executable bit
in the index (what a checkout writes) and on the file in this tree; one run
through `bash`/`sh` (but not `bash -c PATH`, which executes it) or sourced
with `source`/`.` does not. Comment lines are not commands. The sources are
the workflows, the Justfile, every script under scripts/ and the git hooks in
scripts/hooks/ (core.hooksPath). The oracle reads only literal paths in those
sources: a path assembled at run time, or one a Python script runs, is
outside what it can see.
"""

import os
import pathlib
import re
import stat
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCES = [".github/workflows/*.yml", "Justfile", ":(glob)scripts/**/*.sh", "scripts/hooks/*"]
# A path not preceded by a word, path or variable character, so
# `$WORK/scripts/x.sh` and `foo/scripts/x.sh` are not it, optionally after an
# interpreter and its options other than -c, or after `source` or `.`.
REFERENCE = re.compile(
    r"(?<![\w./$-])("
    r"(?:bash|sh)\s+(?:-(?![A-Za-z]*c)[A-Za-z]+\s+|-o\s+\w+\s+|--[a-z][a-z-]*\s+)*"
    r"|(?<![\w./-])(?:source|\.)\s+"
    r")?(?:\./)?(scripts/[A-Za-z0-9_./-]+\.sh)\b"
)
SAFE = re.compile(r"scripts/(?:[A-Za-z0-9_-][A-Za-z0-9_.-]*/)*[A-Za-z0-9_-][A-Za-z0-9_.-]*\.sh")


def git(repo, *args):
    return subprocess.run(["git", *args], cwd=repo, check=True, capture_output=True, text=True).stdout


def direct(text):
    """The script paths `text` runs directly, outside comment lines."""
    found = set()
    for line in text.splitlines():
        if line.lstrip().startswith("#"):
            continue
        for match in REFERENCE.finditer(line):
            if not match.group(1):
                found.add(match.group(2))
    return found


def refusals(repo):
    """Each reason `repo`'s direct script references are not runnable, and how
    many references were judged. No workflow or no reference is a refusal:
    a closure that lacks the sources would otherwise pass unseen."""
    repo = pathlib.Path(repo)
    sources = git(repo, "ls-files", "-z", "--", *SOURCES).split("\0")
    sources = [path for path in sources if path]
    out = []
    if not any(path.startswith(".github/workflows/") for path in sources):
        out.append("no tracked workflow under .github/workflows/")
    modes = {}
    for line in git(repo, "ls-files", "-s", "-z").split("\0"):
        if line:
            meta, path = line.split("\t", 1)
            modes[path] = meta.split()[0]
    references = {}
    for source in sources:
        for path in direct((repo / source).read_text(encoding="utf-8")):
            references.setdefault(path, set()).add(source)
    if not references:
        out.append("no direct script reference found")
    for path, where in sorted(references.items()):
        by = ", ".join(sorted(where))
        if not SAFE.fullmatch(path) or ".." in path.split("/"):
            out.append(f"{path}: not a plain repository path (in {by})")
            continue
        mode = modes.get(path)
        if mode is None:
            out.append(f"{path}: not tracked (in {by})")
            continue
        if mode != "100755":
            out.append(f"{path}: tracked as {mode}, not 100755 (in {by})")
        file = repo / path
        info = os.lstat(file) if os.path.lexists(file) else None
        if info is None or not stat.S_ISREG(info.st_mode):
            out.append(f"{path}: not a regular file in this tree (in {by})")
        elif not info.st_mode & stat.S_IXUSR:
            out.append(f"{path}: not executable in this tree (in {by})")
    return out, len(references)


class Tree(unittest.TestCase):
    def test_this_tree(self):
        out, judged = refusals(ROOT)
        self.assertEqual(out, [])
        # Workflows run eleven distinct scripts by path; fewer means the
        # sources were not all read.
        self.assertGreaterEqual(judged, 11)


class Fixtures(unittest.TestCase):
    def repo(self, files, modes=None, workflow=True):
        root = pathlib.Path(self.enterContext(tempfile.TemporaryDirectory()))
        git(root, "init", "-q")
        if workflow:
            files = {".github/workflows/w.yml": files.pop("w", "on: push\n"), **files}
        for path, text in files.items():
            (root / path).parent.mkdir(parents=True, exist_ok=True)
            (root / path).write_text(text)
        for path in files:
            mode = (modes or {}).get(path, 0o755 if path.endswith(".sh") else 0o644)
            (root / path).chmod(mode)
        git(root, "add", "-A")
        return root

    def test_direct_and_interpreted(self):
        root = self.repo(
            {
                "w": "steps:\n  - run: scripts/ci/a.sh x\n  - run: bash scripts/ci/b.sh\n  - run: scripts/ci/sdk.sh 'cargo b && scripts/mir/c.sh'\n",
                "scripts/ci/a.sh": "",
                "scripts/ci/b.sh": "",
                "scripts/ci/sdk.sh": "",
                "scripts/mir/c.sh": "",
            },
            {"scripts/ci/b.sh": 0o644},
        )
        self.assertEqual(refusals(root), ([], 3))

    def test_interpreter_options(self):
        root = self.repo(
            {
                "w": "run: bash -c scripts/ci/a.sh\nrun: sh -ec scripts/ci/b.sh\nrun: bash -o pipefail scripts/ci/c.sh\nrun: . scripts/ci/d.sh && source scripts/ci/e.sh\n",
                **{f"scripts/ci/{n}.sh": "" for n in "abcde"},
            },
            {f"scripts/ci/{n}.sh": 0o644 for n in "abcde"},
        )
        out, judged = refusals(root)
        self.assertEqual(judged, 2)
        self.assertEqual([line.split(":")[0] for line in out], ["scripts/ci/a.sh", "scripts/ci/a.sh", "scripts/ci/b.sh", "scripts/ci/b.sh"])

    def test_git_hook_is_a_source(self):
        root = self.repo({"scripts/hooks/pre-push": "scripts/mir/gate.sh\n", "scripts/mir/gate.sh": ""}, {"scripts/mir/gate.sh": 0o644})
        out, _ = refusals(root)
        self.assertEqual(out[0], "scripts/mir/gate.sh: tracked as 100644, not 100755 (in scripts/hooks/pre-push)")

    def test_comment_is_not_a_command(self):
        root = self.repo({"w": "# (scripts/ci/a.sh)\nrun: scripts/ci/b.sh\n", "scripts/ci/a.sh": "", "scripts/ci/b.sh": ""}, {"scripts/ci/a.sh": 0o644})
        self.assertEqual(refusals(root), ([], 1))

    def test_index_mode(self):
        root = self.repo({"w": "run: scripts/ci/a.sh\n", "scripts/ci/a.sh": ""}, {"scripts/ci/a.sh": 0o644})
        out, _ = refusals(root)
        self.assertEqual(len(out), 2)
        self.assertIn("tracked as 100644, not 100755", out[0])
        self.assertIn("not executable in this tree", out[1])

    def test_worktree_mode(self):
        root = self.repo({"w": "run: scripts/ci/a.sh\n", "scripts/ci/a.sh": ""})
        (root / "scripts/ci/a.sh").chmod(0o644)
        out, _ = refusals(root)
        self.assertEqual(len(out), 1)
        self.assertIn("not executable in this tree", out[0])

    def test_missing_and_untracked(self):
        root = self.repo({"w": "run: scripts/ci/gone.sh\n"})
        out, _ = refusals(root)
        self.assertEqual(out, ["scripts/ci/gone.sh: not tracked (in .github/workflows/w.yml)"])

    def test_symlink(self):
        root = self.repo({"w": "run: scripts/ci/a.sh\n", "scripts/ci/real.sh": ""})
        os.symlink("real.sh", root / "scripts/ci/a.sh")
        git(root, "add", "-A")
        out, _ = refusals(root)
        self.assertTrue(any("not 100755" in line for line in out), out)
        self.assertTrue(any("not a regular file" in line for line in out), out)

    def test_unsafe_path(self):
        root = self.repo({"w": "run: scripts/../x.sh\n"})
        out, _ = refusals(root)
        self.assertEqual(len(out), 1)
        self.assertIn("not a plain repository path", out[0])

    def test_script_calls_script(self):
        root = self.repo({"w": "run: bash scripts/ci/a.sh\n", "scripts/ci/a.sh": "scripts/ci/b.sh\n", "scripts/ci/b.sh": ""}, {"scripts/ci/b.sh": 0o644})
        out, _ = refusals(root)
        self.assertTrue(out and "scripts/ci/b.sh: tracked as 100644" in out[0], out)

    def test_vacuous(self):
        self.assertIn("no tracked workflow under .github/workflows/", refusals(self.repo({"scripts/ci/a.sh": ""}, workflow=False))[0])
        self.assertEqual(refusals(self.repo({"w": "run: echo\n"})), (["no direct script reference found"], 0))


if __name__ == "__main__":
    unittest.main()
