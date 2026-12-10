"""CI-05: the regeneration shadow binds generate's inputs, predicts with the
CI Guard kernel from a provider-verified prior receipt, records what the
writers actually did, and flags a false eligible prediction, while every
writer still runs. The kernel's own 28 tests are ported unchanged."""

from dataclasses import replace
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
import unittest
from contextlib import redirect_stdout

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = ROOT / "scripts/ci/regeneration_shadow.py"
spec = importlib.util.spec_from_file_location("regeneration_shadow", SOURCE)
shadow = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shadow)
Identity, Receipt, Observation, WRITERS, decide = shadow.Identity, shadow.Receipt, shadow.Observation, shadow.WRITERS, shadow.decide

# ------------------------------------------------ the kernel's tests, ported
I = Identity('UOR-Foundation/UORust', 'refs/heads/main', 'a'*40, 'b'*40, 'c'*40, 'd'*64, 'e'*64, 'f'*64, '1'*64, '2'*64)
R = Receipt(I, 100, 2, 'VERIFIED_NOOP', WRITERS, False)
O = Observation(I, 'schedule', True, True, True, I.head, I.head, 100, 2, 'success', True, True, True, True)


class Policy(unittest.TestCase):
    def full(self, o=O, r=R):
        self.assertEqual(decide(o, r)[0], 'FULL')
    def test_positive(self): self.assertEqual(decide(O, R)[0], 'SHADOW_ELIGIBLE')
    def test_manual(self): self.full(replace(O, event='workflow_dispatch'))
    def test_push(self): self.full(replace(O, event='push'))
    def test_branch(self): self.full(replace(O, identity=replace(I, ref='refs/heads/feature')))
    def test_repo(self): self.full(replace(O, identity=replace(I, repository='fork/UORust')))
    def test_dirty(self): self.full(replace(O, checkout_clean=False))
    def test_authority_unknown(self): self.full(replace(O, authority_verified=False))
    def test_contrast_failure(self): self.full(replace(O, authority_accepted=False))
    def test_main_before(self): self.full(replace(O, actual_main_before='0'*40))
    def test_main_after(self): self.full(replace(O, actual_main_after='0'*40))
    def test_no_receipt(self): self.full(r=None)
    def test_bad_receipt_type(self): self.full(r={'outcome': 'VERIFIED_NOOP'})
    def test_latest_conclusion(self):
        for status in ['failure', 'cancelled', 'skipped', 'timed_out', '', None]:
            with self.subTest(status=status): self.full(replace(O, latest_conclusion=status))
    def test_forged_producer(self): self.full(replace(O, producer_authenticated=False))
    def test_unverified_receipt(self): self.full(replace(O, receipt_verified=False))
    def test_unverified_output(self): self.full(replace(O, output_verified=False))
    def test_old_run(self): self.full(r=replace(R, run_id=99))
    def test_old_attempt(self): self.full(r=replace(R, attempt=1))
    def test_invalid_provider_id(self): self.full(replace(O, latest_run_id=True), replace(R, run_id=True))
    def test_identity_mutations(self):
        for f in ['head', 'tree', 'authority_head', 'authority_files', 'authority_lock', 'output_manifest', 'sdk_platform', 'recipe']:
            with self.subTest(field=f): self.full(r=replace(R, identity=replace(I, **{f: '9'*len(getattr(I, f))})))
    def test_malformed_digest(self):
        bad = replace(I, recipe='x'*64); self.full(replace(O, identity=bad), replace(R, identity=bad))
    def test_writer_missing(self): self.full(r=replace(R, completed_writers=WRITERS[:-1]))
    def test_writer_reordered(self): self.full(r=replace(R, completed_writers=WRITERS[::-1]))
    def test_false_green(self):
        for outcome in ['PUSH_REJECTED', 'WRITERS_PASSED', 'LANDED', 'DEFERRED', 'DISPATCH_FAILED', 'UNKNOWN']:
            with self.subTest(outcome=outcome): self.full(r=replace(R, outcome=outcome))
    def test_pending_receipt(self): self.full(r=replace(R, dispatch_pending=True))
    def test_pending_live(self): self.full(replace(O, no_pending_delivery=False))
    def test_boolean_strict(self): self.full(replace(O, producer_authenticated='true'))
    def test_boolean_receipt_strict(self): self.full(r=replace(R, dispatch_pending=0))


# ------------------------------------------------ the adapter, hermetic
FAKE_GH = r'''#!/usr/bin/env python3
import json, os, shutil, sys
args = sys.argv[1:]
state = json.load(open(os.environ["SHADOW_GH"]))
if args[0] == "api":
    print(json.dumps({"workflow_runs": state["runs"]}))
elif args[:2] == ["run", "download"]:
    run_id, target = args[2], args[args.index("--dir") + 1]
    source = state["artifacts"].get(run_id)
    if source is None:
        sys.exit("no artifact matches any of the names or patterns provided")
    shutil.copytree(source, target)
else:
    sys.exit("unexpected gh " + " ".join(args))
'''
WRITTEN = ["CONFORMANCE.md", "frontier.toml", "brand"]
LOCKED = {"index.html": b"<html/>", "src/index.css": b"body{}", "src/site/copy.ts": b"x", "public/favicon.png": b"\x89PNG"}


def git(cwd, *args, env=None):
    return subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True, text=True, env=env).stdout.strip()


class Adapter(unittest.TestCase):
    REPO = "UOR-Foundation/UORust"

    def setUp(self):
        self.tmp = pathlib.Path(self.enterContext(tempfile.TemporaryDirectory()))
        bin_dir = self.tmp / "bin"
        bin_dir.mkdir()
        (bin_dir / "gh").write_text(FAKE_GH)
        (bin_dir / "gh").chmod(0o755)
        gitconfig = self.tmp / "gitconfig"
        self.env = {"PATH": f"{bin_dir}:{os.environ['PATH']}", "HOME": str(self.tmp), "GIT_CONFIG_GLOBAL": str(gitconfig),
                    "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
                    "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid", "SHADOW_GH": str(self.tmp / "gh.json"),
                    "GITHUB_REPOSITORY": self.REPO, "GITHUB_REF": "refs/heads/main", "GITHUB_EVENT_NAME": "schedule",
                    "GITHUB_RUN_ID": "200", "GITHUB_RUN_ATTEMPT": "1", "RUNNER_OS": "Linux", "RUNNER_ARCH": "X64"}
        self.website = self.tmp / "website.git"
        site = self.tmp / "site"
        git(self.tmp, "init", "-q", "-b", "main", str(site), env=self.env)
        for path, data in LOCKED.items():
            (site / path).parent.mkdir(parents=True, exist_ok=True)
            (site / path).write_bytes(data)
        git(site, "add", "-A", env=self.env)
        git(site, "commit", "-q", "-m", "site", env=self.env)
        git(self.tmp, "clone", "-q", "--bare", str(site), str(self.website), env=self.env)
        self.site_commit = git(site, "rev-parse", "HEAD")
        self.origin = self.tmp / "origin.git"
        work = self.tmp / "work"
        git(self.tmp, "init", "-q", "-b", "main", str(work), env=self.env)
        files = {"CONFORMANCE.md": "c\n", "frontier.toml": "f = 1\n", "Justfile": "generate:\n", "prismpm.lock": '{"sdk_image":"ghcr.io/x/sdk@sha256:' + "a" * 64 + '"}',
                 "rust-toolchain.toml": "[toolchain]\n", ".github/workflows/generate.yml": "on: push\n",
                 "brand/foundation.lock": json.dumps({"source": {"repository": "UOR-Foundation/website", "commit": self.site_commit},
                                                       "files": [{"path": p, "sha256": hashlib.sha256(d).hexdigest()} for p, d in LOCKED.items()]})}
        for path, text in files.items():
            (work / path).parent.mkdir(parents=True, exist_ok=True)
            (work / path).write_text(text)
        for path, data in LOCKED.items():
            (work / "brand/foundation" / path).parent.mkdir(parents=True, exist_ok=True)
            (work / "brand/foundation" / path).write_bytes(data)
        git(work, "add", "-A", env=self.env)
        git(work, "commit", "-q", "-m", "base", env=self.env)
        git(self.tmp, "clone", "-q", "--bare", str(work), str(self.origin), env=self.env)
        for url, path in ((f"https://github.com/{self.REPO}.git", self.origin), ("https://github.com/UOR-Foundation/website.git", self.website)):
            git(self.tmp, "config", "--file", str(gitconfig), f"url.file://{path}.insteadOf", url, env=self.env)
        self.work = work
        self.head = git(work, "rev-parse", "HEAD")
        self.gh({"runs": [], "artifacts": {}})

    def gh(self, state):
        (self.tmp / "gh.json").write_text(json.dumps(state))

    def inside(self, fn, *args, env=None):
        old_env, old_cwd = dict(os.environ), os.getcwd()
        os.environ.update(self.env)
        os.environ.update(env or {})
        os.chdir(self.work)
        try:
            with redirect_stdout(io.StringIO()) as out:
                result = fn(*args)
            return result, out.getvalue()
        finally:
            os.chdir(old_cwd)
            os.environ.clear()
            os.environ.update(old_env)

    def observe(self, env=None):
        out = self.tmp / f"obs-{len(list(self.tmp.iterdir()))}"
        self.inside(shadow.observe, str(out), WRITTEN, env=env)
        return json.loads((out / "observation.json").read_text()), out

    def prior(self, outcome="VERIFIED_NOOP", conclusion="success", run_id=100, attempt=2, path=".github/workflows/generate.yml",
              head=None, identity=None, branch="main", repository=None):
        """A completed prior run and the receipt its artifact holds."""
        ident = identity or self.inside(shadow.identity, WRITTEN)[0]
        receipt = {"identity": {**ident.__dict__, "head": head or ident.head}, "run_id": run_id, "attempt": attempt, "outcome": outcome,
                   "completed_writers": list(WRITERS), "dispatch_pending": outcome != "VERIFIED_NOOP"}
        artifact = self.tmp / f"artifact-{run_id}-{len(list(self.tmp.iterdir()))}"
        artifact.mkdir()
        (artifact / "receipt.json").write_text(json.dumps({"schema": shadow.SCHEMA, "receipt": receipt}))
        self.gh({"runs": [{"id": run_id, "run_attempt": attempt, "conclusion": conclusion, "path": path, "head_branch": branch,
                           "head_sha": head or ident.head, "repository": {"full_name": repository or self.REPO}}],
                 "artifacts": {str(run_id): str(artifact)}})

    def test_identity_binds_every_input(self):
        base = self.inside(shadow.identity, WRITTEN)[0]
        self.assertTrue(base.valid(), base)
        self.assertEqual(self.inside(shadow.identity, WRITTEN)[0], base, "not deterministic")
        changes = {
            "output_manifest": lambda: ((self.work / "frontier.toml").write_text("f = 2\n"), git(self.work, "add", "frontier.toml", env=self.env)),
            "recipe": lambda: (self.work / "Justfile").write_text("generate: more\n"),
            "authority_lock": lambda: (self.work / "brand/foundation.lock").write_text((self.work / "brand/foundation.lock").read_text() + " "),
            "sdk_platform": lambda: os.environ.update(RUNNER_ARCH="ARM64"),
        }
        for field, change in changes.items():
            with self.subTest(field):
                self.setUp()
                before = self.inside(shadow.identity, WRITTEN)[0]
                old = dict(os.environ)
                try:
                    os.environ.update(self.env)
                    change()
                    after = self.inside(shadow.identity, WRITTEN, env={k: os.environ[k] for k in ("RUNNER_ARCH",)})[0]
                finally:
                    os.environ.clear()
                    os.environ.update(old)
                self.assertNotEqual(getattr(before, field), getattr(after, field))

    def test_positive_fixed_point_is_eligible(self):
        self.prior()
        document, _ = self.observe()
        self.assertEqual(document["prediction"], "SHADOW_ELIGIBLE", document["reason"])
        self.assertTrue(document["observation"]["producer_authenticated"])
        # The receipt's evidence is printed even when the event makes the
        # prediction FULL, as every push to main does.
        for event, prediction in (("schedule", "SHADOW_ELIGIBLE"), ("push", "FULL")):
            _, printed = self.inside(shadow.observe, str(self.tmp / f"printed-{event}"), WRITTEN, env={"GITHUB_EVENT_NAME": event})
            self.assertIn(f"shadow: {prediction}: ", printed)
            self.assertIn("prior run 100 attempt 2: receipt verified, producer authenticated", printed)
        self.gh({"runs": [], "artifacts": {}})
        _, printed = self.inside(shadow.observe, str(self.tmp / "printed-none"), WRITTEN)
        self.assertIn("; no prior run (every writer still runs)", printed)
        self.prior(path=".github/workflows/other.yml")
        _, printed = self.inside(shadow.observe, str(self.tmp / "printed-forged"), WRITTEN)
        self.assertIn("receipt verified, producer not authenticated", printed)

    def test_authority_must_be_the_websites_main(self):
        self.prior()
        site = self.tmp / "site"
        (site / "index.html").write_text("<html>new</html>")
        git(site, "commit", "-qam", "newer", env=self.env)
        git(site, "push", "-q", str(self.website), "HEAD:main", env=self.env)
        document, _ = self.observe()
        self.assertEqual((document["prediction"], document["observation"]["authority_verified"]), ("FULL", False))
        self.setUp()
        self.prior()
        (self.work / "brand/foundation/src/index.css").write_text("tampered")
        git(self.work, "commit", "-qam", "tamper", env=self.env)
        git(self.work, "push", "-q", str(self.origin), "HEAD:main", env=self.env)
        self.prior()
        document, _ = self.observe()
        self.assertFalse(document["observation"]["authority_verified"])

    def test_producer_is_the_providers_word(self):
        """A receipt is trusted only as the provider describes the run it
        came from: this workflow, on main, its run, attempt and head."""
        cases = {
            "other workflow": {"path": ".github/workflows/other.yml"},
            "other branch": {"branch": "feature"},
            "other repository": {"repository": "fork/UORust"},
        }
        for label, change in cases.items():
            with self.subTest(label):
                self.setUp()
                self.prior(**change)
                document, _ = self.observe()
                self.assertEqual(document["prediction"], "FULL", label)
        with self.subTest("the provider ran another head"):
            # The receipt claims this head; the provider says its run had
            # another. Only the producer check can refuse it.
            self.setUp()
            self.prior()
            state = json.loads((self.tmp / "gh.json").read_text())
            state["runs"][0]["head_sha"] = "0" * 40
            self.gh(state)
            document = self.observe()[0]
            self.assertEqual((document["prediction"], document["observation"]["producer_authenticated"]), ("FULL", False))
        with self.subTest("receipt claims another run"):
            self.setUp()
            self.prior(run_id=100)
            state = json.loads((self.tmp / "gh.json").read_text())
            state["runs"][0]["id"] = 101
            state["artifacts"] = {"101": state["artifacts"]["100"]}
            self.gh(state)
            self.assertEqual(self.observe()[0]["prediction"], "FULL")

    def test_main_is_read_by_exact_ref(self):
        """`ls-remote` matches by tail: `a/refs/heads/main` must not stand in
        for main."""
        self.prior()
        decoy = git(self.work, "commit-tree", git(self.work, "rev-parse", "HEAD^{tree}"), "-p", self.head, "-m", "decoy", env=self.env)
        git(self.work, "push", "-q", str(self.origin), f"{decoy}:refs/heads/a/refs/heads/main", env=self.env)
        document, _ = self.observe()
        self.assertEqual(document["observation"]["actual_main_before"], self.head)
        self.assertEqual(document["prediction"], "SHADOW_ELIGIBLE", document["reason"])

    def test_no_or_bad_prior_is_full(self):
        for label, setup in (("no prior run", lambda: None),
                             ("prior failed", lambda: self.prior(conclusion="failure")),
                             ("prior changed outputs", lambda: self.prior(outcome="CHANGED")),
                             ("prior artifact missing", lambda: (self.prior(), self.gh({**json.loads((self.tmp / "gh.json").read_text()), "artifacts": {}}))),
                             ("dirty checkout", lambda: (self.prior(), (self.work / "frontier.toml").write_text("dirty\n"))),
                             ("push event", lambda: self.prior())):
            with self.subTest(label):
                self.setUp()
                setup()
                document, _ = self.observe(env={"GITHUB_EVENT_NAME": "push"} if label == "push event" else None)
                self.assertEqual(document["prediction"], "FULL", label)

    def test_record_classifies_and_flags_false_eligible(self):
        self.prior()
        document, out = self.observe()
        self.assertEqual(document["prediction"], "SHADOW_ELIGIBLE")
        obs = out / "observation.json"

        def record(outcome):
            target = self.tmp / f"rec-{len(list(self.tmp.iterdir()))}"
            _, printed = self.inside(shadow.record, str(obs), str(target), self.head, outcome, WRITTEN)
            return json.loads((target / "receipt.json").read_text()), printed
        noop, printed = record("success")
        self.assertEqual((noop["actual"], noop["false_eligible"]), ("VERIFIED_NOOP", False))
        self.assertIsNotNone(shadow.receipt_from(str(self.tmp / sorted(p.name for p in self.tmp.iterdir() if p.name.startswith("rec-"))[-1] / "receipt.json")))
        # The writers changed an output: the eligible prediction was false.
        (self.work / "frontier.toml").write_text("f = 3\n")
        git(self.work, "commit", "-qam", "Regenerate", env=self.env)
        changed, printed = record("failure")
        self.assertEqual((changed["actual"], changed["false_eligible"]), ("CHANGED", True))
        self.assertIn("::warning::regeneration shadow", printed)
        self.assertTrue(changed["receipt"]["dispatch_pending"])
        # A change before a failed writer step is not all seven writers.
        self.assertEqual(changed["receipt"]["completed_writers"], [])
        # Writers that succeeded and committed, or left an output dirty,
        # changed something: never a noop.
        committed, _ = record("success")
        self.assertEqual((committed["actual"], committed["false_eligible"]), ("CHANGED", True))
        self.assertEqual(committed["receipt"]["completed_writers"], list(WRITERS))
        git(self.work, "reset", "-q", "--hard", self.head, env=self.env)
        (self.work / "frontier.toml").write_text("f = 4\n")
        dirty, _ = record("success")
        self.assertEqual((dirty["actual"], dirty["false_eligible"]), ("CHANGED", True))
        git(self.work, "reset", "-q", "--hard", self.head, env=self.env)
        failed, _ = record("failure")
        self.assertEqual(failed["actual"], "FAILED")
        self.assertEqual(failed["receipt"]["completed_writers"], [])

    def test_moved_or_unresolved_main_is_never_a_noop(self):
        """A clean, successful run whose main moved or could not be read
        establishes no fixed point of the observed head."""
        self.prior()
        document, out = self.observe()
        self.assertEqual(document["prediction"], "SHADOW_ELIGIBLE")
        obs = out / "observation.json"

        def record():
            target = self.tmp / f"rec-{len(list(self.tmp.iterdir()))}"
            self.inside(shadow.record, str(obs), str(target), self.head, "success", WRITTEN)
            return json.loads((target / "receipt.json").read_text())
        moved = self.tmp / "moved"
        git(self.tmp, "clone", "-q", str(self.origin), str(moved), env=self.env)
        (moved / "CONFORMANCE.md").write_text("moved\n")
        git(moved, "commit", "-qam", "Move main", env=self.env)
        git(moved, "push", "-q", "origin", "main", env=self.env)
        receipt = record()
        self.assertEqual((receipt["actual"], receipt["main_moved"], receipt["false_eligible"]), ("UNRESOLVED", True, True))
        self.assertTrue(receipt["receipt"]["dispatch_pending"])
        self.assertEqual(shadow.decide(shadow.Observation(**{**document["observation"], "identity": shadow.Identity(**document["observation"]["identity"])}),
                                       shadow.receipt_from(str(self.tmp / sorted(p.name for p in self.tmp.iterdir() if p.name.startswith("rec-"))[-1] / "receipt.json")))[0], "FULL")
        original = shadow.remote_head
        shadow.remote_head = lambda *args, **kwargs: None
        try:
            unread = record()
        finally:
            shadow.remote_head = original
        self.assertEqual((unread["actual"], unread["main_moved"]), ("UNRESOLVED", True))

    def test_main_is_read_twice_by_observe(self):
        """Before and after are two reads: a main that moves between them
        is seen, and the prediction is FULL."""
        self.prior()
        original, reads = shadow.remote_head, []

        def reading(url, *args, **kwargs):
            if self.REPO not in url:
                return original(url, *args, **kwargs)
            reads.append(url)
            return self.head if len(reads) == 1 else "f" * 40
        shadow.remote_head = reading
        try:
            document, _ = self.observe()
        finally:
            shadow.remote_head = original
        self.assertEqual(len(reads), 2)
        self.assertEqual((document["observation"]["actual_main_before"], document["observation"]["actual_main_after"]), (self.head, "f" * 40))
        self.assertEqual((document["prediction"], document["reason"]), ("FULL", "main moved or unresolved"))

    def test_a_recorded_noop_makes_the_next_run_eligible(self):
        """The receipt one run writes is what the next run verifies."""
        _, out = self.observe()
        target = self.tmp / "receipt-out"
        self.inside(shadow.record, str(out / "observation.json"), str(target), self.head, "success", WRITTEN)
        self.gh({"runs": [{"id": 200, "run_attempt": 1, "conclusion": "success", "path": ".github/workflows/generate.yml", "head_branch": "main",
                           "head_sha": self.head, "repository": {"full_name": self.REPO}}], "artifacts": {"200": str(target)}})
        document, _ = self.observe(env={"GITHUB_RUN_ID": "201"})
        self.assertEqual(document["prediction"], "SHADOW_ELIGIBLE", document["reason"])


class Workflow(unittest.TestCase):
    """generate.yml runs the shadow around the writer step, never
    letting it affect the writers or the job."""

    def test_generate_steps(self):
        text = (ROOT / ".github/workflows/generate.yml").read_text()
        # Main changes and authorized manual generation must remain possible,
        # without recreating the unchanged-source hourly failure loop (#101).
        triggers = text.split("\non:\n", 1)[1].split("\npermissions:", 1)[0]
        self.assertNotRegex(triggers, r"(?m)^  schedule:\s*$")
        self.assertIn("  push:\n    branches: [main]\n", triggers)
        self.assertIn("  workflow_dispatch:\n", triggers)
        observe = text.index("      - name: Observe the regeneration inputs (shadow; every writer still runs)\n        if: github.ref == 'refs/heads/main'\n        continue-on-error: true\n")
        writers = text.index("      - name: Run every writer at the exact event revision and package the proposal\n        id: writers\n        if: github.ref == 'refs/heads/main'\n")
        record = text.index("      - name: Record the regeneration shadow receipt\n        if: always() && github.ref == 'refs/heads/main'\n        continue-on-error: true\n")
        keep = text.index("      - name: Keep the regeneration shadow receipt\n        if: always() && github.ref == 'refs/heads/main'\n        continue-on-error: true\n")
        self.assertLess(observe, writers)
        self.assertLess(writers, record)
        self.assertLess(record, keep)
        self.assertIn("scripts/ci/sdk.sh 'just generate'", text[writers:record])
        self.assertIn('proposal_producer.py', text[writers:record])
        self.assertIn('--worktree', text[writers:record])
        ordinary, tail = text.split('  attest_proposal:', 1)
        signer, branch = tail.split('  branch:', 1)
        self.assertNotIn('contents: write', ordinary + signer)
        self.assertNotIn('actions: write', ordinary + signer)
        self.assertNotIn('id-token: write', ordinary)
        self.assertNotIn('generate-loop.sh', text)
        self.assertIn('id-token: write', signer)
        self.assertIn('attestations: write', signer)
        self.assertIn('needs: generate', signer)
        self.assertIn('ordinary-proposal-${{ github.run_id }}-${{ github.run_attempt }}', ordinary)
        self.assertIn('ordinary-proposal-${{ github.run_id }}-${{ github.run_attempt }}', signer)
        self.assertIn("github.ref != 'refs/heads/main'", branch)
        self.assertIn("name: regeneration-shadow\n", text[keep:])
        # Nothing reads the prediction: no step's condition depends on it.
        self.assertFalse(re.search(r"if:.*(shadow|prediction|ELIGIBLE)", text), "a step is conditioned on the shadow")


# CI-05's controls, by name. A control renamed out of discovery, filtered or
# conditionally omitted is a refusal, never a smaller passing suite (AGENTS.md,
# gate quality).
REQUIRED_NAMES = (
    "Adapter.test_a_recorded_noop_makes_the_next_run_eligible",
    "Adapter.test_authority_must_be_the_websites_main",
    "Adapter.test_identity_binds_every_input",
    "Adapter.test_main_is_read_by_exact_ref",
    "Adapter.test_main_is_read_twice_by_observe",
    "Adapter.test_moved_or_unresolved_main_is_never_a_noop",
    "Adapter.test_no_or_bad_prior_is_full",
    "Adapter.test_positive_fixed_point_is_eligible",
    "Adapter.test_producer_is_the_providers_word",
    "Adapter.test_record_classifies_and_flags_false_eligible",
    "Inventory.test_incomplete_results_are_refused",
    "Policy.test_authority_unknown",
    "Policy.test_bad_receipt_type",
    "Policy.test_boolean_receipt_strict",
    "Policy.test_boolean_strict",
    "Policy.test_branch",
    "Policy.test_contrast_failure",
    "Policy.test_dirty",
    "Policy.test_false_green",
    "Policy.test_forged_producer",
    "Policy.test_identity_mutations",
    "Policy.test_invalid_provider_id",
    "Policy.test_latest_conclusion",
    "Policy.test_main_after",
    "Policy.test_main_before",
    "Policy.test_malformed_digest",
    "Policy.test_manual",
    "Policy.test_no_receipt",
    "Policy.test_old_attempt",
    "Policy.test_old_run",
    "Policy.test_pending_live",
    "Policy.test_pending_receipt",
    "Policy.test_positive",
    "Policy.test_push",
    "Policy.test_repo",
    "Policy.test_unverified_output",
    "Policy.test_unverified_receipt",
    "Policy.test_writer_missing",
    "Policy.test_writer_reordered",
    "Workflow.test_generate_steps",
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
        for label, names in (("omitted", REQUIRED_NAMES[1:]), ("renamed", ("Admission.x",) + REQUIRED_NAMES[1:]),
                             ("extra", REQUIRED_NAMES + ("Extra.test_x",)), ("none", ())):
            with self.subTest(label):
                self.assertFalse(complete_result(clean, names))
        clean.testsRun -= 1
        self.assertFalse(complete_result(clean, REQUIRED_NAMES))
        clean.testsRun += 1
        for field in ("skipped", "expectedFailures", "unexpectedSuccesses", "failures", "errors"):
            with self.subTest(field):
                getattr(clean, field).append(("CI-05 planted control", "refused"))
                self.assertFalse(complete_result(clean, REQUIRED_NAMES))
                getattr(clean, field).clear()


def main():
    suite, names = discovered()
    result = unittest.TextTestRunner(verbosity=1).run(suite)
    if complete_result(result, names):
        return 0
    missing, unexpected = sorted(set(REQUIRED_NAMES) - set(names)), sorted(set(names) - set(REQUIRED_NAMES))
    print(f"CI-05: controls incomplete: missing {missing}, unexpected {unexpected}, ran {result.testsRun} of "
          f"{len(REQUIRED_NAMES)}, skipped {len(result.skipped)}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
