"""CI-04: the delivery adapter binds a producer's outputs to its source,
contains them to the producer's paths, refuses stale, duplicate and racing
deliveries, never merges, and stops its own recursion. Hermetic: a bare
remote stands in for GitHub (its URL rewritten), a stateful fake `gh` keeps
the pull requests, and nothing reaches the network."""

import importlib.util
import io
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from contextlib import redirect_stdout

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = ROOT / "scripts/ci/deliver.py"
POLICY = ROOT / "model/delivery.toml"
spec = importlib.util.spec_from_file_location("deliver", SOURCE)
deliver = importlib.util.module_from_spec(spec)
spec.loader.exec_module(deliver)

FAKE_GH = r'''#!/usr/bin/env python3
import json, os, sys
state = os.environ["GH_STATE"]
pulls = json.load(open(state)) if os.path.exists(state) else []
args = sys.argv[1:]
open(os.environ["GH_LOG"], "a").write(" ".join(args) + "\n")
def opt(name):
    return args[args.index(name) + 1] if name in args else None
def head_of(branch):
    import subprocess
    out = subprocess.run(["git", "--git-dir", os.environ["ORIGIN"], "rev-parse", "-q", "--verify", "refs/heads/" + branch], capture_output=True, text=True).stdout.strip()
    return out
if args[:2] == ["pr", "list"]:
    head = opt("--head")
    print(json.dumps([{"number": p["number"], "headRefOid": head_of(p["head"]), "body": p["body"]} for p in pulls if p["head"] == head and p["state"] == "open"]))
elif args[:2] == ["pr", "create"]:
    number = len(pulls) + 1
    pulls.append({"number": number, "head": opt("--head"), "base": opt("--base"), "title": opt("--title"), "body": opt("--body"), "state": "open"})
    json.dump(pulls, open(state, "w"))
    print(f"https://example.invalid/pull/{number}")
elif args[:2] == ["pr", "edit"]:
    pull = next(p for p in pulls if p["number"] == int(args[2]))
    pull.update(title=opt("--title"), body=opt("--body"))
    json.dump(pulls, open(state, "w"))
else:
    sys.exit("unexpected gh " + " ".join(args))
'''


def run(*args, cwd, env=None, check=True):
    result = subprocess.run(args, cwd=cwd, capture_output=True, text=True, env=env)
    if check and result.returncode != 0:
        raise AssertionError(f"{args} failed: {result.stdout}{result.stderr}")
    return result


class Delivery(unittest.TestCase):
    REPO = "example/repo"

    def setUp(self):
        self.tmp = pathlib.Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.origin = self.tmp / "origin.git"
        bin_dir = self.tmp / "bin"
        bin_dir.mkdir()
        (bin_dir / "gh").write_text(FAKE_GH)
        (bin_dir / "gh").chmod(0o755)
        gitconfig = self.tmp / "gitconfig"
        self.env = {
            "PATH": f"{bin_dir}:{os.environ['PATH']}", "HOME": str(self.tmp), "GIT_CONFIG_GLOBAL": str(gitconfig), "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid", "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid",
            "GH_STATE": str(self.tmp / "pulls.json"), "GH_LOG": str(self.tmp / "gh.log"), "ORIGIN": str(self.origin),
            "GITHUB_REPOSITORY": self.REPO, "GITHUB_RUN_ID": "77", "GITHUB_RUN_ATTEMPT": "1", "GITHUB_WORKFLOW_REF": "example/repo/.github/workflows/w.yml@refs/heads/main",
            "GH_TOKEN": "fixture-token",
        }
        run("git", "config", "--file", str(gitconfig), f"url.file://{self.origin}.insteadOf", f"https://github.com/{self.REPO}.git", cwd=self.tmp)
        run("git", "config", "--file", str(gitconfig), "init.defaultBranch", "main", cwd=self.tmp)
        run("git", "init", "-q", "--bare", str(self.origin), cwd=self.tmp, env=self.env)
        seed = self.tmp / "seed"
        run("git", "init", "-q", str(seed), cwd=self.tmp, env=self.env)
        files = {"TRANSLATOR_REV": "old\n", "crates/uorust/ledger/attempts.toml": "a = 1\n", "crates/uorust/crates/serde/frontier.toml": "x = 1\n",
                 "crates/uorust/src/lib.rs": "fn main() {}\n", "README.md": "readme\n", ".github/workflows/w.yml": "on: push\n", "tool.sh": "echo\n"}
        for path, text in files.items():
            (seed / path).parent.mkdir(parents=True, exist_ok=True)
            (seed / path).write_text(text)
        run("git", "add", "-A", cwd=seed, env=self.env)
        run("git", "commit", "-q", "-m", "base", cwd=seed, env=self.env)
        run("git", "push", "-q", str(self.origin), "HEAD:refs/heads/main", cwd=seed, env=self.env)
        self.base = run("git", "rev-parse", "HEAD", cwd=seed).stdout.strip()

    def clone(self, name):
        path = self.tmp / name
        run("git", "clone", "-q", str(self.origin), str(path), cwd=self.tmp, env=self.env)
        return path

    def compute(self, producer, edits, out="out"):
        """A producer's credential-free job: writers' edits, then `manifest`."""
        work = self.clone(f"compute-{producer}-{len(list(self.tmp.iterdir()))}")
        for path, text in edits.items():
            target = work / path
            if text is None:
                target.unlink()
            elif isinstance(text, tuple):
                target.parent.mkdir(parents=True, exist_ok=True)
                os.symlink(text[1], target) if text[0] == "link" else (target.write_text(text[1]), target.chmod(0o755))
            else:
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(text)
        run(sys.executable, "-I", str(SOURCE), "manifest", producer, str(self.tmp / out), cwd=work, env=self.env)
        return self.tmp / out

    def trusted(self):
        """The delivery job's own checkout of the base, trusted code only."""
        path = self.tmp / f"trusted-{len(list(self.tmp.iterdir()))}"
        run("git", "clone", "-q", str(self.origin), str(path), cwd=self.tmp, env=self.env)
        run("git", "checkout", "-q", "--detach", self.base, cwd=path, env=self.env)
        return path

    def cli(self, command, out, producer, cwd=None, base=None, run_id="77", repository=None, policy=POLICY):
        return run(sys.executable, "-I", str(SOURCE), command, str(policy), str(out / "manifest.json"), str(out / "delivery.bundle"),
                   "--base", base or self.base, "--producer", producer, "--repository", repository or self.REPO, "--run", run_id,
                   cwd=cwd or self.trusted(), env=self.env, check=False)

    def refused(self, result, detail):
        self.assertEqual(result.returncode, deliver.REFUSED, result.stdout + result.stderr)
        diagnostic = json.loads(result.stdout.strip().splitlines()[-1])
        model = tomllib.loads((ROOT / "model/ci-delivery-diagnostics.toml").read_text())
        row = next(r for r in model["refusal"] if r["code"] == "DELIVERY_REFUSED")
        self.assertEqual((diagnostic["code"], diagnostic["kind"], diagnostic["message"]), (row["code"], row["kind"], row["message"]))
        self.assertIn(detail, diagnostic["detail"])
        self.assertFalse(self.pulls(), "a refused delivery opened a pull request")
        self.assertIsNone(self.branch("translator-pin"))

    def pulls(self):
        state = self.tmp / "pulls.json"
        return json.loads(state.read_text()) if state.exists() else []

    def branch(self, producer):
        out = run("git", "--git-dir", str(self.origin), "rev-parse", "-q", "--verify", f"refs/heads/delivery/{producer}", cwd=self.tmp, check=False).stdout.strip()
        return out or None

    def main_sha(self):
        return run("git", "--git-dir", str(self.origin), "rev-parse", "refs/heads/main", cwd=self.tmp).stdout.strip()

    # ---------------------------------------------------------- the happy path
    def test_opens_one_pull_request_and_never_merges(self):
        out = self.compute("translator-pin", {"TRANSLATOR_REV": "new\n"})
        result = self.cli("deliver", out, "translator-pin")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("translator-pin: open #1", result.stdout)
        manifest = json.loads((out / "manifest.json").read_text())
        self.assertEqual(self.branch("translator-pin"), manifest["commit"])
        self.assertEqual(self.main_sha(), self.base, "main was written")
        [pull] = self.pulls()
        self.assertEqual((pull["head"], pull["base"]), ("delivery/translator-pin", "main"))
        self.assertIn(f"Delivery-key: {manifest['key']}", pull["body"])
        commands = (self.tmp / "gh.log").read_text().splitlines()
        self.assertFalse([c for c in commands if c.startswith("pr merge") or " --auto" in c or " --admin" in c], commands)
        (self.tmp / "expected").write_text("new\n")
        blob = run("git", "hash-object", str(self.tmp / "expected"), cwd=self.tmp, env=self.env).stdout.strip()
        self.assertEqual(manifest["changes"], [{"status": "M", "path": "TRANSLATOR_REV", "mode": "100644", "blob": blob}])

    def test_manifest_is_deterministic(self):
        a = json.loads(self.compute("translator-pin", {"TRANSLATOR_REV": "new\n"}, out="a").joinpath("manifest.json").read_text())
        b = json.loads(self.compute("translator-pin", {"TRANSLATOR_REV": "new\n"}, out="b").joinpath("manifest.json").read_text())
        self.assertEqual((a["commit"], a["tree"], a["key"]), (b["commit"], b["tree"], b["key"]))

    def test_nothing_changed_delivers_nothing(self):
        out = self.compute("translator-pin", {})
        result = self.cli("deliver", out, "translator-pin")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("unchanged", result.stdout)
        self.assertFalse(self.pulls())

    # ---------------------------------------------------------- containment
    def test_path_outside_the_producers_writes(self):
        out = self.compute("translator-pin", {"TRANSLATOR_REV": "new\n", "crates/uorust/src/lib.rs": "fn evil() {}\n"})
        self.refused(self.cli("deliver", out, "translator-pin"), "crates/uorust/src/lib.rs: outside translator-pin's writes")

    def test_forbidden_path_wins_over_writes(self):
        policy = self.tmp / "policy.toml"
        text = POLICY.read_text().replace('writes = ["TRANSLATOR_REV"]', 'writes = ["TRANSLATOR_REV", ".github/"]')
        policy.write_text(text)
        out = self.compute("translator-pin", {"TRANSLATOR_REV": "new\n", ".github/workflows/w.yml": "on: [push, pull_request]\n"})
        self.refused(self.cli("deliver", out, "translator-pin", policy=policy), ".github/workflows/w.yml: a forbidden path")

    def test_every_template_locked_path_is_forbidden(self):
        locked = [row["path"] for row in json.loads((ROOT / "template.lock").read_text())["policy_files"]]
        forbidden, _ = deliver.load_policy(POLICY)
        self.assertEqual([p for p in locked if not deliver.covered(p, forbidden)], [])
        for path in (".qortara/ledger.jsonl", "GOVERNANCE.md", "SECURITY.md", "model/delivery.toml", "scripts/ci/push.sh"):
            self.assertTrue(deliver.covered(path, forbidden), path)

    def test_links_executables_and_deletions_outside_writes(self):
        cases = {
            "link": ({"TRANSLATOR_REV": ("link", "/etc/passwd")}, "TRANSLATOR_REV: mode 120000"),
            "executable": ({"TRANSLATOR_REV": ("exec", "new\n")}, "TRANSLATOR_REV: mode 100755"),
            "deletion": ({"TRANSLATOR_REV": "new\n", "README.md": None}, "README.md: outside translator-pin's writes"),
        }
        for label, (edits, detail) in cases.items():
            with self.subTest(label):
                self.setUp()
                if label == "link":
                    (self.tmp / "x").write_text("")
                    edits = {"TRANSLATOR_REV": None}
                    out_dir = self.compute("translator-pin", edits)
                    shutil.rmtree(out_dir)
                    work = self.clone("linkwork")
                    (work / "TRANSLATOR_REV").unlink()
                    os.symlink("/etc/passwd", work / "TRANSLATOR_REV")
                    run(sys.executable, "-I", str(SOURCE), "manifest", "translator-pin", str(out_dir), cwd=work, env=self.env)
                else:
                    out_dir = self.compute("translator-pin", edits)
                self.refused(self.cli("deliver", out_dir, "translator-pin"), detail)

    def test_producer_without_writes_delivers_nothing(self):
        out = self.compute("generate", {"README.md": "generated\n"})
        result = self.cli("deliver", out, "generate")
        self.assertEqual(result.returncode, deliver.REFUSED)
        self.assertIn("generate delivers nothing yet", result.stdout)
        self.assertFalse(self.pulls())

    # ---------------------------------------------------------- source binding
    def test_source_binding(self):
        out = self.compute("translator-pin", {"TRANSLATOR_REV": "new\n"})
        self.refused(self.cli("deliver", out, "translator-pin", run_id="78"), "was not computed by this repository's run")
        self.refused(self.cli("deliver", out, "translator-pin", repository="other/repo"), "was not computed by this repository's run")
        self.refused(self.cli("deliver", out, "core"), "producer 'translator-pin' is not this delivery's 'core'")
        other = "0" * 40
        self.refused(self.cli("deliver", out, "translator-pin", base=other), "the manifest's base")

    def test_trusted_checkout_must_be_the_base(self):
        out = self.compute("translator-pin", {"TRANSLATOR_REV": "new\n"})
        trusted = self.trusted()
        (trusted / "README.md").write_text("moved\n")
        run("git", "commit", "-q", "-am", "moved", cwd=trusted, env=self.env)
        self.refused(self.cli("deliver", out, "translator-pin", cwd=trusted), "the delivery job's checkout is not the base")

    def test_tampered_manifest_and_bundle(self):
        def tamper_manifest(out, change):
            document = json.loads((out / "manifest.json").read_text())
            change(document)
            (out / "manifest.json").write_text(deliver.canonical(document) + "\n")
        cases = {
            "blob": (lambda d: d["changes"][0].update(blob="0" * 40), "the commit's changes are not the manifest's"),
            "dropped path": (lambda d: d["changes"].pop(), "the commit's changes are not the manifest's"),
            "tree": (lambda d: d.update(tree="0" * 40), "the manifest's key is not its producer, base and tree"),
            "key": (lambda d: d.update(key="0" * 64), "the manifest's key is not its producer, base and tree"),
            "extra key": (lambda d: d.update(admitted=True), "not exactly a uor/delivery-manifest/1"),
            "commit": (lambda d: d.update(commit="1" * 40), "the bundle does not hold exactly the manifest's commit"),
            "claims nothing changed": (lambda d: d.update(commit=None), "an empty delivery that changes something"),
        }
        for label, (change, detail) in cases.items():
            with self.subTest(label):
                self.setUp()
                out = self.compute("translator-pin", {"TRANSLATOR_REV": "new\n", "crates/uorust/ledger/attempts.toml": "a = 2\n"}) if label == "dropped path" else self.compute("translator-pin", {"TRANSLATOR_REV": "new\n"})
                if label == "dropped path":
                    policy = self.tmp / "policy.toml"
                    policy.write_text(POLICY.read_text().replace('writes = ["TRANSLATOR_REV"]', 'writes = ["TRANSLATOR_REV", "crates/uorust/ledger/"]'))
                    tamper_manifest(out, change)
                    self.refused(self.cli("deliver", out, "translator-pin", policy=policy), detail)
                    continue
                tamper_manifest(out, change)
                self.refused(self.cli("deliver", out, "translator-pin"), detail)
        with self.subTest("not canonical"):
            self.setUp()
            out = self.compute("translator-pin", {"TRANSLATOR_REV": "new\n"})
            document = json.loads((out / "manifest.json").read_text())
            (out / "manifest.json").write_text(json.dumps(document, indent=2) + "\n")
            self.refused(self.cli("deliver", out, "translator-pin"), "not in canonical form")
        with self.subTest("two commits"):
            self.setUp()
            work = self.clone("two")
            (work / "TRANSLATOR_REV").write_text("mid\n")
            run("git", "commit", "-q", "-am", "mid", cwd=work, env=self.env)
            mid = run("git", "rev-parse", "HEAD", cwd=work).stdout.strip()
            (work / "TRANSLATOR_REV").write_text("new\n")
            out = self.tmp / "two-out"
            run(sys.executable, "-I", str(SOURCE), "manifest", "translator-pin", str(out), cwd=work, env=self.env)
            document = json.loads((out / "manifest.json").read_text())
            document.update(base=self.base, key=deliver.delivery_key("translator-pin", self.base, document["tree"]))
            (out / "manifest.json").write_text(deliver.canonical(document) + "\n")
            run("git", "bundle", "create", str(out / "delivery.bundle"), "refs/delivery/translator-pin", f"^{self.base}", cwd=work, env=self.env)
            self.assertNotEqual(mid, self.base)
            self.refused(self.cli("deliver", out, "translator-pin"), "the delivery is not exactly one commit on the base")

    # ---------------------------------------------------------- stale, duplicate, races
    def test_stale_source_is_superseded(self):
        out = self.compute("translator-pin", {"TRANSLATOR_REV": "new\n"})
        mover = self.clone("mover")
        (mover / "README.md").write_text("newer\n")
        run("git", "commit", "-q", "-am", "newer", cwd=mover, env=self.env)
        run("git", "push", "-q", "origin", "HEAD:main", cwd=mover, env=self.env)
        result = self.cli("deliver", out, "translator-pin")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("superseded", result.stdout)
        self.assertFalse(self.pulls())
        self.assertIsNone(self.branch("translator-pin"))

    def test_duplicate_is_suppressed_and_new_outputs_update(self):
        out = self.compute("translator-pin", {"TRANSLATOR_REV": "new\n"})
        self.assertEqual(self.cli("deliver", out, "translator-pin").returncode, 0)
        again = self.cli("deliver", out, "translator-pin")
        self.assertIn("duplicate #1", again.stdout)
        newer = self.compute("translator-pin", {"TRANSLATOR_REV": "newer\n"}, out="newer")
        updated = self.cli("deliver", newer, "translator-pin")
        self.assertIn("update #1", updated.stdout, updated.stdout + updated.stderr)
        self.assertEqual(len(self.pulls()), 1)
        self.assertEqual(self.branch("translator-pin"), json.loads((newer / "manifest.json").read_text())["commit"])

    def test_two_open_pull_requests_are_refused(self):
        (self.tmp / "pulls.json").write_text(json.dumps([{"number": n, "head": "delivery/translator-pin", "base": "main", "title": "", "body": "", "state": "open"} for n in (1, 2)]))
        out = self.compute("translator-pin", {"TRANSLATOR_REV": "new\n"})
        result = self.cli("deliver", out, "translator-pin")
        self.assertEqual(result.returncode, deliver.REFUSED, result.stdout)
        self.assertIn("has 2 open pull requests", result.stdout)

    def test_race_on_the_delivery_branch(self):
        """The lease is the tip `plan` observed; another delivery moving the
        branch in between fails this one with DELIVERY_RACED."""
        out = self.compute("translator-pin", {"TRANSLATOR_REV": "new\n"})
        racer = self.clone("racer")
        (racer / "TRANSLATOR_REV").write_text("racer\n")
        run("git", "commit", "-q", "-am", "racer", cwd=racer, env=self.env)
        real_state = deliver.remote_state

        def observed_then_raced(*a, **k):
            state = real_state(*a, **k)
            run("git", "push", "-q", "origin", "HEAD:refs/heads/delivery/translator-pin", cwd=racer, env=self.env)
            return state

        trusted = self.trusted()
        argv = ["deliver", str(POLICY), str(out / "manifest.json"), str(out / "delivery.bundle"), "--base", self.base,
                "--producer", "translator-pin", "--repository", self.REPO, "--run", "77"]
        old_env, old_cwd = dict(os.environ), os.getcwd()
        os.environ.update(self.env)
        os.chdir(trusted)
        deliver.remote_state = observed_then_raced
        try:
            with redirect_stdout(io.StringIO()) as printed:
                status = deliver.main(argv)
        finally:
            deliver.remote_state = real_state
            os.chdir(old_cwd)
            os.environ.clear()
            os.environ.update(old_env)
        self.assertEqual(status, deliver.RACED, printed.getvalue())
        self.assertEqual(json.loads(printed.getvalue().strip().splitlines()[-1])["code"], "DELIVERY_RACED")
        self.assertFalse(self.pulls())
        racer_tip = run("git", "rev-parse", "HEAD", cwd=racer).stdout.strip()
        self.assertEqual(self.branch("translator-pin"), racer_tip, "the losing delivery overwrote the branch")

    # ---------------------------------------------------------- recursion
    def test_fixed_point(self):
        out = self.compute("translator-pin", {"TRANSLATOR_REV": "new\n"})
        self.assertEqual(self.cli("deliver", out, "translator-pin").returncode, 0)
        reviewer = self.clone("reviewer")
        run("git", "fetch", "-q", "origin", "delivery/translator-pin", cwd=reviewer, env=self.env)
        run("git", "merge", "-q", "--no-ff", "-m", "Merge pull request #1", "FETCH_HEAD", cwd=reviewer, env=self.env)
        fixed = lambda producer: run(sys.executable, "-I", str(SOURCE), "fixed-point", producer, cwd=reviewer, env=self.env, check=False).returncode
        self.assertEqual(fixed("translator-pin"), 0)
        self.assertEqual(fixed("core"), 1)
        (reviewer / "README.md").write_text("human\n")
        run("git", "commit", "-q", "-am", "human change", cwd=reviewer, env=self.env)
        self.assertEqual(fixed("translator-pin"), 1)


class Policy(unittest.TestCase):
    def test_nine_producers_and_graph_agreement(self):
        _, producers = deliver.load_policy(POLICY)
        self.assertEqual(sorted(producers), sorted(["generate", "core", "std", "crates", "certified", "release-bump",
                                                    "translator-pin", "upstream-frame", "release-formula"]))
        for row in producers.values():
            self.assertTrue((ROOT / row["workflow"]).is_file(), row["workflow"])
            self.assertTrue(row["writes"] or row.get("reason"), row["id"])
        graph = tomllib.loads((ROOT / "prism-factory/graph.toml").read_text())
        certified = next(o for o in graph["obligation"] if o["name"] == "certified")
        self.assertEqual(sorted(producers["certified"]["writes"]), sorted(certified["writes"]))

    def test_writes_match_each_producers_pathspec(self):
        _, producers = deliver.load_policy(POLICY)
        spec = {
            "crates": ".github/workflows/crates.yml", "translator-pin": ".github/workflows/translator-pin.yml",
        }
        crates = (ROOT / spec["crates"]).read_text()
        self.assertIn('scripts/ci/push.sh "Regenerate the crates\' registers" "crates/uorust/crates crates/uorust/ledger"', crates)
        self.assertEqual(producers["crates"]["writes"], ["crates/uorust/crates/", "crates/uorust/ledger/"])
        self.assertIn('scripts/ci/push.sh "Pin the translator holo app/ builds" "TRANSLATOR_REV"', (ROOT / spec["translator-pin"]).read_text())
        self.assertEqual(producers["translator-pin"]["writes"], ["TRANSLATOR_REV"])
        land = (ROOT / "scripts/ci/land-register.sh").read_text()
        self.assertIn('"$register crates/uorust/ledger"', land)
        for crate in ("core", "std"):
            self.assertEqual(producers[crate]["writes"], [f"crates/uorust/{crate}/", "crates/uorust/ledger/"])


if __name__ == "__main__":
    unittest.main()
