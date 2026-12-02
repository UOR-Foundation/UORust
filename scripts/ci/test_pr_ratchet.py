"""CI-07: certified.yml's pull-request ratchet binds the event's base, head and
prospective merge, fails closed without the base's evidence or across a
changed toolchain boundary, measures the merge against the base and never
the head's fork point, and runs read-only while every other job of the
workflow refuses the pull_request event."""

import hashlib
import importlib.util
import io
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from contextlib import redirect_stderr, redirect_stdout

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = ROOT / "scripts/ci/pr_ratchet.py"
spec = importlib.util.spec_from_file_location("pr_ratchet", SOURCE)
pr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pr)

WORKFLOW = ROOT / ".github/workflows/certified.yml"
JUSTFILE = ROOT / "Justfile"
DIAGNOSTICS = ROOT / "model/ci-ratchet-diagnostics.toml"
IMAGE = "ghcr.io/example/sdk@sha256:" + "a" * 64
OTHER_IMAGE = "ghcr.io/example/sdk@sha256:" + "b" * 64
TOOLCHAIN = '[toolchain]\nchannel = "1.97.1"\n'
GUARD = "github.event_name != 'pull_request'"
PR_JOB = "pr-ratchet"
# The one pinned checkout every job of certified.yml uses.
CHECKOUT = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"


def git(repo, *args):
    return subprocess.run(
        ["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", *args],
        cwd=repo, check=True, capture_output=True, text=True,
    ).stdout.strip()


def write(repo, files):
    for path, text in files.items():
        target = pathlib.Path(repo) / path
        if text is None:
            target.unlink()
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)


def commit(repo, files, message):
    write(repo, files)
    git(repo, "add", "--all")
    git(repo, "commit", "--quiet", "--allow-empty", "-m", message)
    return git(repo, "rev-parse", "HEAD")


def tree(base=None):
    """A revision's files: a register, a manifest, the SDK lock, the toolchain."""
    files = {
        "frontier.toml": '[[residue]]\nfunction = "uorust::mir::a"\n',
        "crates/certified/manifest.toml": "[share]\nroots = 0\n",
        "prismpm.lock": json.dumps({"platforms": [], "sdk_image": IMAGE}),
        "rust-toolchain.toml": TOOLCHAIN,
    }
    files.update(base or {})
    return {path: text for path, text in files.items() if text is not None}


class Fixture:
    """A history F, then a base B on main and a head H branched from F, and
    GitHub's test merge M of H onto B (parents B, H), checked out detached."""

    def __init__(self, base_change=None, head_change=None, fork=None):
        self.dir = tempfile.mkdtemp(prefix="pr-ratchet-")
        git(self.dir, "init", "--quiet", "-b", "main")
        self.fork = commit(self.dir, tree(fork), "fork point")
        self.base = commit(self.dir, base_change or {"base.txt": "base\n"}, "main moves")
        git(self.dir, "checkout", "--quiet", "-b", "topic", self.fork)
        self.head = commit(self.dir, head_change or {"head.txt": "head\n"}, "the pull request")
        git(self.dir, "checkout", "--quiet", "--detach", self.base)
        git(self.dir, "merge", "--quiet", "--no-ff", "--no-edit", self.head)
        self.merge = git(self.dir, "rev-parse", "HEAD")

    def bind(self, **overrides):
        args = {"base": self.base, "head": self.head, "merge": self.merge, **overrides}
        return pr.bind(self.dir, args["base"], args["head"], args["merge"])

    def close(self):
        shutil.rmtree(self.dir)


class Binding(unittest.TestCase):
    def setUp(self):
        self.fx = Fixture()

    def tearDown(self):
        self.fx.close()

    def refused(self, code, text, **overrides):
        with self.assertRaises(pr.Refused) as caught:
            self.fx.bind(**overrides)
        self.assertEqual(caught.exception.code, code)
        self.assertIn(text, caught.exception.reason)

    def test_the_exact_merge_is_bound(self):
        record = self.fx.bind()
        self.assertEqual(record["schema"], "uor/ci-ratchet-binding/1")
        self.assertEqual((record["base"], record["head"], record["merge"]), (self.fx.base, self.fx.head, self.fx.merge))
        self.assertEqual(record["tree"], git(self.fx.dir, "rev-parse", "HEAD^{tree}"))
        self.assertEqual(record["sdk_image"], IMAGE)
        self.assertEqual(record["toolchain_sha256"], hashlib.sha256(TOOLCHAIN.encode()).hexdigest())
        for side in ("base_evidence", "merge_evidence"):
            self.assertEqual(set(record[side]), {"frontier.toml", "crates/certified/manifest.toml"})

    def test_a_revision_not_named_by_its_full_id_is_refused(self):
        for label in ("base", "head", "merge"):
            for value in ("main", "HEAD", "HEAD~1", "refs/pull/1/merge", getattr(self.fx, label)[:12],
                          getattr(self.fx, label).upper(), "", None):
                with self.subTest(label=label, value=value):
                    self.refused(pr.BINDING, "not a full 40-hex commit id", **{label: value})

    def test_a_commit_outside_the_history_is_refused(self):
        for label in ("base", "head", "merge"):
            with self.subTest(label=label):
                self.refused(pr.BINDING, "not in this checkout's history", **{label: "0" * 40})

    def test_an_annotated_tags_id_is_not_a_commit_id(self):
        git(self.fx.dir, "tag", "-a", "-m", "base", "planted", self.fx.base)
        tag = git(self.fx.dir, "rev-parse", "planted")
        self.assertNotEqual(tag, self.fx.base)
        self.refused(pr.BINDING, "not in this checkout's history", base=tag)

    def test_a_checkout_other_than_the_merge_is_refused(self):
        git(self.fx.dir, "checkout", "--quiet", "--detach", self.fx.base)
        self.refused(pr.BINDING, "not the event's merge commit")

    def test_parents_other_than_the_base_and_head_are_refused(self):
        self.refused(pr.BINDING, "first parent", base=self.fx.head, head=self.fx.base)
        self.refused(pr.BINDING, "second parent", head=self.fx.fork)

    def test_the_fork_point_never_stands_in_for_the_base(self):
        """Where main moved after the branch forked, the merge is measured
        against the base it lands on: naming the fork point is refused."""
        self.assertNotEqual(self.fx.fork, self.fx.base)
        self.refused(pr.BINDING, "first parent", base=self.fx.fork)

    def test_a_commit_that_is_not_a_merge_is_refused(self):
        git(self.fx.dir, "checkout", "--quiet", "--detach", self.fx.head)
        self.refused(pr.BINDING, "has 1 parents", base=self.fx.fork, merge=self.fx.head)

    def test_a_changed_checkout_is_refused(self):
        write(self.fx.dir, {"frontier.toml": "planted = true\n"})
        self.refused(pr.BINDING, "tracked files differ")


class Boundary(unittest.TestCase):
    def case(self, code, text, **sides):
        fx = Fixture(**sides)
        try:
            with self.assertRaises(pr.Refused) as caught:
                fx.bind()
            self.assertEqual(caught.exception.code, code)
            self.assertIn(text, caught.exception.reason)
        finally:
            fx.close()

    def test_a_changed_sdk_image_is_refused(self):
        lock = json.dumps({"platforms": [], "sdk_image": OTHER_IMAGE})
        self.case(pr.BOUNDARY, "SDK image", head_change={"prismpm.lock": lock})
        # main's own SDK change is the merge's too: one boundary, compared.
        fx = Fixture(base_change={"prismpm.lock": lock})
        try:
            self.assertEqual(fx.bind()["sdk_image"], OTHER_IMAGE)
        finally:
            fx.close()

    def test_a_changed_toolchain_is_refused(self):
        self.case(pr.BOUNDARY, "Rust toolchains", head_change={"rust-toolchain.toml": TOOLCHAIN + "profile = \"minimal\"\n"})

    def test_an_unestablished_boundary_is_refused(self):
        self.case(pr.BOUNDARY, "selects no SDK image", base_change={"prismpm.lock": None})
        self.case(pr.BOUNDARY, "selects no SDK image", base_change={"prismpm.lock": "not json"})
        self.case(pr.BOUNDARY, "immutable", head_change={"prismpm.lock": json.dumps({"sdk_image": "ghcr.io/example/sdk:latest"})})
        self.case(pr.BOUNDARY, "has no rust-toolchain.toml", base_change={"rust-toolchain.toml": None})

    def test_missing_or_unreadable_evidence_is_refused(self):
        for side in ("base_change", "head_change"):
            for path in ("frontier.toml", "crates/certified/manifest.toml"):
                with self.subTest(side=side, path=path, plant="missing"):
                    self.case(pr.EVIDENCE, f"no {path}", **{side: {path: None}})
                with self.subTest(side=side, path=path, plant="unreadable"):
                    self.case(pr.EVIDENCE, "not readable TOML", **{side: {path: "[[residue]\n"}})


class Cli(unittest.TestCase):
    def run_main(self, fx, argv):
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            status = pr.main(argv, repo=fx.dir)
        return status, out.getvalue(), err.getvalue()

    def test_bind_prints_the_record_or_a_modeled_refusal(self):
        fx = Fixture()
        try:
            status, out, _ = self.run_main(fx, ["bind", "--base", fx.base, "--head", fx.head, "--merge", fx.merge])
            self.assertEqual(status, 0)
            self.assertEqual(json.loads(out)["merge"], fx.merge)
            status, out, err = self.run_main(fx, ["bind", "--base", fx.fork, "--head", fx.head, "--merge", fx.merge])
            self.assertEqual((status, out), (1, ""))
            row = json.loads(err)
            self.assertEqual(row["code"], "CI_RATCHET_BINDING_REFUSED")
            self.assertEqual(row["kind"], "unverified-evidence")
            self.assertIn(fx.fork, row["reason"])
        finally:
            fx.close()

    def test_evidence_refuses_a_base_without_its_register(self):
        fx = Fixture(fork={"frontier.toml": None})
        try:
            status, _, err = self.run_main(fx, ["evidence", fx.base])
            self.assertEqual(status, 1)
            self.assertEqual(json.loads(err)["code"], "CI_RATCHET_EVIDENCE_REFUSED")
            status, _, err = self.run_main(fx, ["evidence", "main"])
            self.assertEqual((status, json.loads(err)["code"]), (1, "CI_RATCHET_BINDING_REFUSED"))
        finally:
            fx.close()

    def test_every_code_is_modeled_and_emitted(self):
        model = tomllib.loads(DIAGNOSTICS.read_text())
        self.assertEqual(model["schema"], "uor/ci-ratchet-diagnostics/1")
        codes = [row["code"] for row in model["refusal"]]
        self.assertEqual(sorted(codes), sorted([pr.BINDING, pr.BOUNDARY, pr.EVIDENCE]))
        for row in model["refusal"]:
            self.assertTrue(row["kind"] and row["message"], row)


# ------------------------------------------------ the Justfile's strict ratchet
def recipe(name):
    """The body of the Justfile recipe NAME as just would run it: its lines
    unindented and its {{...}} interpolations left for `interpolate`."""
    lines = JUSTFILE.read_text().splitlines()
    start = next(i for i, line in enumerate(lines) if re.match(rf"{re.escape(name)}(\s|:)", line))
    body = []
    for line in lines[start + 1:]:
        if line and not line.startswith("    "):
            break
        body.append(line[4:])
    while body and not body[-1]:
        body.pop()
    return "\n".join(body) + "\n"


def interpolate(body, **values):
    mir = re.search(r'^mir := "(.*)"$', JUSTFILE.read_text(), re.M).group(1)
    values = {"mir": mir, **values}
    out = re.sub(r"\{\{(\w+)\}\}", lambda m: values[m.group(1)], body)
    assert "{{" not in out, "an interpolation the emulation does not know"
    return out


class StrictRecipe(unittest.TestCase):
    """`just ratchet` run as just runs it, with a cargo that records its
    arguments: a strict ratchet refuses before it builds anything, and the
    unstrict one keeps main's gate as it was."""

    def setUp(self):
        self.fx = None
        self.bin = tempfile.mkdtemp(prefix="pr-ratchet-bin-")
        self.log = pathlib.Path(self.bin) / "cargo.log"
        self.vr_base = pathlib.Path(self.bin) / "vr-base"
        (pathlib.Path(self.bin) / "cargo").write_text(
            f'#!/bin/sh\necho "$@" >>{self.log}\n'
            f'if [ "$1" = test ]; then printf "%s\\n" "$VR01_SOURCE_BASE" >{self.vr_base}; '
            'exit "${VR01_FIXTURE_EXIT:-0}"; fi\n'
        )
        os.chmod(pathlib.Path(self.bin) / "cargo", 0o755)

    def tearDown(self):
        shutil.rmtree(self.bin)
        if self.fx:
            self.fx.close()

    def fixture(self, **sides):
        self.fx = Fixture(**sides)
        for path in ("scripts/ci/pr_ratchet.py", "model/ci-ratchet-diagnostics.toml"):
            target = pathlib.Path(self.fx.dir) / path
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(ROOT / path, target)
        (pathlib.Path(self.fx.dir) / ".git/info/exclude").write_text("target/\nscripts/\nmodel/\n")
        return self.fx

    def ratchet(self, base, strict, vr_exit=0):
        script = pathlib.Path(self.bin) / "ratchet.sh"
        script.write_text(interpolate(recipe("ratchet"), base=base, strict=strict))
        env = {**os.environ, "PATH": f"{self.bin}:{os.environ['PATH']}",
               "VR01_FIXTURE_EXIT": str(vr_exit)}
        env.pop("VR01_SOURCE_BASE", None)
        return subprocess.run(["bash", str(script)], cwd=self.fx.dir, env=env, capture_output=True, text=True)

    def calls(self):
        return self.log.read_text().splitlines() if self.log.exists() else []

    def test_the_strict_check_precedes_every_build(self):
        body = recipe("ratchet")
        self.assertRegex(body.splitlines()[0], r"^#!/usr/bin/env bash$")
        check = body.index("scripts/ci/pr_ratchet.py evidence")
        self.assertLess(check, body.index("git worktree add"))
        self.assertLess(check, body.index("cargo "))
        self.assertLess(check, body.index("rm -rf target/ratchet"))

    def test_a_base_without_its_register_fails_closed(self):
        fx = self.fixture(fork={"frontier.toml": None})
        run = self.ratchet(fx.base, "strict")
        self.assertNotEqual(run.returncode, 0)
        self.assertEqual(json.loads(run.stderr.splitlines()[-1])["code"], "CI_RATCHET_EVIDENCE_REFUSED")
        self.assertEqual(self.calls(), [])
        self.assertFalse((pathlib.Path(fx.dir) / "target/ratchet").exists(), "no comparison was prepared")

    def test_a_base_without_its_manifest_fails_closed(self):
        fx = self.fixture(fork={"crates/certified/manifest.toml": None})
        run = self.ratchet(fx.base, "strict")
        self.assertNotEqual(run.returncode, 0)
        self.assertIn("no crates/certified/manifest.toml", run.stderr)
        self.assertEqual(self.calls(), [])

    def test_a_base_not_named_by_its_full_id_fails_closed(self):
        fx = self.fixture()
        for base in ("HEAD~1", "main", fx.base[:12]):
            with self.subTest(base=base):
                run = self.ratchet(base, "strict")
                self.assertNotEqual(run.returncode, 0)
                self.assertEqual(json.loads(run.stderr.splitlines()[-1])["code"], "CI_RATCHET_BINDING_REFUSED")
                self.assertEqual(self.calls(), [])

    def test_a_strict_ratchet_compares_the_bases_own_register(self):
        fx = self.fixture(head_change={"frontier.toml": '[[residue]]\nfunction = "uorust::mir::head"\n'})
        run = self.ratchet(fx.base, "strict")
        self.assertEqual(run.returncode, 0, run.stderr)
        target = pathlib.Path(fx.dir) / "target/ratchet"
        self.assertEqual((target / "base.toml").read_text(), tree()["frontier.toml"])
        self.assertIn("uorust::mir::head", (target / "head.toml").read_text())
        calls = self.calls()
        self.assertEqual(calls[-1], "test --locked -p repo-conformance --test ratchet the_workspace_frontier_only_improves_vr_01 -- --exact")
        self.assertEqual(self.vr_base.read_text().strip(), fx.base)
        last = calls[-2]
        self.assertIn("certify ratchet --register target/ratchet/head.toml", last)
        self.assertIn("--base-register target/ratchet/base.toml --base-manifest target/ratchet-base/crates/certified/manifest.toml", last)

    def test_a_failed_frontier_comparison_fails_the_strict_recipe(self):
        fx = self.fixture()
        run = self.ratchet(fx.base, "strict", vr_exit=42)
        self.assertEqual(run.returncode, 42, run.stderr)
        self.assertEqual(self.vr_base.read_text().strip(), fx.base)

    def test_mains_unstrict_ratchet_is_unchanged(self):
        """main's gate (`just ratchet HEAD~1`) still compares a parent that
        predates the register as the head's own."""
        fx = self.fixture(fork={"frontier.toml": None}, base_change={"frontier.toml": tree()["frontier.toml"]})
        git(fx.dir, "checkout", "--quiet", "--detach", fx.base)
        run = self.ratchet("HEAD~1", "")
        self.assertEqual(run.returncode, 0, run.stderr)
        target = pathlib.Path(fx.dir) / "target/ratchet"
        self.assertEqual((target / "base.toml").read_text(), (target / "head.toml").read_text())
        self.assertIn("certify ratchet", self.calls()[-1])
        self.assertFalse(self.vr_base.exists())


# ------------------------------------------------ certified.yml
def jobs(text):
    """Job name -> its lines, comment lines dropped."""
    lines = text.splitlines()
    start = lines.index("jobs:")
    out, name = {}, None
    for line in lines[start + 1:]:
        header = re.fullmatch(r"  ([A-Za-z0-9_-]+):\s*", line)
        if header:
            name = header.group(1)
            out[name] = []
        elif name and not line.lstrip().startswith("#"):
            out[name].append(line)
    return out


def key(lines, indent, name):
    """The value of the key NAME at INDENT spaces, or None."""
    for line in lines:
        match = re.fullmatch(rf" {{{indent}}}{re.escape(name)}:(.*)", line)
        if match:
            return match.group(1).strip()
    return None


def block(lines, indent, name):
    """The lines nested under the key NAME at INDENT spaces."""
    out, inside = [], False
    for line in lines:
        if inside:
            if line.strip() and len(line) - len(line.lstrip()) <= indent:
                break
            out.append(line.strip())
        elif re.fullmatch(rf" {{{indent}}}{re.escape(name)}:\s*", line):
            inside = True
    return [line for line in out if line and not line.startswith("#")]


def expression(value):
    value = value.strip()
    if value.startswith("${{") and value.endswith("}}"):
        value = value[3:-2].strip()
    return value


def top_level_or(text):
    """Whether TEXT holds `||` outside parentheses and quotes."""
    depth, quoted, i = 0, False, 0
    while i < len(text):
        c = text[i]
        if c == "'":
            quoted = not quoted
        elif not quoted and c == "(":
            depth += 1
        elif not quoted and c == ")":
            depth -= 1
        elif not quoted and depth == 0 and text.startswith("||", i):
            return True
        i += 1
    return False


def trigger_paths(text, trigger):
    lines = text.splitlines()
    on = block(lines, 0, "on")
    out, inside, paths = [], False, False
    for line in on:
        if line == f"{trigger}:":
            inside = True
            continue
        if inside and re.fullmatch(r"(push|pull_request|pull_request_target|workflow_dispatch|schedule|workflow_run|merge_group):.*", line):
            break
        if inside and line == "paths:":
            paths = True
            continue
        if inside and paths:
            if line.startswith("- "):
                out.append(line[2:].strip("'\""))
            else:
                paths = False
    return out


def audit(text):
    """Each reason TEXT is not certified.yml's read-only pull-request ratchet
    beside guarded write-capable jobs."""
    out = []
    if "pull_request_target" in text:
        out.append("the workflow names pull_request_target")
    push, pull = trigger_paths(text, "push"), trigger_paths(text, "pull_request")
    if not pull:
        out.append("no pull_request trigger with paths")
    elif pull != push:
        out.append(f"the pull_request paths {pull} are not the push paths {push}")
    on = block(text.splitlines(), 0, "on")
    if "pull_request:" in on and on[on.index("pull_request:") + 1] != "branches: [main]":
        out.append("the pull_request trigger is not confined to main")
    concurrency = block(text.splitlines(), 0, "concurrency")
    if concurrency != ["group: certified-${{ github.ref }}", "cancel-in-progress: ${{ github.event_name == 'pull_request' }}"]:
        out.append(f"the concurrency is not main's queue with superseded pull-request runs cancelled: {concurrency}")
    found = jobs(text)
    if PR_JOB not in found:
        return out + [f"no {PR_JOB} job"]
    for name, lines in found.items():
        condition = key(lines, 4, "if")
        if name == PR_JOB:
            continue
        if condition is None:
            out.append(f"{name}: no condition refuses the pull_request event")
            continue
        condition = expression(condition)
        rest = condition[len(GUARD):].strip() if condition.startswith(GUARD) else None
        if rest is None or not (rest == "" or rest.startswith("&&")):
            out.append(f"{name}: its condition does not begin with {GUARD}")
        elif top_level_or(rest):
            out.append(f"{name}: an `||` in its condition can admit the pull_request event")
    job = found[PR_JOB]
    if key(job, 4, "if") != "github.event_name == 'pull_request'":
        out.append(f"{PR_JOB}: it does not run on the pull_request event alone")
    if key(job, 4, "needs") is not None:
        out.append(f"{PR_JOB}: it needs another job")
    if block(job, 4, "permissions") != ["contents: read"]:
        out.append(f"{PR_JOB}: its permissions are not exactly contents: read")
    joined = "\n".join(job)
    for word in ("GH_TOKEN", "GITHUB_TOKEN", "secrets.", "github.token", "token:", "upload-artifact", "id-token", "write"):
        if word in joined:
            out.append(f"{PR_JOB}: it names {word}")
    uses = [line.split("uses:", 1)[1].strip() for line in job if line.strip().startswith(("uses:", "- uses:"))]
    if uses != [CHECKOUT]:
        out.append(f"{PR_JOB}: its actions are {uses}, not the pinned checkout alone")
    checkout = block(job, 8, "with")
    if sorted(checkout) != ["fetch-depth: 0", "persist-credentials: false"]:
        out.append(f"{PR_JOB}: its checkout is not full history without persisted credentials: {checkout}")
    env = [line.strip().split(":", 1) for line in job if re.match(r" {10}[A-Z_]+:", line)]
    for name, value in (("BASE_SHA", "${{ github.event.pull_request.base.sha }}"),
                        ("HEAD_SHA", "${{ github.event.pull_request.head.sha }}"),
                        ("MERGE_SHA", "${{ github.sha }}")):
        values = {v.strip() for k, v in env if k == name}
        if values != {value}:
            out.append(f"{PR_JOB}: {name} is not {value} in every step")
    bind = 'python3 -I scripts/ci/pr_ratchet.py bind --base "$BASE_SHA" --head "$HEAD_SHA" --merge "$MERGE_SHA"'
    ratchet = 'run: scripts/ci/sdk.sh "just ratchet $BASE_SHA strict"'
    if bind not in joined:
        out.append(f"{PR_JOB}: it does not bind the event's revisions")
    if ratchet not in joined:
        out.append(f"{PR_JOB}: it does not run the strict ratchet against the bound base through the SDK")
    elif bind in joined and joined.index(bind) > joined.index(ratchet):
        out.append(f"{PR_JOB}: it runs the ratchet before the binding")
    for word in ("HEAD~1", "refs/heads/main", "origin/main"):
        if word in joined:
            out.append(f"{PR_JOB}: it compares against {word}")
    return out


class Workflow(unittest.TestCase):
    def setUp(self):
        self.text = WORKFLOW.read_text()

    def test_the_committed_workflow_passes(self):
        self.assertEqual(audit(self.text), [])
        self.assertEqual(set(jobs(self.text)), {"plan", "export", "diagnose", "land", "gate", "agree", PR_JOB})

    def plant(self, old, new, expected, count=1):
        self.assertEqual(self.text.count(old), count, old)
        refusals = audit(self.text.replace(old, new))
        self.assertTrue(any(expected in r for r in refusals), f"{expected!r} not in {refusals}")

    def test_each_planted_defect_is_refused(self):
        guard = f"{GUARD} && "
        self.plant("    if: github.event_name != 'pull_request'\n    runs-on: ubuntu-24.04\n    timeout-minutes: 30\n",
                   "    runs-on: ubuntu-24.04\n    timeout-minutes: 30\n", "plan: no condition")
        self.plant("    needs: plan\n    if: github.event_name != 'pull_request'\n    strategy:",
                   "    needs: plan\n    strategy:", "export: no condition")
        self.plant(f"    if: {guard}needs.plan.outputs.diagnose", "    if: needs.plan.outputs.diagnose", "diagnose: its condition")
        self.plant(f"if: ${{{{ {guard}!cancelled() && needs.plan.result", "if: ${{ !cancelled() && needs.plan.result", "land: its condition")
        self.plant("needs.land.result == 'success' && github.ref == 'refs/heads/main' }}",
                   "needs.land.result == 'success' && github.ref == 'refs/heads/main' || github.event_name == 'pull_request' }}",
                   "gate: an `||`")
        self.plant(f"if: ${{{{ {guard}!cancelled() && needs.gate.result", "if: ${{ !cancelled() && needs.gate.result", "agree: its condition")
        self.plant("    permissions:\n      contents: read\n    steps:\n      - name: Check out the prospective merge commit",
                   "    permissions:\n      contents: write\n    steps:\n      - name: Check out the prospective merge commit",
                   "pr-ratchet: its permissions")
        self.plant("    permissions:\n      contents: read\n    steps:\n      - name: Check out the prospective merge commit",
                   "    permissions:\n      contents: read\n      actions: read\n    steps:\n      - name: Check out the prospective merge commit",
                   "pr-ratchet: its permissions")
        self.plant("          persist-credentials: false\n      - name: Bind", "          persist-credentials: true\n      - name: Bind",
                   "without persisted credentials")
        self.plant("          MERGE_SHA: ${{ github.sha }}\n", "          MERGE_SHA: ${{ github.sha }}\n          GH_TOKEN: ${{ github.token }}\n",
                   "it names GH_TOKEN")
        self.plant("  pull_request:\n    branches: [main]", "  pull_request_target:\n    branches: [main]", "pull_request_target")
        self.plant("  pull_request:\n    branches: [main]", "  pull_request:\n    branches: ['**']", "not confined to main")
        self.plant("      - 'Justfile'\n      - '.github/workflows/certified.yml'\n  workflow_dispatch:",
                   "      - '.github/workflows/certified.yml'\n  workflow_dispatch:", "are not the push paths")
        self.plant('scripts/ci/sdk.sh "just ratchet $BASE_SHA strict"', "scripts/ci/sdk.sh 'just ratchet HEAD~1'",
                   "does not run the strict ratchet")
        self.plant('scripts/ci/sdk.sh "just ratchet $BASE_SHA strict"', 'scripts/ci/sdk.sh "just ratchet $BASE_SHA"',
                   "does not run the strict ratchet")
        self.plant("          BASE_SHA: ${{ github.event.pull_request.base.sha }}\n          HEAD_SHA",
                   "          BASE_SHA: ${{ github.event.pull_request.head.sha }}\n          HEAD_SHA", "BASE_SHA is not")
        self.plant("          MERGE_SHA: ${{ github.sha }}", "          MERGE_SHA: ${{ github.event.pull_request.head.sha }}", "MERGE_SHA is not")
        self.plant("      - name: Check out the prospective merge commit\n        uses: " + CHECKOUT,
                   "      - name: Check out the prospective merge commit\n        uses: actions/checkout@v4", "not the pinned checkout")
        self.plant("    if: github.event_name == 'pull_request'\n", "    if: always()\n", "pull_request event alone")
        self.plant('scripts/ci/sdk.sh "just ratchet $BASE_SHA strict"', 'scripts/ci/sdk.sh "git fetch origin main && just ratchet origin/main strict"',
                   "it compares against origin/main")
        self.plant("  cancel-in-progress: ${{ github.event_name == 'pull_request' }}", "  cancel-in-progress: true",
                   "concurrency")


# Exactly these controls, all run and all passed: a control renamed out of
# discovery, skipped or added without being listed fails the suite, so
# `verdict` never counts a smaller suite as passing (as CI-03's and CI-05's).
REQUIRED_NAMES = (
    "Binding.test_a_changed_checkout_is_refused",
    "Binding.test_a_checkout_other_than_the_merge_is_refused",
    "Binding.test_a_commit_outside_the_history_is_refused",
    "Binding.test_a_commit_that_is_not_a_merge_is_refused",
    "Binding.test_a_revision_not_named_by_its_full_id_is_refused",
    "Binding.test_an_annotated_tags_id_is_not_a_commit_id",
    "Binding.test_parents_other_than_the_base_and_head_are_refused",
    "Binding.test_the_exact_merge_is_bound",
    "Binding.test_the_fork_point_never_stands_in_for_the_base",
    "Boundary.test_a_changed_sdk_image_is_refused",
    "Boundary.test_a_changed_toolchain_is_refused",
    "Boundary.test_an_unestablished_boundary_is_refused",
    "Boundary.test_missing_or_unreadable_evidence_is_refused",
    "Cli.test_bind_prints_the_record_or_a_modeled_refusal",
    "Cli.test_every_code_is_modeled_and_emitted",
    "Cli.test_evidence_refuses_a_base_without_its_register",
    "Inventory.test_incomplete_results_are_refused",
    "StrictRecipe.test_a_base_not_named_by_its_full_id_fails_closed",
    "StrictRecipe.test_a_base_without_its_manifest_fails_closed",
    "StrictRecipe.test_a_base_without_its_register_fails_closed",
    "StrictRecipe.test_a_strict_ratchet_compares_the_bases_own_register",
    "StrictRecipe.test_mains_unstrict_ratchet_is_unchanged",
    "StrictRecipe.test_the_strict_check_precedes_every_build",
    "Workflow.test_each_planted_defect_is_refused",
    "Workflow.test_the_committed_workflow_passes",
)


def discovered():
    suite = unittest.TestSuite()
    for case in (value for value in list(globals().values())
                 if isinstance(value, type) and issubclass(value, unittest.TestCase) and value is not unittest.TestCase):
        suite.addTests(unittest.defaultTestLoader.loadTestsFromTestCase(case))
    return suite, sorted(f"{type(t).__name__}.{t._testMethodName}" for t in suite)


def complete_result(result, names):
    """Only exactly the required controls, all run and all passed."""
    return (tuple(names) == REQUIRED_NAMES and result.testsRun == len(REQUIRED_NAMES) and result.wasSuccessful()
            and not result.skipped and not result.expectedFailures and not result.unexpectedSuccesses)


class Inventory(unittest.TestCase):
    def test_incomplete_results_are_refused(self):
        clean = unittest.TestResult()
        clean.testsRun = len(REQUIRED_NAMES)
        self.assertTrue(complete_result(clean, REQUIRED_NAMES))
        for label, names in (("omitted", REQUIRED_NAMES[1:]), ("renamed", ("Binding.x",) + REQUIRED_NAMES[1:]),
                             ("extra", REQUIRED_NAMES + ("Extra.test_x",)), ("none", ())):
            with self.subTest(label):
                self.assertFalse(complete_result(clean, names))
        clean.testsRun -= 1
        self.assertFalse(complete_result(clean, REQUIRED_NAMES))
        clean.testsRun += 1
        for field in ("skipped", "expectedFailures", "unexpectedSuccesses", "failures", "errors"):
            with self.subTest(field):
                getattr(clean, field).append(("CI-07 planted control", "refused"))
                self.assertFalse(complete_result(clean, REQUIRED_NAMES))
                getattr(clean, field).clear()


def main():
    suite, names = discovered()
    result = unittest.TextTestRunner(verbosity=1).run(suite)
    if complete_result(result, names):
        return 0
    missing, unexpected = sorted(set(REQUIRED_NAMES) - set(names)), sorted(set(names) - set(REQUIRED_NAMES))
    print(f"CI-07: controls incomplete: missing {missing}, unexpected {unexpected}, ran {result.testsRun} of "
          f"{len(REQUIRED_NAMES)}, skipped {len(result.skipped)}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
