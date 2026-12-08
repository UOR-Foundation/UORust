"""CI-07: certified.yml's pull-request ratchet binds the event's base, head and
prospective merge, fails closed without the base's evidence or across a
changed toolchain boundary, measures the merge against the base and never
the head's fork point, and runs read-only while every other job of the
workflow refuses the pull_request event.

VR-01: on that same bound pair, the workspace frontier of the registers the
strict ratchet generated may not lose a lifted function or gain a residue or
an unlifted one, each measure refused on its own, and a register that cannot
be compared is refused, never passed. `--only vr-01` runs exactly VR-01's
controls (crates/conformance/tests/ci.rs runs both selections).

    python3 -I scripts/ci/test_pr_ratchet.py
    python3 -I scripts/ci/test_pr_ratchet.py --only vr-01
"""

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
import unittest.mock
from contextlib import redirect_stderr, redirect_stdout

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = ROOT / "scripts/ci/pr_ratchet.py"
EXCEPTIONS_SOURCE = ROOT / "scripts/ci/ratchet_exceptions.py"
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


class Transition102(unittest.TestCase):
    """Synthetic history controls, not evidence of the real SDK run."""
    def setUp(self):
        old = json.dumps({"sdk_image": IMAGE})
        new = json.dumps({"sdk_image": OTHER_IMAGE})
        self.fx = Fixture(head_change={
            "prismpm.lock": new, "crates/uorust/assets/prismpm.lock": new})
        self.addCleanup(self.fx.close)
        self.event_file = pathlib.Path(self.fx.dir) / ".git/transition-event.json"
        self.event = {
            "number": 102, "repository": {"full_name": "UOR-Foundation/UORust"},
            "pull_request": {"number": 102,
                "base": {"ref": "main", "sha": self.fx.base,
                         "repo": {"full_name": "UOR-Foundation/UORust"}},
                "head": {"ref": "wip/chatgpt-accel1-sb22-preflight", "sha": self.fx.head,
                         "repo": {"full_name": "UOR-Foundation/UORust"}}}}
        self.rule = dict(pr.TRANSITION_102, base=self.fx.base, seed=self.fx.head,
                         old_image=IMAGE, new_image=OTHER_IMAGE,
                         old_lock=hashlib.sha256(json.dumps({"platforms": [], "sdk_image": IMAGE}).encode()).hexdigest(),
                         new_lock=hashlib.sha256(new.encode()).hexdigest())
        patch = unittest.mock.patch.object(pr, "TRANSITION_102", self.rule)
        patch.start()
        self.addCleanup(patch.stop)
        env = unittest.mock.patch.dict(os.environ, {
            "GITHUB_ACTIONS": "true", "GITHUB_EVENT_NAME": "pull_request",
            "GITHUB_REPOSITORY": "UOR-Foundation/UORust",
            "GITHUB_SHA": self.fx.merge, "GITHUB_EVENT_PATH": str(self.event_file)})
        env.start()
        self.addCleanup(env.stop)

    def bind(self):
        self.event_file.write_text(json.dumps(self.event))
        return self.fx.bind()

    def deny(self):
        with self.assertRaises(pr.Refused) as caught:
            self.bind()
        self.assertEqual(caught.exception.code, pr.BOUNDARY)

    def test_exact_transition_binds_new_image(self):
        record = self.bind()
        self.assertEqual(record["sdk_image"], OTHER_IMAGE)
        self.assertEqual(record["sdk_transition"]["base_register_sha256"], self.rule["baseline"])

    def test_wrong_event_or_repository_is_refused(self):
        for field, value in (("GITHUB_EVENT_NAME", "push"), ("GITHUB_REPOSITORY", "other/repo"),
                             ("GITHUB_SHA", self.fx.base), ("GITHUB_ACTIONS", "false")):
            with self.subTest(field=field), unittest.mock.patch.dict(os.environ, {field: value}):
                self.deny()
        self.event["number"] = 103
        self.deny()

    def test_wrong_head_or_fork_is_refused(self):
        self.event["pull_request"]["head"]["ref"] = "other"
        self.deny()
        self.event["pull_request"]["head"]["ref"] = self.rule["head_ref"]
        self.event["pull_request"]["head"]["repo"]["full_name"] = "other/repo"
        self.deny()

    def test_wrong_frozen_base_seed_or_lock_is_refused(self):
        for field in ("base", "seed", "old_lock", "new_lock"):
            old = self.rule[field]
            self.rule[field] = "0" * len(old)
            try:
                with self.subTest(field=field):
                    self.deny()
            finally:
                self.rule[field] = old

    def test_rust_boundary_never_uses_transition(self):
        original = pr.toolchain
        with unittest.mock.patch.object(pr, "toolchain", side_effect=lambda repo, rev, label:
                original(repo, rev, label) + (b"changed" if label == "merge" else b"")):
            self.deny()

    def test_fresh_baseline_hash_is_required_before_comparison(self):
        self.event_file.write_text(json.dumps(self.event))
        base = ("0" * 64, {}, {})
        with unittest.mock.patch.object(pr, "read", return_value=base) as read:
            with self.assertRaises(pr.Refused) as caught:
                pr.frontier(self.fx.dir, self.fx.base, self.fx.head, self.fx.merge)
            self.assertEqual(caught.exception.code, pr.BOUNDARY)
            self.assertIn("fresh strict baseline differs", caught.exception.reason)
            self.assertEqual(read.call_count, 1)

    def test_matching_baseline_still_runs_strict_frontier(self):
        self.event_file.write_text(json.dumps(self.event))
        old = {"functions": 1, "lifted": 1, "residue": 0, "foreign": 0, "effect": 0}
        new = {"functions": 1, "lifted": 0, "residue": 1, "foreign": 0, "effect": 0}
        base = (self.rule["baseline"], old, {"f": ("lifted", {})})
        candidate = ("1" * 64, new, {"f": ("residue", {})})
        with unittest.mock.patch.object(pr, "read", side_effect=[base, candidate]), \
                unittest.mock.patch.object(pr, "excepted", return_value=[]):
            with self.assertRaises(pr.Refused) as caught:
                pr.frontier(self.fx.dir, self.fx.base, self.fx.head, self.fx.merge)
            self.assertEqual(caught.exception.code, pr.FRONTIER)


class Cli(unittest.TestCase):
    def run_main(self, fx, argv):  # also called as Cli.run_main(None, fx, argv)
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
        self.assertEqual(sorted(codes), sorted([pr.BINDING, pr.BOUNDARY, pr.EVIDENCE, pr.FRONTIER, pr.FRONTIER_EVIDENCE]))
        for row in model["refusal"]:
            self.assertTrue(row["kind"] and row["message"], row)


# ------------------------------------------------ VR-01: the workspace frontier
def register(lifted, residue, foreign, effect, functions=None, rows=None, lift=True):
    """A lift register's text: [lift] counts (FUNCTIONS defaults to their
    sum) and, per table, ROWS rows (defaulting to its count)."""
    counts = {"lifted": lifted, "residue": residue, "foreign": foreign, "effect": effect}
    total = sum(counts.values()) if functions is None else functions
    out = []
    if lift:
        out.append(f"[lift]\nfunctions = {total}\n" + "".join(f"{k} = {v}\n" for k, v in counts.items()))
    held = dict(counts, **(rows or {}))
    n = 0
    for table, count in held.items():
        for _ in range(count):
            n += 1
            out.append(f'[[{table}]]\nkappa = "{n:064x}"\nfunction = "fixture::f{n}"\n')
    return "\n".join(out)


PARENT = register(4, 2, 1, 1)


class FrontierFixture(Fixture):
    """The bound merge with the registers the strict ratchet would have
    written for its base and its merge under target/ratchet/."""

    def __init__(self, base=PARENT, merge=PARENT, **sides):
        super().__init__(**sides)
        (pathlib.Path(self.dir) / ".git/info/exclude").write_text("target/\n")
        self.plant(base, merge)

    def plant(self, base, merge):
        for side, text in (("base", base), ("merge", merge)):
            path = pathlib.Path(self.dir) / pr.GENERATED[side]
            if text is None:
                path.unlink(missing_ok=True)
                continue
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(text if isinstance(text, bytes) else text.encode())

    def frontier(self, module=None, **overrides):
        args = {"base": self.base, "head": self.head, "merge": self.merge, **overrides}
        return (module or pr).frontier(self.dir, args["base"], args["head"], args["merge"])


def frontier_refusal(fx, module=None, **overrides):
    """The (code, reason) the frontier refuses FX with, or None."""
    try:
        fx.frontier(module, **overrides)
    except (module or pr).Refused as refused:
        return refused.code, refused.reason
    return None


# The cases every frontier control runs: name -> (base, merge, code, text).
WORSE = {
    "fewer lifted": (PARENT, register(3, 1, 1, 1), "CI_RATCHET_FRONTIER_REFUSED", "lifted functions fell from 4 to 3"),
    "more residue": (PARENT, register(5, 3, 0, 0), "CI_RATCHET_FRONTIER_REFUSED", "residue functions grew from 2 to 3"),
    "more unlifted": (PARENT, register(5, 1, 2, 2), "CI_RATCHET_FRONTIER_REFUSED", "unlifted functions grew from 4 to 5"),
}
UNREADABLE = {
    "absent base": (None, PARENT, "CI_RATCHET_FRONTIER_EVIDENCE_REFUSED", "no generated register"),
    "absent merge": (PARENT, None, "CI_RATCHET_FRONTIER_EVIDENCE_REFUSED", "no generated register"),
    "not toml": (PARENT, "[lift\n", "CI_RATCHET_FRONTIER_EVIDENCE_REFUSED", "not readable TOML"),
    "not utf-8": (b"\xff\xfe", PARENT, "CI_RATCHET_FRONTIER_EVIDENCE_REFUSED", "not readable TOML"),
    "no lift table": (PARENT, register(4, 2, 1, 1, lift=False), "CI_RATCHET_FRONTIER_EVIDENCE_REFUSED", "no [lift] table"),
    "empty file": ("", PARENT, "CI_RATCHET_FRONTIER_EVIDENCE_REFUSED", "no [lift] table"),
    "missing count": (PARENT.replace("foreign = 1\n", "", 1), PARENT, "CI_RATCHET_FRONTIER_EVIDENCE_REFUSED", "no integer count foreign"),
    "boolean count": (PARENT, PARENT.replace("effect = 1\n", "effect = true\n", 1), "CI_RATCHET_FRONTIER_EVIDENCE_REFUSED", "no integer count effect"),
    "negative count": (PARENT, register(4, 2, 1, -1, rows={"effect": 0}), "CI_RATCHET_FRONTIER_EVIDENCE_REFUSED", "no integer count effect"),
    "empty register": (register(0, 0, 0, 0), register(0, 0, 0, 0), "CI_RATCHET_FRONTIER_EVIDENCE_REFUSED", "counts no function"),
    "unsummed": (PARENT, register(4, 2, 1, 1, functions=7), "CI_RATCHET_FRONTIER_EVIDENCE_REFUSED", "do not sum"),
    "misstated rows": (register(40, 2, 1, 1, rows={"lifted": 4}), PARENT, "CI_RATCHET_FRONTIER_EVIDENCE_REFUSED", "states lifted = 40 and its rows hold 4"),
}


class Frontier(unittest.TestCase):
    def setUp(self):
        self.fx = FrontierFixture()

    def tearDown(self):
        self.fx.close()

    def test_an_unchanged_or_improved_frontier_passes(self):
        for merge in (PARENT, register(5, 1, 1, 1), register(4, 2, 0, 2), register(4, 1, 2, 1)):
            with self.subTest(merge=merge[:80]):
                self.fx.plant(PARENT, merge)
                record = self.fx.frontier()
                self.assertEqual(record["schema"], "uor/ci-ratchet-frontier/1")
                self.assertEqual((record["base"], record["head"], record["merge"]), (self.fx.base, self.fx.head, self.fx.merge))
                self.assertEqual(record["base_totals"], {"functions": 8, "lifted": 4, "residue": 2, "foreign": 1, "effect": 1})
                self.assertEqual(record["base_register_sha256"], hashlib.sha256(PARENT.encode()).hexdigest())
                self.assertEqual(record["merge_register_sha256"], hashlib.sha256(merge.encode()).hexdigest())

    def test_each_worse_measure_is_refused_even_when_another_improves(self):
        for name, (base, merge, code, text) in WORSE.items():
            with self.subTest(name):
                self.fx.plant(base, merge)
                self.assertEqual(frontier_refusal(self.fx)[0], code)
                self.assertIn(text, frontier_refusal(self.fx)[1])

    def test_every_worse_measure_is_named(self):
        self.fx.plant(PARENT, register(3, 3, 1, 1))
        code, reason = frontier_refusal(self.fx)
        self.assertEqual(code, pr.FRONTIER)
        for text in ("lifted functions fell from 4 to 3", "residue functions grew from 2 to 3", "unlifted functions grew from 4 to 5"):
            self.assertIn(text, reason)

    def test_missing_or_misstated_evidence_is_refused_never_passed(self):
        for name, (base, merge, code, text) in UNREADABLE.items():
            with self.subTest(name):
                self.fx.plant(base, merge)
                refusal = frontier_refusal(self.fx)
                self.assertIsNotNone(refusal, "unreadable evidence passed")
                self.assertEqual(refusal[0], code, refusal)
                self.assertIn(text, refusal[1])

    def test_the_binding_is_verified_before_the_registers_are_read(self):
        for overrides, text in (({"base": self.fx.fork}, "first parent"), ({"merge": self.fx.base}, "not the event's merge"),
                                ({"base": "main"}, "not a full 40-hex commit id")):
            with self.subTest(overrides):
                self.fx.plant(PARENT, register(3, 3, 1, 1))
                self.assertEqual(frontier_refusal(self.fx, **overrides), (pr.BINDING, unittest.mock.ANY))
                self.assertIn(text, frontier_refusal(self.fx, **overrides)[1])
        git(self.fx.dir, "checkout", "--quiet", "--detach", self.fx.base)
        self.assertEqual(frontier_refusal(self.fx)[0], pr.BINDING)

    def test_the_cli_prints_the_record_or_a_modeled_refusal(self):
        args = ["frontier", "--base", self.fx.base, "--head", self.fx.head, "--merge", self.fx.merge]
        status, out, err = Cli.run_main(None, self.fx, args)
        self.assertEqual((status, err), (0, ""))
        self.assertEqual(json.loads(out)["merge_totals"]["lifted"], 4)
        model = {row["code"]: row for row in tomllib.loads(DIAGNOSTICS.read_text())["refusal"]}
        for base, merge, code in ((PARENT, register(3, 1, 1, 1), pr.FRONTIER), (PARENT, None, pr.FRONTIER_EVIDENCE)):
            with self.subTest(code):
                self.fx.plant(base, merge)
                status, out, err = Cli.run_main(None, self.fx, args)
                self.assertEqual((status, out), (1, ""))
                row = json.loads(err)
                self.assertEqual((row["code"], row["kind"], row["message"]), (code, model[code]["kind"], model[code]["message"]))


# ------------------------------------------------ VR-01: the exception inventory
def named(rows):
    """A register of ROWS, (table, function) pairs, with its [lift] counts."""
    counts = {table: sum(1 for t, _ in rows if t == table) for table in pr.TABLES}
    out = [f"[lift]\nfunctions = {len(rows)}\n" + "".join(f"{k} = {v}\n" for k, v in counts.items())]
    out += [f'[[{table}]]\nkappa = "{n:064x}"\nfunction = "{function}"\n' for n, (table, function) in enumerate(rows, 1)]
    return "\n".join(out)


BASE_ROWS = [("lifted", "fixture::f1"), ("lifted", "fixture::f2"), ("residue", "fixture::f3"), ("residue", "fixture::f4"),
             ("foreign", "fixture::f5"), ("effect", "fixture::f6")]
BASE = named(BASE_ROWS)


def inventory(functions, decision="VR-01-SB-02", status=None, limit=4, extra=""):
    """A VR-01 inventory of one decision listing FUNCTIONS."""
    text = (f'schema = "uorust/ratchet-exceptions/1"\n\n[[decision]]\nid = "{decision}"\nratchet = "VR-01"\n'
            f'owner = "owner"\ndate = "2026-12-04"\nsource = "planted"\nrows = ["SB-02"]\nlimit = {limit}\n'
            f'statement = "planted"\n' + (f'status = "{status}"\n' if status else ""))
    for function in functions:
        text += (f'\n[[exception]]\nratchet = "VR-01"\nfunction = "{function}"\nsource = "crates/uorust/src/lib.rs:1"\n'
                 f'row = "SB-02"\ndecision = "{decision}"\npurpose = "planted"\nblocker = "planted"\n'
                 f'necessity = "planted"\nexpiry = "remove when lifted"\n{extra}')
    return text


def excepted(merge, listed=None, base=BASE, base_listed=None):
    """The frontier's (code, reason) or record for MERGE against BASE, the
    merge's commit holding LISTED as its inventory and the base's BASE_LISTED."""
    head_change = {"head.txt": "head\n", **({"model/ratchet-exceptions.toml": listed} if listed is not None else {})}
    fork = {"model/ratchet-exceptions.toml": base_listed} if base_listed is not None else None
    fx = FrontierFixture(base, merge, head_change=head_change, fork=fork)
    try:
        refusal = frontier_refusal(fx)
        return refusal if refusal else fx.frontier()
    finally:
        fx.close()


class FrontierExceptions(unittest.TestCase):
    """Planted controls of the owner-authorized VR-01 exceptions: the
    frontier leaves out exactly the listed functions and nothing else."""

    def test_a_listed_function_is_left_out_and_an_unlisted_one_still_fails(self):
        one = named(BASE_ROWS + [("residue", "fixture::new")])
        two = named(BASE_ROWS + [("residue", "fixture::new"), ("effect", "fixture::other")])
        record = excepted(one, inventory(["fixture::new"]))
        self.assertEqual(record["exceptions"], ["fixture::new"])
        self.assertEqual(record["merge_totals"]["residue"], 3)
        self.assertEqual(excepted(one)[0], pr.FRONTIER)
        code, reason = excepted(two, inventory(["fixture::new"]))
        self.assertEqual(code, pr.FRONTIER)
        self.assertIn("unlifted functions grew from 4 to 5", reason)
        self.assertNotIn("residue functions grew", reason)
        # Listing a function the base already counts makes no room.
        grown = named(BASE_ROWS + [("residue", "fixture::other")])
        code, reason = excepted(grown, inventory(["fixture::f3"]))
        self.assertEqual(code, pr.FRONTIER)
        self.assertIn("residue functions grew from 1 to 2", reason)

    def test_a_stale_entry_is_refused(self):
        code, reason = excepted(BASE, inventory(["fixture::gone"]))
        self.assertEqual(code, pr.FRONTIER)
        self.assertIn("fixture::gone: absent from the register", reason)

    def test_a_lifted_entry_is_refused(self):
        code, reason = excepted(BASE, inventory(["fixture::f1"]))
        self.assertEqual(code, pr.FRONTIER)
        self.assertIn("fixture::f1: lifted at the head (expired: remove when lifted)", reason)

    def test_a_lifted_function_never_turns_unlifted_listed_or_not(self):
        swapped = named([("residue", "fixture::f1"), ("lifted", "fixture::f2"), ("lifted", "fixture::f3"),
                         ("residue", "fixture::f4"), ("foreign", "fixture::f5"), ("effect", "fixture::f6")])
        code, reason = excepted(swapped)
        self.assertEqual(code, pr.FRONTIER)
        self.assertIn("fixture::f1 is lifted in the base and residue in the merge", reason)
        code, reason = excepted(swapped, inventory(["fixture::f1"]))
        self.assertEqual(code, pr.FRONTIER)
        self.assertIn("fixture::f1: the base lifted it", reason)

    def test_patterns_counts_and_unbounded_entries_are_refused(self):
        one = named(BASE_ROWS + [("residue", "fixture::new")])
        for label, text, code, reason in (
            ("glob", inventory(["fixture::*"]), pr.FRONTIER_EVIDENCE, "not one exact crate path"),
            ("count", inventory(["fixture::new"], extra="count = 4\n"), pr.FRONTIER_EVIDENCE, "keys outside the schema"),
            ("total", "allowed = 516\n" + inventory(["fixture::new"]), pr.FRONTIER_EVIDENCE, "keys outside the schema"),
            ("limit", inventory(["fixture::new", "fixture::f3"], limit=1), pr.FRONTIER_EVIDENCE, "allows 1 entries and 2"),
            ("status", inventory(["fixture::new"], decision="VR-01-D45-3", status="effect"), pr.FRONTIER, "allows only effect rows"),
        ):
            with self.subTest(label):
                refusal = excepted(one, text)
                self.assertEqual(refusal[0], code, refusal)
                self.assertIn(reason, refusal[1])

    def test_an_entry_ends_only_when_its_function_lifts(self):
        one = named(BASE_ROWS + [("residue", "fixture::new")])
        listed = inventory(["fixture::new"])
        self.assertEqual(excepted(one, listed, base=one, base_listed=listed)["exceptions"], ["fixture::new"])
        code, reason = excepted(one, inventory([]), base=one, base_listed=listed)
        self.assertEqual(code, pr.FRONTIER)
        self.assertIn("fixture::new: its exception was dropped", reason)
        lifted = named(BASE_ROWS + [("lifted", "fixture::new")])
        self.assertEqual(excepted(lifted, inventory([]), base=one, base_listed=listed)["exceptions"], [])


def mutant(old, new):
    """pr_ratchet.py with OLD (which it holds exactly once) replaced by NEW,
    loaded as a module: a check with its logic disabled."""
    text = SOURCE.read_text()
    assert text.count(old) == 1, f"the planted defect's anchor occurs {text.count(old)} times: {old!r}"
    path = pathlib.Path(tempfile.mkdtemp(prefix="pr-ratchet-mutant-")) / "pr_ratchet.py"
    path.write_text(text.replace(old, new))
    shutil.copy(EXCEPTIONS_SOURCE, path.parent / "ratchet_exceptions.py")
    spec = importlib.util.spec_from_file_location("pr_ratchet_mutant", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    shutil.rmtree(path.parent)
    return module


# Each check of the frontier, disabled, and the control case that catches it.
DISABLED = (
    ("the lifted floor", 'if merge["lifted"] < base["lifted"]:', "if False:", WORSE["fewer lifted"]),
    ("the residue ceiling", 'if merge["residue"] > base["residue"]:', "if False:", WORSE["more residue"]),
    ("the unlifted ceiling", "if unlifted(merge) > unlifted(base):", "if False:", WORSE["more unlifted"]),
    ("the refusal of a worse measure", "    if worse:\n", "    if False:\n", WORSE["more residue"]),
    ("the base read from the base's register", 'read(repo, GENERATED["base"], "base")', 'read(repo, GENERATED["merge"], "base")', WORSE["fewer lifted"]),
    ("an absent register", "    except OSError:\n        raise Refused(FRONTIER_EVIDENCE",
     "    except OSError:\n        return \"\", dict(functions=8, lifted=4, residue=2, foreign=1, effect=1)\n        raise Refused(FRONTIER_EVIDENCE",
     UNREADABLE["absent merge"]),
    ("readable TOML", "    except (UnicodeDecodeError, tomllib.TOMLDecodeError) as error:\n        raise Refused(FRONTIER_EVIDENCE",
     "    except (UnicodeDecodeError, tomllib.TOMLDecodeError) as error:\n        return dict(functions=8, lifted=4, residue=2, foreign=1, effect=1)\n        raise Refused(FRONTIER_EVIDENCE",
     UNREADABLE["not toml"]),
    ("the [lift] table", "if not isinstance(lift, dict):", "if False:", UNREADABLE["no lift table"]),
    ("integer counts", "if type(value) is not int or value < 0:", "if False:", UNREADABLE["boolean count"]),
    ("non-negative counts", "if type(value) is not int or value < 0:", "if type(value) is not int:", UNREADABLE["negative count"]),
    ("an empty register", 'if counts["functions"] == 0:', "if False:", UNREADABLE["empty register"]),
    ("the sum of the tables", 'if sum(counts[table] for table in TABLES) != counts["functions"]:', "if False:", UNREADABLE["unsummed"]),
    ("the rows behind each count", "if not isinstance(rows, list) or len(rows) != counts[table]:", "if False:", UNREADABLE["misstated rows"]),
)


class FrontierControls(unittest.TestCase):
    """Planted defects: each check of the frontier with its logic disabled
    lets its control case through, and the committed check refuses it, so no
    control passes by accident."""

    def test_each_disabled_check_lets_its_case_through(self):
        for name, old, new, (base, merge, code, text) in DISABLED:
            with self.subTest(name):
                fx = FrontierFixture(base, merge)
                try:
                    refusal = frontier_refusal(fx)
                    self.assertEqual(refusal[0], code)
                    self.assertIn(text, refusal[1])
                    module = mutant(old, new)
                    try:
                        disabled = frontier_refusal(fx, module)
                    except Exception as crash:  # a disabled check may fail differently; never as this refusal
                        disabled = ("crash", repr(crash))
                    self.assertTrue(disabled is None or text not in disabled[1],
                                    f"{name} disabled still refuses: {disabled}")
                finally:
                    fx.close()

    def test_a_skipped_binding_lets_a_foreign_checkout_through(self):
        fx = FrontierFixture()
        try:
            git(fx.dir, "checkout", "--quiet", "--detach", fx.base)
            self.assertEqual(frontier_refusal(fx)[0], pr.BINDING)
            module = mutant("    binding = bind(repo, base, head, merge)\n",
                            '    binding = {"base": base, "head": head, "merge": merge, "tree": None}\n')
            self.assertIsNone(frontier_refusal(fx, module))
        finally:
            fx.close()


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
        (pathlib.Path(self.bin) / "cargo").write_text(f'#!/bin/sh\necho "$@" >>{self.log}\n')
        os.chmod(pathlib.Path(self.bin) / "cargo", 0o755)

    def tearDown(self):
        shutil.rmtree(self.bin)
        if self.fx:
            self.fx.close()

    def fixture(self, **sides):
        self.fx = Fixture(**sides)
        for path in ("scripts/ci/pr_ratchet.py", "scripts/ci/ratchet_exceptions.py", "model/ci-ratchet-diagnostics.toml"):
            target = pathlib.Path(self.fx.dir) / path
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(ROOT / path, target)
        (pathlib.Path(self.fx.dir) / ".git/info/exclude").write_text("target/\nscripts/\nmodel/\n")
        return self.fx

    def ratchet(self, base, strict):
        script = pathlib.Path(self.bin) / "ratchet.sh"
        script.write_text(interpolate(recipe("ratchet"), base=base, strict=strict))
        env = {**os.environ, "PATH": f"{self.bin}:{os.environ['PATH']}"}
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
        # UE-18's exception step leaves out only listed functions: with none
        # listed, the registers certify ratchet compares are both sides' own.
        for side in ("base.toml", "head.toml"):
            self.assertEqual((target / "ue-18" / side).read_text(), (target / side).read_text())
        last = self.calls()[-1]
        self.assertIn("certify ratchet --register target/ratchet/ue-18/head.toml", last)
        self.assertIn("--base-register target/ratchet/ue-18/base.toml --base-manifest target/ratchet-base/crates/certified/manifest.toml", last)

    def test_the_frontier_reads_the_pair_the_strict_ratchet_wrote(self):
        """VR-01 on CI-07's own pair: the strict ratchet writes the base's and
        the merge's registers, and the frontier compares exactly those, bound
        to the same base, head and merge, its refusal failing the step."""
        better, worse = register(5, 1, 1, 1), register(5, 3, 0, 0)
        for merge, status, code in ((better, 0, None), (worse, 1, "CI_RATCHET_FRONTIER_REFUSED")):
            with self.subTest(status=status):
                fx = self.fixture(fork={"frontier.toml": PARENT}, head_change={"frontier.toml": merge})
                run = self.ratchet(fx.base, "strict")
                self.assertEqual(run.returncode, 0, run.stderr)
                target = pathlib.Path(fx.dir) / "target/ratchet"
                self.assertEqual(((target / "base.toml").read_text(), (target / "head.toml").read_text()), (PARENT, merge))
                check = subprocess.run(
                    ["python3", "-I", "scripts/ci/pr_ratchet.py", "frontier", "--base", fx.base, "--head", fx.head, "--merge", fx.merge],
                    cwd=fx.dir, capture_output=True, text=True)
                self.assertEqual(check.returncode, status, check.stderr)
                if code:
                    self.assertEqual(json.loads(check.stderr)["code"], code)
                    self.assertIn("residue functions grew from 2 to 3", check.stderr)
                else:
                    record = json.loads(check.stdout)
                    self.assertEqual((record["base"], record["merge"]), (fx.base, fx.merge))
                    self.assertEqual(record["merge_totals"]["lifted"], 5)
                fx.close()
                self.fx = None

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
    return out + frontier_audit(job)


FRONTIER_RUN = 'python3 -I scripts/ci/pr_ratchet.py frontier --base "$BASE_SHA" --head "$HEAD_SHA" --merge "$MERGE_SHA"'


def steps(job):
    """The pr-ratchet job's steps, each as its lines."""
    out = []
    for line in job:
        if line.startswith("      - "):
            out.append([])
        if out:
            out[-1].append(line)
    return out


def frontier_audit(job):
    """Each reason the pr-ratchet job does not run VR-01's frontier on CI-07's
    bound pair after the strict ratchet, with a failure failing the job."""
    out = []
    found = steps(job)
    ratchet = [i for i, step in enumerate(found) if any('just ratchet $BASE_SHA strict' in line for line in step)]
    frontier = [i for i, step in enumerate(found) if any(FRONTIER_RUN in line for line in step)]
    if len(frontier) != 1:
        return [f"{PR_JOB}: it does not compare the workspace frontier of the bound revisions exactly once"]
    if not ratchet or frontier[0] < ratchet[0]:
        out.append(f"{PR_JOB}: it compares the frontier before the strict ratchet generated the registers")
    step = found[frontier[0]]
    text = "\n".join(step)
    if "set -euo pipefail" not in text or text.index("set -euo pipefail") > text.index(FRONTIER_RUN):
        out.append(f"{PR_JOB}: the frontier step does not fail on a failed comparison (set -euo pipefail)")
    for line in step:
        if line.strip().startswith(("if:", "- if:")):
            out.append(f"{PR_JOB}: the frontier step has its own condition")
    if "||" in text:
        out.append(f"{PR_JOB}: the frontier step can mask a refusal with ||")
    if any("continue-on-error" in line for line in job):
        out.append(f"{PR_JOB}: a step continues on error")
    return out


class Workflow(unittest.TestCase):
    def setUp(self):
        self.text = WORKFLOW.read_text()

    def test_the_committed_workflow_passes(self):
        self.assertEqual(audit(self.text), [])
        found = jobs(self.text)
        self.assertEqual(set(found), {"plan", "export", "diagnose", "land", "land_branch", "gate", "agree", "attest_proposal", PR_JOB})
        self.assertEqual(block(found["land"], 4, "permissions"), ["contents: read", "actions: read"])
        self.assertIn("--worktree --writer certified", "\n".join(found["land"]))
        self.assertNotIn("land-certified.sh", "\n".join(found["land"]))
        self.assertIn("github.ref != 'refs/heads/main'", key(found["land_branch"], 4, "if"))
        gate = "\n".join(found["gate"])
        self.assertIn('proposal_qualify.py . "$GITHUB_SHA"', gate)
        self.assertLess(gate.index('git checkout --detach "$candidate"'),
                        gate.index('just ratchet $GITHUB_SHA strict'))
        self.assertLess(gate.index('just ratchet $GITHUB_SHA strict'),
                        gate.index('just certified-gate'))
        self.assertIn('identity.json', gate)
        self.assertIn('runner: [ubuntu-24.04, ubuntu-24.04-arm]', gate)
        self.assertIn('run: [1, 2]', gate)
        agree = "\n".join(found["agree"])
        self.assertIn('for runner in ubuntu-24.04 ubuntu-24.04-arm', agree)
        self.assertIn('cmp "$(dirname "$f")/identity.json"', agree)
        self.assertEqual(key(found["attest_proposal"], 4, "needs"), "[land, agree]")
        self.assertIn("needs.agree.result == 'success'", key(found["attest_proposal"], 4, "if"))
        self.assertIn('sha256sum --check -', "\n".join(found["attest_proposal"]))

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
        self.plant(f"if: ${{{{ {guard}!cancelled() && needs.plan.result", "if: ${{ !cancelled() && needs.plan.result", "land: its condition", count=2)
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
                   "it names GH_TOKEN", count=2)
        self.plant("  pull_request:\n    branches: [main]", "  pull_request_target:\n    branches: [main]", "pull_request_target")
        self.plant("  pull_request:\n    branches: [main]", "  pull_request:\n    branches: ['**']", "not confined to main")
        self.plant("      - 'Justfile'\n      - '.github/workflows/certified.yml'\n  workflow_dispatch:",
                   "      - '.github/workflows/certified.yml'\n  workflow_dispatch:", "are not the push paths")
        self.plant('scripts/ci/sdk.sh "just ratchet $BASE_SHA strict"', "scripts/ci/sdk.sh 'just ratchet HEAD~1'",
                   "does not run the strict ratchet")
        self.plant('scripts/ci/sdk.sh "just ratchet $BASE_SHA strict"', 'scripts/ci/sdk.sh "just ratchet $BASE_SHA"',
                   "does not run the strict ratchet")
        self.plant("          BASE_SHA: ${{ github.event.pull_request.base.sha }}\n          HEAD_SHA",
                   "          BASE_SHA: ${{ github.event.pull_request.head.sha }}\n          HEAD_SHA", "BASE_SHA is not", count=2)
        self.plant("          MERGE_SHA: ${{ github.sha }}", "          MERGE_SHA: ${{ github.event.pull_request.head.sha }}", "MERGE_SHA is not", count=2)
        self.plant("      - name: Check out the prospective merge commit\n        uses: " + CHECKOUT,
                   "      - name: Check out the prospective merge commit\n        uses: actions/checkout@v4", "not the pinned checkout")
        self.plant("    if: github.event_name == 'pull_request'\n", "    if: always()\n", "pull_request event alone")
        self.plant('scripts/ci/sdk.sh "just ratchet $BASE_SHA strict"', 'scripts/ci/sdk.sh "git fetch origin main && just ratchet origin/main strict"',
                   "it compares against origin/main")
        self.plant("  cancel-in-progress: ${{ github.event_name == 'pull_request' }}", "  cancel-in-progress: true",
                   "concurrency")

    def test_each_planted_frontier_defect_is_refused(self):
        """VR-01: the frontier step removed, moved before the ratchet, made
        unable to fail, or given a condition is refused."""
        self.plant(FRONTIER_RUN, 'python3 -I scripts/ci/pr_ratchet.py bind --base "$BASE_SHA" --head "$HEAD_SHA" --merge "$MERGE_SHA" >/dev/null',
                   "does not compare the workspace frontier")
        self.plant(FRONTIER_RUN, FRONTIER_RUN.replace("$BASE_SHA", "$HEAD_SHA", 1), "does not compare the workspace frontier")
        self.plant(FRONTIER_RUN, FRONTIER_RUN + " || true", "can mask a refusal")
        self.plant("          set -euo pipefail\n          {\n            echo '## Workspace frontier",
                   "          {\n            echo '## Workspace frontier", "does not fail on a failed comparison")
        self.plant("      - name: The workspace frontier of the merge against the bound base\n",
                   "      - name: The workspace frontier of the merge against the bound base\n        if: false\n",
                   "has its own condition")
        self.plant("      - name: The workspace frontier of the merge against the bound base\n",
                   "      - name: The workspace frontier of the merge against the bound base\n        continue-on-error: true\n",
                   "continues on error")
        job = jobs(self.text)[PR_JOB]
        found = steps(job)
        head = job[:job.index(found[0][0])]
        found[-1], found[-2] = found[-2], found[-1]
        moved = head + [line for step in found for line in step]
        self.assertTrue(any("before the strict ratchet" in r for r in frontier_audit(moved)), frontier_audit(moved))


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
    "Frontier.test_an_unchanged_or_improved_frontier_passes",
    "Frontier.test_each_worse_measure_is_refused_even_when_another_improves",
    "Frontier.test_every_worse_measure_is_named",
    "Frontier.test_missing_or_misstated_evidence_is_refused_never_passed",
    "Frontier.test_the_binding_is_verified_before_the_registers_are_read",
    "Frontier.test_the_cli_prints_the_record_or_a_modeled_refusal",
    "FrontierControls.test_a_skipped_binding_lets_a_foreign_checkout_through",
    "FrontierControls.test_each_disabled_check_lets_its_case_through",
    "FrontierExceptions.test_a_lifted_entry_is_refused",
    "FrontierExceptions.test_a_lifted_function_never_turns_unlifted_listed_or_not",
    "FrontierExceptions.test_a_listed_function_is_left_out_and_an_unlisted_one_still_fails",
    "FrontierExceptions.test_a_stale_entry_is_refused",
    "FrontierExceptions.test_an_entry_ends_only_when_its_function_lifts",
    "FrontierExceptions.test_patterns_counts_and_unbounded_entries_are_refused",
    "Inventory.test_incomplete_results_are_refused",
    "Inventory.test_the_vr_01_selection_is_complete_and_its_own",
    "StrictRecipe.test_a_base_not_named_by_its_full_id_fails_closed",
    "StrictRecipe.test_a_base_without_its_manifest_fails_closed",
    "StrictRecipe.test_a_base_without_its_register_fails_closed",
    "StrictRecipe.test_a_strict_ratchet_compares_the_bases_own_register",
    "StrictRecipe.test_mains_unstrict_ratchet_is_unchanged",
    "StrictRecipe.test_the_frontier_reads_the_pair_the_strict_ratchet_wrote",
    "StrictRecipe.test_the_strict_check_precedes_every_build",
    "Transition102.test_exact_transition_binds_new_image",
    "Transition102.test_fresh_baseline_hash_is_required_before_comparison",
    "Transition102.test_matching_baseline_still_runs_strict_frontier",
    "Transition102.test_rust_boundary_never_uses_transition",
    "Transition102.test_wrong_event_or_repository_is_refused",
    "Transition102.test_wrong_frozen_base_seed_or_lock_is_refused",
    "Transition102.test_wrong_head_or_fork_is_refused",
    "Workflow.test_each_planted_defect_is_refused",
    "Workflow.test_each_planted_frontier_defect_is_refused",
    "Workflow.test_the_committed_workflow_passes",
)


# VR-01's controls, which `--only vr-01` runs alone.
VR01_NAMES = tuple(name for name in REQUIRED_NAMES if name.startswith(("Frontier.", "FrontierControls.", "FrontierExceptions.")) or name in (
    "Cli.test_every_code_is_modeled_and_emitted",
    "Inventory.test_incomplete_results_are_refused",
    "Inventory.test_the_vr_01_selection_is_complete_and_its_own",
    "StrictRecipe.test_the_frontier_reads_the_pair_the_strict_ratchet_wrote",
    "Workflow.test_the_committed_workflow_passes",
    "Workflow.test_each_planted_frontier_defect_is_refused",
))


def discovered(only=None):
    suite = unittest.TestSuite()
    for case in (value for value in list(globals().values())
                 if isinstance(value, type) and issubclass(value, unittest.TestCase) and value is not unittest.TestCase):
        for test in unittest.defaultTestLoader.loadTestsFromTestCase(case):
            if only is None or f"{type(test).__name__}.{test._testMethodName}" in only:
                suite.addTest(test)
    return suite, sorted(f"{type(t).__name__}.{t._testMethodName}" for t in suite)


def complete_result(result, names, required=REQUIRED_NAMES):
    """Only exactly the required controls, all run and all passed."""
    return (len(required) > 0 and tuple(names) == tuple(required) and result.testsRun == len(required) and result.wasSuccessful()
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

    def test_the_vr_01_selection_is_complete_and_its_own(self):
        self.assertEqual(sorted(VR01_NAMES), list(VR01_NAMES))
        self.assertLessEqual(set(VR01_NAMES), set(REQUIRED_NAMES))
        self.assertEqual(discovered(VR01_NAMES)[1], list(VR01_NAMES))
        clean = unittest.TestResult()
        clean.testsRun = len(VR01_NAMES)
        self.assertTrue(complete_result(clean, VR01_NAMES, VR01_NAMES))
        self.assertFalse(complete_result(clean, VR01_NAMES[1:], VR01_NAMES))
        self.assertFalse(complete_result(clean, VR01_NAMES, REQUIRED_NAMES))
        empty = unittest.TestResult()
        self.assertFalse(complete_result(empty, (), ()))


def main(argv):
    selections = {(): ("CI-07", REQUIRED_NAMES), ("--only", "vr-01"): ("VR-01", VR01_NAMES)}
    if tuple(argv) not in selections:
        print(f"usage: test_pr_ratchet.py [--only vr-01], not {argv}", file=sys.stderr)
        return 2
    label, required = selections[tuple(argv)]
    suite, names = discovered(None if required is REQUIRED_NAMES else required)
    result = unittest.TextTestRunner(verbosity=1).run(suite)
    if complete_result(result, names, required):
        return 0
    missing, unexpected = sorted(set(required) - set(names)), sorted(set(names) - set(required))
    print(f"{label}: controls incomplete: missing {missing}, unexpected {unexpected}, ran {result.testsRun} of "
          f"{len(required)}, skipped {len(result.skipped)}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
