"""CI-03: the crates merge admits each shard's artifact only for its own
planned crate, by exact inventory, and refuses everything else with the
modeled CI_ARTIFACT_REFUSED; the rendered workflow runs exactly this gate."""

import hashlib
import importlib.util
import io
import json
import os
import pathlib
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import tomllib
import unittest
from contextlib import redirect_stdout

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = ROOT / "scripts/ci/admit_crates.py"
spec = importlib.util.spec_from_file_location("admit_crates", SOURCE)
admit_crates = importlib.util.module_from_spec(spec)
spec.loader.exec_module(admit_crates)


def frontier(name, version):
    return f"# The {name} register (written by `uorust crate {name}@{version}`; do not edit): every body\n\nbodies = 3\ntranslated = 1\n"


class Admission(unittest.TestCase):
    def setUp(self):
        self.tmp = pathlib.Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.artifacts = self.tmp / "artifacts"
        self.out = self.tmp / "registers"
        self.receipt = self.tmp / "admission.json"
        self.artifacts.mkdir()
        self.crates = [{"name": "serde", "version": "1.0.0"}, {"name": "rand", "version": "0.9.1"}]
        # The plan's sentinel beside the shards' artifacts, as one download
        # of `crate-register-*` lays it out, and every shard job a success.
        (self.artifacts / admit_crates.SENTINEL).mkdir()
        (self.artifacts / admit_crates.SENTINEL / admit_crates.SENTINEL_FILE).write_text("[]")
        self.conclusions = {}

    def shard(self, name, version, seconds=b"41\n", register=None):
        """The artifact a well-behaved shard uploads for NAME@VERSION."""
        root = self.artifacts / f"crate-register-{name}"
        (root / name).mkdir(parents=True)
        (root / f"{name}@{version}").write_bytes(seconds)
        files = {"frontier.toml": frontier(name, version), "lib.toml": "rows = 1\n"} if register is None else register
        for leaf, text in files.items():
            (root / name / leaf).write_text(text)
        return root

    def job_list(self, crates):
        """The run's jobs as the jobs API lists them: ID, run, head, attempt
        and steps (the lift's and the upload's conclusions)."""
        jobs = [{"id": 1, "run_id": 77, "run_attempt": 1, "head_sha": "a" * 40, "name": "build uorust and plan the crates",
                 "status": "completed", "conclusion": "success", "steps": []}]
        for i, c in enumerate(crates if isinstance(crates, list) else []):
            status, conclusion, *rest = self.conclusions.get(c["name"], ("completed", "success"))
            upload = rest[0] if rest else ("success" if status == "completed" else None)
            attempt = rest[1] if len(rest) > 1 else 1
            steps = [{"name": admit_crates.LIFT_STEP, "conclusion": conclusion}] + ([{"name": admit_crates.UPLOAD_STEP, "conclusion": upload}] if upload else [])
            if status is not None:
                jobs.append({"id": 100 + i, "run_id": 77, "run_attempt": attempt, "head_sha": "a" * 40, "name": f"lift {c['name']}@{c['version']}",
                             "status": status, "conclusion": conclusion, "steps": steps})
        return jobs

    def write_jobs(self, crates, jobs=None, per_page=100, total=None):
        """JOBS as `gh api --paginate --slurp` writes them: every page whole."""
        jobs = self.job_list(crates) if jobs is None else jobs
        pages = [{"total_count": len(jobs) if total is None else total, "jobs": jobs[i:i + per_page]} for i in range(0, max(len(jobs), 1), per_page)]
        path = self.tmp / "jobs.json"
        path.write_text(json.dumps(pages))
        return path

    def run_admit(self, crates=None, jobs=None):
        crates = self.crates if crates is None else crates
        plan = self.tmp / "plan.json"
        plan.write_text(json.dumps(crates))
        # The sentinel holds the plan's own bytes.
        for sentinel in (self.artifacts / admit_crates.SENTINEL / admit_crates.SENTINEL_FILE, self.artifacts / admit_crates.SENTINEL_FILE):
            if sentinel.exists():
                sentinel.write_text(json.dumps(crates))
        jobs = self.write_jobs(crates) if jobs is None else jobs
        with redirect_stdout(io.StringIO()) as out:
            admit_crates.admit(str(plan), str(self.artifacts), str(self.out), str(self.receipt), str(jobs))
        receipt = json.loads(self.receipt.read_text())
        return {row.get("name", row["artifact"]): row for row in receipt["crates"]}, out.getvalue()

    def verdict(self):
        with redirect_stdout(io.StringIO()) as out:
            status = admit_crates.verdict(str(self.receipt), str(self.tmp / "plan.json"))
        return status, out.getvalue()

    def landed(self):
        return sorted(str(p.relative_to(self.out)) for p in self.out.rglob("*") if p.is_file())

    def test_admits_exact_inventory_with_digests(self):
        self.shard("serde", "1.0.0")
        self.shard("rand", "0.9.1")
        rows, out = self.run_admit()
        self.assertEqual({k: r["status"] for k, r in rows.items()}, {"serde": "admitted", "rand": "admitted"})
        self.assertEqual(self.landed(), ["rand/frontier.toml", "rand/lib.toml", "rand@0.9.1",
                                         "serde/frontier.toml", "serde/lib.toml", "serde@1.0.0"])
        for row in rows.values():
            for f in row["files"]:
                data = (self.out / f["path"]).read_bytes()
                self.assertEqual(f["sha256"], hashlib.sha256(data).hexdigest())
                self.assertEqual(f["bytes"], len(data))
            manifest = "".join(f"{f['sha256']} {f['bytes']} {f['path']}\n" for f in row["files"])
            self.assertEqual(row["manifest"], hashlib.sha256(manifest.encode()).hexdigest())
            self.assertIn(row["manifest"], out)
        self.assertEqual(self.verdict()[0], 0)

    def test_a_failed_build_is_an_attempt(self):
        self.conclusions["serde"] = ("completed", "failure")
        root = self.artifacts / "crate-register-serde"
        root.mkdir()
        (root / "serde@1.0.0").write_bytes(b"12")
        rows, _ = self.run_admit(self.crates[:1])
        self.assertEqual((rows["serde"]["status"], rows["serde"]["shard"]), ("admitted", "failure"))
        self.assertEqual(self.landed(), ["serde@1.0.0"])

    def test_absent_only_when_its_shard_did_not_succeed(self):
        self.shard("serde", "1.0.0")
        for conclusion, upload in (("failure", "failure"), ("cancelled", "cancelled"), ("skipped", "skipped"), ("timed_out", "skipped")):
            with self.subTest(conclusion):
                self.conclusions["rand"] = ("completed", conclusion, upload)
                shutil.rmtree(self.out, ignore_errors=True)
                rows, _ = self.run_admit()
                self.assertEqual((rows["rand"]["status"], rows["rand"]["shard"], rows["rand"]["upload"]), ("absent", conclusion, upload))
                self.assertEqual(self.verdict()[0], 0)

    def test_a_failed_shard_whose_upload_succeeded_must_have_its_artifact(self):
        """Run 46117428696: lift adler2@2.0.1 failed and still uploaded its
        attempt. Absence is the upload step's word, not the shard's."""
        self.conclusions["rand"] = ("completed", "failure", "success")
        self.shard("serde", "1.0.0")
        rows, _ = self.run_admit()
        self.assert_refused(rows, "rand", "its upload step succeeded but no artifact reached the merge")
        self.conclusions["rand"] = ("completed", "failure", None)
        shutil.rmtree(self.out)
        rows, _ = self.run_admit()
        self.assert_refused(rows, "rand", "no evidence of its upload step")

    def test_a_successful_shard_without_its_artifact_is_refused(self):
        """The reconciliation the review asked for: a shard that succeeded
        uploaded its attempt, so its missing artifact is lost evidence, not
        a crate that did not build."""
        self.shard("serde", "1.0.0")
        rows, _ = self.run_admit()
        self.assert_refused(rows, "rand", "its upload step succeeded but no artifact reached the merge")
        self.assertEqual(rows["serde"]["status"], "admitted")

    def test_inventory_gaps_and_failures_refuse(self):
        self.shard("serde", "1.0.0")
        self.shard("rand", "0.9.1")
        with self.subTest("no job for a crate"):
            self.conclusions["rand"] = (None, None)
            rows, _ = self.run_admit()
            self.assert_refused(rows, "rand", "no shard job lift rand@0.9.1 in this run")
            self.assertEqual(rows["serde"]["status"], "admitted")
        with self.subTest("job not completed"):
            shutil.rmtree(self.out)
            self.conclusions["rand"] = ("in_progress", None)
            rows, _ = self.run_admit()
            self.assert_refused(rows, "rand", "its shard job is in_progress, not completed")
        listed = self.job_list(self.crates)
        duplicate_id = [dict(j) for j in listed]
        duplicate_id[2]["id"] = duplicate_id[1]["id"]
        duplicate_name = listed + [dict(listed[1], id=999)]
        bad = {
            "empty inventory": "[]",
            "malformed": "{not json",
            "a page that is not a page": json.dumps([[]]),
            "pages disagree on the total": json.dumps([{"total_count": 3, "jobs": listed[:2]}, {"total_count": 4, "jobs": listed[2:]}]),
            "fewer jobs than counted": json.dumps([{"total_count": len(listed) + 1, "jobs": listed}]),
            "duplicate job ID": json.dumps([{"total_count": len(listed), "jobs": duplicate_id}]),
            "duplicate job name": json.dumps([{"total_count": len(duplicate_name), "jobs": duplicate_name}]),
        }
        for label, text in bad.items():
            with self.subTest(label):
                shutil.rmtree(self.out, ignore_errors=True)
                jobs = self.tmp / "jobs-bad.json"
                jobs.write_text(text)
                rows, _ = self.run_admit(jobs=jobs)
                self.assertEqual({r["status"] for r in rows.values()}, {"refused"}, rows)
                self.assertEqual(self.landed(), [])
        with self.subTest("the API read failed"):
            shutil.rmtree(self.out, ignore_errors=True)
            rows, _ = self.run_admit(jobs=self.tmp / "never-written.json")
            self.assertEqual({r["status"] for r in rows.values()}, {"refused"})
            self.assertIn("FileNotFoundError", rows["serde"]["reason"])

    def test_sentinel_layouts(self):
        """No shard uploaded: the lone sentinel's file is the whole download.
        Without the sentinel no layout can say which artifact is whose."""
        shutil.rmtree(self.artifacts)
        self.artifacts.mkdir()
        (self.artifacts / admit_crates.SENTINEL_FILE).write_text(json.dumps(self.crates))
        self.conclusions = {"serde": ("completed", "failure", "skipped"), "rand": ("completed", "cancelled", "cancelled")}
        rows, _ = self.run_admit()
        self.assertEqual({r["status"] for r in rows.values()}, {"absent"})
        self.conclusions = {}
        rows, _ = self.run_admit()
        self.assertEqual({r["status"] for r in rows.values()}, {"refused"})
        for label, plant in (("no sentinel", lambda: (self.artifacts / admit_crates.SENTINEL_FILE).unlink()),
                             ("flattened shard", lambda: (self.artifacts / "serde@1.0.0").write_text("4"))):
            with self.subTest(label):
                plant()
                rows, _ = self.run_admit()
                self.assertEqual({r["status"] for r in rows.values()}, {"refused"})
                self.assertIn("neither the sentinel beside the artifacts nor the sentinel alone", rows["serde"]["reason"])

    def test_register_digest_is_the_parity_oracle(self):
        """The full manifest includes the attempt's seconds, which differ
        between runs of the same output; the register digest does not."""
        def admitted(seconds, lib="rows = 1\n", register=True):
            self.setUp()
            if register:
                self.shard("serde", "1.0.0", seconds=seconds, register={"frontier.toml": frontier("serde", "1.0.0"), "lib.toml": lib})
            else:
                root = self.artifacts / "crate-register-serde"
                root.mkdir()
                (root / "serde@1.0.0").write_bytes(seconds)
                # An attempt-only artifact is a failed lift's.
                self.conclusions["serde"] = ("completed", "failure", "success")
            rows, _ = self.run_admit(self.crates[:1])
            return rows["serde"]
        a, b = admitted(b"109\n"), admitted(b"83\n")
        self.assertNotEqual(a["manifest"], b["manifest"])
        self.assertEqual((a["kind"], a["register"]), (b["kind"], b["register"]))
        self.assertEqual(a["kind"], "register-bearing")
        changed = admitted(b"109\n", lib="rows = 2\n")
        self.assertNotEqual(changed["register"], a["register"])
        attempt = admitted(b"109\n", register=False)
        self.assertEqual((attempt["kind"], attempt["register"]), ("attempt-only", None))

    def test_verdict_rederives_the_receipt(self):
        """A receipt that is not exactly this run's admission of exactly the
        plan is a refusal, whatever its rows claim."""
        self.shard("serde", "1.0.0")
        self.shard("rand", "0.9.1")
        self.run_admit()
        good = json.loads(self.receipt.read_text())
        self.assertEqual(self.verdict()[0], 0)

        def row(receipt, name):
            return next(r for r in receipt["crates"] if r.get("name") == name)
        plants = {
            "no crates": lambda r: r.update(crates=[]),
            "unknown status": lambda r: row(r, "serde").update(status="lifted"),
            "admitted without files": lambda r: row(r, "serde").pop("files"),
            "missing row": lambda r: r["crates"].remove(row(r, "rand")),
            "duplicate row": lambda r: r["crates"].append(dict(row(r, "rand"))),
            "unplanned crate": lambda r: r["crates"].append({**row(r, "rand"), "name": "evil", "artifact": "crate-register-evil"}),
            "other version": lambda r: row(r, "rand").update(version="9.9.9"),
            "other artifact": lambda r: row(r, "rand").update(artifact="crate-register-serde"),
            "tampered manifest": lambda r: row(r, "serde").update(manifest="0" * 64),
            "tampered register digest": lambda r: row(r, "serde").update(register="0" * 64),
            "wrong kind": lambda r: row(r, "serde").update(kind="attempt-only"),
            # The digests are recomputed, so only containment can refuse it.
            "file outside its crate": lambda r: (row(r, "serde")["files"].append({"path": "rand/frontier.toml", "bytes": 1, "sha256": "0" * 64}),
                                                 row(r, "serde").update(manifest=admit_crates.digest(row(r, "serde")["files"]),
                                                                        register=admit_crates.digest([f for f in row(r, "serde")["files"] if "@" not in f["path"]]))),
            "negative size": lambda r: row(r, "serde")["files"][0].update(bytes=-1),
            "bad sha256": lambda r: row(r, "serde")["files"][0].update(sha256="xyz"),
            "missing attempt": lambda r: row(r, "serde").update(files=[f for f in row(r, "serde")["files"] if "@" not in f["path"]]),
            "register without frontier": lambda r: row(r, "serde").update(files=[f for f in row(r, "serde")["files"] if not f["path"].endswith("frontier.toml")]),
            "absent without upload evidence": lambda r: r["crates"].__setitem__(r["crates"].index(row(r, "rand")), {"name": "rand", "version": "0.9.1", "artifact": "crate-register-rand", "status": "absent", "shard": "failure", "lift": "failure", "upload": "success", "attempt": 1, "carried": False}),
            "admitted without upload success": lambda r: row(r, "serde").update(upload="failure"),
            "a register without lift success": lambda r: row(r, "serde").update(lift="failure"),
            # Self-consistent but for the lift: an attempt-only row whose lift succeeded.
            "a successful lift without its register": lambda r: (row(r, "serde").update(files=[f for f in row(r, "serde")["files"] if "@" in f["path"]]),
                                                                 row(r, "serde").update(manifest=admit_crates.digest(row(r, "serde")["files"]), kind="attempt-only", register=None)),
            "unplanned row that admits": lambda r: r["crates"].append({"artifact": "crate-register-evil", "status": "admitted", "reason": ""}),
            "extra top-level key": lambda r: r.update(trusted=True),
        }
        import copy
        for label, plant in plants.items():
            with self.subTest(label):
                receipt = copy.deepcopy(good)
                plant(receipt)
                self.receipt.write_text(json.dumps(receipt))
                status, out = self.verdict()
                self.assertEqual(status, 1, label)
                self.assertEqual(json.loads(out)["code"], "CI_ARTIFACT_REFUSED")
                self.assertIn("no valid admission receipt", out)
        with self.subTest("another run's receipt"):
            self.receipt.write_text(json.dumps(good))
            old = os.environ.get("GITHUB_RUN_ID")
            os.environ["GITHUB_RUN_ID"] = "999"
            try:
                self.assertEqual(self.verdict()[0], 1)
            finally:
                if old is None:
                    del os.environ["GITHUB_RUN_ID"]
                else:
                    os.environ["GITHUB_RUN_ID"] = old

    def test_contradictory_job_and_artifact_evidence(self):
        """An artifact is admitted only as its shard's latest execution says
        it uploaded; a register only as its lift says it succeeded."""
        with self.subTest("a stale artifact beside a failed upload"):
            self.shard("serde", "1.0.0")
            self.conclusions["serde"] = ("completed", "failure", "failure")
            rows, _ = self.run_admit(self.crates[:1])
            self.assert_refused(rows, "serde", "an artifact its shard's latest upload step did not make")
        for label, upload in (("a skipped upload", "skipped"), ("no upload record", None)):
            with self.subTest(label):
                self.setUp()
                self.shard("serde", "1.0.0")
                self.conclusions["serde"] = ("completed", "success", upload) if upload else ("completed", "success", "")
                rows, _ = self.run_admit(self.crates[:1])
                self.assertEqual(rows["serde"]["status"], "refused")
        with self.subTest("a register from a failed lift"):
            self.setUp()
            self.shard("serde", "1.0.0")
            self.conclusions["serde"] = ("completed", "failure", "success")
            rows, _ = self.run_admit(self.crates[:1])
            self.assert_refused(rows, "serde", "a register its lift did not produce")
        with self.subTest("a successful lift without its register"):
            self.setUp()
            root = self.artifacts / "crate-register-serde"
            root.mkdir()
            (root / "serde@1.0.0").write_bytes(b"12")
            rows, _ = self.run_admit(self.crates[:1])
            self.assert_refused(rows, "serde", "a successful lift without its register")
        with self.subTest("an attempt from a failed lift"):
            self.setUp()
            root = self.artifacts / "crate-register-serde"
            root.mkdir()
            (root / "serde@1.0.0").write_bytes(b"12")
            self.conclusions["serde"] = ("completed", "failure", "success")
            rows, _ = self.run_admit(self.crates[:1])
            self.assertEqual((rows["serde"]["status"], rows["serde"]["kind"], rows["serde"]["lift"]), ("admitted", "attempt-only", "failure"))

    def test_run_identity_and_carried_attempts(self):
        """With the run's identity in the environment every job must be of
        this run and head; a job whose latest execution is an earlier
        attempt is carried forward and marked so; a later one is refused."""
        self.shard("serde", "1.0.0")
        self.shard("rand", "0.9.1")
        env = {"GITHUB_RUN_ID": "77", "GITHUB_SHA": "a" * 40, "GITHUB_RUN_ATTEMPT": "2"}
        old = {k: os.environ.get(k) for k in env}
        os.environ.update(env)
        try:
            self.conclusions["rand"] = ("completed", "success", "success", 1)
            self.conclusions["serde"] = ("completed", "success", "success", 2)
            rows, _ = self.run_admit()
            self.assertEqual((rows["rand"]["carried"], rows["serde"]["carried"]), (True, False))
            self.assertEqual({r["status"] for r in rows.values()}, {"admitted"})
            for label, change in (("other run", {"run_id": 78}), ("other head", {"head_sha": "b" * 40}), ("later attempt", {"run_attempt": 3})):
                with self.subTest(label):
                    shutil.rmtree(self.out)
                    jobs = self.job_list(self.crates)
                    jobs[1].update(change)
                    rows, _ = self.run_admit(jobs=self.write_jobs(self.crates, jobs=jobs))
                    self.assertEqual({r["status"] for r in rows.values()}, {"refused"}, rows)
        finally:
            for k, v in old.items():
                if v is None:
                    os.environ.pop(k, None)
                else:
                    os.environ[k] = v

    def test_paginated_inventory(self):
        """Three pages of 100, 100 and 58, as run 46117428696 listed."""
        crates = [{"name": f"c{i:03}", "version": "1.0.0"} for i in range(257)]
        for c in crates:
            self.shard(c["name"], c["version"])
        rows, _ = self.run_admit(crates, jobs=self.write_jobs(crates, per_page=100))
        self.assertEqual(json.loads((self.tmp / "jobs.json").read_text())[2]["total_count"], 258)
        self.assertEqual(sum(r["status"] == "admitted" for r in rows.values()), 257)

    def test_sentinel_must_be_this_plan(self):
        self.shard("serde", "1.0.0")
        (self.tmp / "plan.json").write_text(json.dumps(self.crates[:1]))
        jobs = self.write_jobs(self.crates[:1])
        (self.artifacts / admit_crates.SENTINEL / admit_crates.SENTINEL_FILE).write_text(json.dumps(self.crates))
        with redirect_stdout(io.StringIO()):
            admit_crates.admit(str(self.tmp / "plan.json"), str(self.artifacts), str(self.out), str(self.receipt), str(jobs))
        [row] = [r for r in json.loads(self.receipt.read_text())["crates"]]
        self.assertEqual((row["status"], row["reason"]), ("refused", "the sentinel is not this plan"))

    def test_largest_plan(self):
        """256 crates, the run's job cap, in bounded time."""
        import time
        crates = [{"name": f"c{i:03}", "version": "1.0.0"} for i in range(256)]
        for c in crates:
            self.shard(c["name"], c["version"])
        started = time.monotonic()
        rows, _ = self.run_admit(crates)
        self.assertLess(time.monotonic() - started, 30)
        self.assertEqual(sum(r["status"] == "admitted" for r in rows.values()), 256)

    def assert_refused(self, rows, name, reason):
        self.assertEqual(rows[name]["status"], "refused", rows[name])
        self.assertIn(reason, rows[name]["reason"])
        self.assertFalse(any(p.startswith(f"{name}/") or p.startswith(f"{name}@") for p in self.landed()))
        status, out = self.verdict()
        self.assertEqual(status, 1)
        diagnostic = json.loads(out)
        model = tomllib.loads((ROOT / "model/ci-artifact-diagnostics.toml").read_text())
        self.assertEqual(model["schema"], "uor/ci-artifact-diagnostics/1")
        row = next(r for r in model["refusal"] if r["code"] == "CI_ARTIFACT_REFUSED")
        self.assertEqual({k: diagnostic[k] for k in ("code", "kind", "message")}, {k: row[k] for k in ("code", "kind", "message")})

    def test_one_shard_cannot_write_another_crates_register(self):
        root = self.shard("serde", "1.0.0")
        (root / "rand").mkdir()
        (root / "rand" / "frontier.toml").write_text(frontier("rand", "0.9.1") + "forged = true\n")
        self.shard("rand", "0.9.1")
        rows, _ = self.run_admit()
        self.assert_refused(rows, "serde", "rand: not serde@1.0.0's register or attempt")
        self.assertEqual(rows["rand"]["status"], "admitted")
        self.assertNotIn("forged", (self.out / "rand/frontier.toml").read_text())

    def test_one_shard_cannot_write_another_crates_attempt(self):
        root = self.shard("serde", "1.0.0")
        (root / "rand@0.9.1").write_bytes(b"999999")
        rows, _ = self.run_admit(self.crates[:1])
        self.assert_refused(rows, "serde", "rand@0.9.1: not serde@1.0.0's register or attempt")

    def test_unplanned_artifact(self):
        self.shard("serde", "1.0.0")
        self.shard("evil", "6.6.6")
        rows, _ = self.run_admit(self.crates[:1])
        self.assertEqual(rows["serde"]["status"], "admitted")
        self.assert_refused(rows, "crate-register-evil", "an artifact for no planned crate")

    def test_links_nested_and_nonregular(self):
        cases = {
            "link file": lambda r: os.symlink("/etc/passwd", r / "serde" / "x.toml"),
            "link dir": lambda r: (os.rename(r / "serde", r / "real"), os.symlink("real", r / "serde")),
            "link attempt": lambda r: (os.remove(r / "serde@1.0.0"), os.symlink("/dev/zero", r / "serde@1.0.0")),
            "nested": lambda r: ((r / "serde" / "sub").mkdir(), (r / "serde" / "sub" / "a.toml").write_text("")),
            "fifo": lambda r: os.mkfifo(r / "serde" / "p.toml"),
            "not toml": lambda r: (r / "serde" / "run.sh").write_text("echo"),
            "dot name": lambda r: (r / "serde" / ".hidden.toml").write_text(""),
        }
        for label, plant in cases.items():
            with self.subTest(label):
                self.setUp()
                plant(self.shard("serde", "1.0.0"))
                rows, _ = self.run_admit(self.crates[:1])
                self.assertEqual(rows["serde"]["status"], "refused", (label, rows["serde"]))
                self.assertEqual(self.landed(), [])

    def test_mislabeled_and_malformed(self):
        cases = {
            "other version": ({"frontier.toml": frontier("serde", "2.0.0")}, b"1", "not written by `uorust crate serde@1.0.0`"),
            "no frontier": ({"lib.toml": "a = 1\n"}, b"1", "a register without frontier.toml"),
            "not toml": ({"frontier.toml": frontier("serde", "1.0.0"), "lib.toml": "a = = 1"}, b"1", "serde/lib.toml: not TOML"),
            "seconds": (None, b"1e9", "does not hold whole seconds"),
            "negative": (None, b"-5", "does not hold whole seconds"),
        }
        for label, (register, seconds, reason) in cases.items():
            with self.subTest(label):
                self.setUp()
                self.shard("serde", "1.0.0", seconds=seconds, register=register)
                rows, _ = self.run_admit(self.crates[:1])
                self.assert_refused(rows, "serde", reason)

    def test_missing_attempt(self):
        root = self.shard("serde", "1.0.0")
        os.remove(root / "serde@1.0.0")
        rows, _ = self.run_admit(self.crates[:1])
        self.assert_refused(rows, "serde", "serde@1.0.0: no attempt")

    def test_oversize(self):
        root = self.shard("serde", "1.0.0")
        (root / "serde" / "big.toml").write_bytes(b"#" * 4096)
        limit = admit_crates.MAX_FILE
        admit_crates.MAX_FILE = 1024
        try:
            rows, _ = self.run_admit(self.crates[:1])
        finally:
            admit_crates.MAX_FILE = limit
        self.assert_refused(rows, "serde", "over 1024")

    def test_read_refuses_at_open(self):
        """The open itself refuses, whatever the listing saw: a link swapped
        in after it, a FIFO (without blocking), or more than the limit."""
        real = self.tmp / "real.toml"
        real.write_bytes(b"a = 1\n")
        link = self.tmp / "link.toml"
        os.symlink(real, link)
        fifo = self.tmp / "pipe.toml"
        os.mkfifo(fifo)
        self.assertEqual(admit_crates.read(str(real), 6), b"a = 1\n")
        def blocked(signum, frame):
            raise AssertionError("read blocked on a FIFO")

        previous = signal.signal(signal.SIGALRM, blocked)
        try:
            for path, limit, reason in ((link, 64, "cannot be opened as a file"), (fifo, 64, "not a regular file"), (real, 5, "over 5 bytes")):
                with self.subTest(path.name):
                    signal.alarm(5)
                    try:
                        with self.assertRaises(admit_crates.Refused) as caught:
                            admit_crates.read(str(path), limit)
                    finally:
                        signal.alarm(0)
                    self.assertIn(reason, str(caught.exception))
        finally:
            signal.signal(signal.SIGALRM, previous)

    def test_real_module_file_names(self):
        """`uorust crate` numbers a repeated module path with `#` (sha2's
        `core#1.toml`, js-sys's `_#1.toml`)."""
        self.shard("serde", "1.0.0", register={"frontier.toml": frontier("serde", "1.0.0"), "core#1.toml": "a = 1\n", "_#1.toml": "b = 2\n"})
        rows, _ = self.run_admit(self.crates[:1])
        self.assertEqual(rows["serde"]["status"], "admitted", rows["serde"])
        self.assertIn("serde/core#1.toml", self.landed())

    def test_file_names_follow_the_producer(self):
        """A module file is a module's name as `dump_module` takes it: a
        lowercase or `_` start, then identifier characters or `#`."""
        for name in ("crate.toml", "frontier.toml", "core#1.toml", "_#1.toml", "fooBar.toml", "m\u00e9tier.toml"):
            self.assertTrue(admit_crates.FILE.fullmatch(name), name)
        for name in ("Foo.toml", "1x.toml", "#1.toml", "{impl#3}.toml", "a.b.toml", "a-b.toml", "a b.toml", "x.txt", ".toml"):
            self.assertFalse(admit_crates.FILE.fullmatch(name), name)

    def test_one_crates_failure_is_its_own(self):
        """Data that makes the parser raise more than a TOML error (here a
        recursion) refuses that artifact alone; the next crate still lands."""
        self.shard("serde", "1.0.0", register={"frontier.toml": frontier("serde", "1.0.0"), "deep.toml": "a = " + "[" * 200000})
        self.shard("rand", "0.9.1")
        rows, _ = self.run_admit()
        self.assert_refused(rows, "serde", "deep.toml")
        self.assertEqual(rows["rand"]["status"], "admitted")
        self.assertIn("rand/frontier.toml", self.landed())

    def test_attempt_seconds_are_bounded_by_the_shard_timeout(self):
        text = (ROOT / ".github/workflows/crates.yml").read_text()
        shard = text[text.index("\n  shard:\n"):text.index("\n  merge:\n")]
        self.assertEqual(admit_crates.MAX_SECONDS, int(re.search(r"timeout-minutes: (\d+)", shard).group(1)) * 60)
        for seconds, admitted in ((b"0", False), (b"1", True), (str(admit_crates.MAX_SECONDS).encode(), True),
                                  (str(admit_crates.MAX_SECONDS + 1).encode(), False), (b"9999999", False)):
            with self.subTest(seconds):
                self.setUp()
                self.shard("serde", "1.0.0", seconds=seconds)
                rows, _ = self.run_admit(self.crates[:1])
                self.assertEqual(rows["serde"]["status"] == "admitted", admitted, rows["serde"])

    def test_file_count_is_bounded_while_reading(self):
        self.shard("serde", "1.0.0", register={"frontier.toml": frontier("serde", "1.0.0"), **{f"m{i}.toml": "" for i in range(5)}})
        limit = admit_crates.MAX_FILES
        admit_crates.MAX_FILES = 3
        try:
            rows, _ = self.run_admit(self.crates[:1])
        finally:
            admit_crates.MAX_FILES = limit
        self.assert_refused(rows, "serde", "over 3 files")

    def test_output_is_never_overwritten(self):
        self.shard("serde", "1.0.0")
        self.run_admit(self.crates[:1])
        rows, _ = self.run_admit(self.crates[:1])
        self.assertEqual(rows["serde"]["status"], "refused")
        self.assertIn("FileExistsError", rows["serde"]["reason"])

    def test_artifact_that_is_not_a_directory(self):
        (self.artifacts / "crate-register-serde").write_text("x")
        rows, _ = self.run_admit(self.crates[:1])
        self.assert_refused(rows, "serde", "the artifact is not a directory")

    def test_no_receipt_is_a_refusal(self):
        (self.tmp / "plan.json").write_text(json.dumps(self.crates))
        with redirect_stdout(io.StringIO()) as printed:
            status = admit_crates.verdict(str(self.tmp / "missing.json"), str(self.tmp / "plan.json"))
        self.assertEqual(status, 1)
        self.assertEqual(json.loads(printed.getvalue())["code"], "CI_ARTIFACT_REFUSED")

    def test_printed_reasons_cannot_start_a_workflow_command(self):
        root = self.shard("serde", "1.0.0")
        (root / "serde" / "x\n::error::forged.toml").write_text("")
        rows, out = self.run_admit(self.crates[:1])
        self.assertEqual(rows["serde"]["status"], "refused")
        self.assertFalse([line for line in out.splitlines() if not line.startswith("admit: ")], out)
        self.assertNotIn("::error::", out)

    def test_sentinel_cannot_name_a_crate(self):
        self.assertFalse(admit_crates.NAME.fullmatch(admit_crates.SENTINEL[len("crate-register-"):]))
        for name in ("serde", "aho-corasick", "tokio_util"):
            self.assertTrue(admit_crates.NAME.fullmatch(name), name)

    def test_partial_output_is_removed(self):
        self.shard("serde", "1.0.0")
        (self.out / "serde").mkdir(parents=True)
        (self.out / "serde" / "lib.toml").write_text("stale = 1\n")
        rows, _ = self.run_admit(self.crates[:1])
        self.assertEqual(rows["serde"]["status"], "refused")
        self.assertEqual(self.landed(), [], "a refused crate's partial output stayed")

    def test_total_bytes_are_bounded(self):
        self.shard("serde", "1.0.0", register={"frontier.toml": frontier("serde", "1.0.0"), "a.toml": "#" * 600, "b.toml": "#" * 600})
        limit = admit_crates.MAX_ARTIFACT
        admit_crates.MAX_ARTIFACT = 1000
        try:
            rows, _ = self.run_admit(self.crates[:1])
        finally:
            admit_crates.MAX_ARTIFACT = limit
        self.assert_refused(rows, "serde", "bytes")

    def test_invalid_receipts_are_refusals(self):
        for text in ("{not json", json.dumps({"schema": "other/1", "crates": []})):
            with self.subTest(text):
                self.receipt.write_text(text)
                status, out = self.verdict()
                self.assertEqual(status, 1)
                self.assertEqual(json.loads(out)["code"], "CI_ARTIFACT_REFUSED")

    def test_malformed_plan(self):
        for crates in ([{"name": "../x", "version": "1"}], [{"name": "a", "version": "1"}, {"name": "a", "version": "2"}], {"name": "a"}):
            with self.subTest(crates):
                with self.assertRaises(SystemExit):
                    self.run_admit(crates)

    def test_cli(self):
        self.shard("serde", "1.0.0")
        plan = self.tmp / "plan.json"
        plan.write_text(json.dumps(self.crates[:1]))
        run = lambda *a: subprocess.run([sys.executable, "-I", str(SOURCE), *a], capture_output=True, text=True)
        (self.artifacts / admit_crates.SENTINEL / admit_crates.SENTINEL_FILE).write_text(json.dumps(self.crates[:1]))
        self.assertEqual(run("admit", str(plan), str(self.artifacts), str(self.out), str(self.receipt), str(self.write_jobs(self.crates[:1]))).returncode, 0)
        self.assertEqual(run("verdict", str(self.receipt), str(plan)).returncode, 0)
        self.assertNotEqual(run("verdict").returncode, 0)


class Workflow(unittest.TestCase):
    """The rendered crates workflow: the list job uploads the sentinel, the
    merge downloads every artifact once, reads the attempt's jobs once, and
    admits against both."""

    def test_list_job_uploads_the_sentinel(self):
        text = (ROOT / ".github/workflows/crates.yml").read_text()
        plan = text[text.index("\n  list:\n"):text.index("\n  shard:\n")]
        self.assertIn('printf \'%s\' "$CRATES" >target/sentinel/plan-sentinel.json', plan)
        self.assertIn("name: crate-register--plan\n          path: target/sentinel", plan)

    def test_merge_job(self):
        text = (ROOT / ".github/workflows/crates.yml").read_text()
        merge = text[text.index("\n  merge:\n"):text.index("\n  attest_proposal:\n")]
        attest = text[text.index("\n  attest_proposal:\n"):text.index("\n  admission_verdict:\n")]
        verdict = text[text.index("\n  admission_verdict:\n"):]
        for job in (merge, attest, verdict):
            self.assertNotIn("contents: write", job)
            self.assertNotIn("actions: write", job)
            self.assertNotIn("scripts/ci/push.sh", job)
            self.assertNotIn("git push", job)
        self.assertNotIn("merge-multiple", merge)
        self.assertNotIn("gh run download", merge)
        fetch = merge.index("- name: Fetch every crate's artifact beside the plan's sentinel\n        uses: actions/download-artifact@")
        self.assertIn("          pattern: crate-register-*\n          path: target/artifacts", merge)
        jobs = merge.index('jobs="repos/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID/jobs?filter=latest&per_page=100"\n          gh api --paginate --slurp "$jobs" >"$RUNNER_TEMP/jobs.json"')
        # Every page whole: a projection would drop the totals, IDs, run, head and attempts.
        self.assertNotIn("--jq", merge)
        admit = merge.index('scripts/ci/admit_crates.py admit "$RUNNER_TEMP/plan.json" target/artifacts target/registers target/admission.json "$RUNNER_TEMP/jobs.json"')
        replace = merge.index("- name: Replace each lifted crate's register")
        classify = merge.index('scripts/ci/admit_crates.py classify target/admission.json "$RUNNER_TEMP/plan.json"')
        keep = merge.index("- name: Keep the admission receipt")
        package = merge.index('python3 -I scripts/ci/proposal_producer.py . "$GITHUB_SHA" "$GITHUB_SHA" "$RUNNER_TEMP/register-proposal" --worktree --writer crates')
        upload = merge.index("- name: Keep the exact attempt's crates proposal")
        order = [fetch, jobs, admit, replace, classify, keep, package, upload]
        self.assertEqual(sorted(order), order)
        self.assertIn('test "$(git rev-parse HEAD)" = "$GITHUB_SHA"', merge)
        self.assertIn("admission: ${{ steps.admission.outputs.verdict }}", merge)
        self.assertIn("if-no-files-found: error", merge)
        name = "name: crates-proposal-${{ github.run_id }}-${{ github.run_attempt }}"
        self.assertIn(name, merge)
        self.assertIn(name, attest)
        self.assertNotIn("id-token: write", merge)
        self.assertNotIn("attestations: write", merge)
        for item in ("needs: merge", "needs.merge.result == 'success'", "id-token: write",
                     "attestations: write", "actions/attest@", "subject-path: ${{ runner.temp }}/register-proposal/manifest.json"):
            self.assertIn(item, attest)
        for item in ("needs: merge", "needs.merge.result == 'success'",
                     "VERDICT: ${{ needs.merge.outputs.admission }}", "CLEAR) exit 0",
                     'REFUSED) echo "::error::CI_ARTIFACT_REFUSED:', "exit 1",
                     '*) echo "::error::unknown admission verdict"; exit 2'):
            self.assertIn(item, verdict)
        self.assertNotIn("continue-on-error: true", verdict)

    def test_shard_job_name_is_what_admission_reconciles(self):
        text = (ROOT / ".github/workflows/crates.yml").read_text()
        self.assertIn("    name: lift ${{ matrix.crate.name }}@${{ matrix.crate.version }}\n", text)
        self.assertIn('jobs.get(f"lift {name}@{version}")', SOURCE.read_text())
        shard = text[text.index("\n  shard:\n"):text.index("\n  merge:\n")]
        for step in (admit_crates.LIFT_STEP, admit_crates.UPLOAD_STEP):
            self.assertIn(f"      - name: {step}\n", shard)
        self.assertIn(f"      - name: {admit_crates.UPLOAD_STEP}\n        if: always()\n", shard)


# CI-03's controls, by name. A control renamed out of discovery, filtered or
# conditionally omitted is a refusal, never a smaller passing suite (AGENTS.md,
# gate quality).
REQUIRED_NAMES = (
    "Admission.test_a_failed_build_is_an_attempt",
    "Admission.test_a_failed_shard_whose_upload_succeeded_must_have_its_artifact",
    "Admission.test_a_successful_shard_without_its_artifact_is_refused",
    "Admission.test_absent_only_when_its_shard_did_not_succeed",
    "Admission.test_admits_exact_inventory_with_digests",
    "Admission.test_artifact_that_is_not_a_directory",
    "Admission.test_attempt_seconds_are_bounded_by_the_shard_timeout",
    "Admission.test_cli",
    "Admission.test_contradictory_job_and_artifact_evidence",
    "Admission.test_file_count_is_bounded_while_reading",
    "Admission.test_file_names_follow_the_producer",
    "Admission.test_invalid_receipts_are_refusals",
    "Admission.test_inventory_gaps_and_failures_refuse",
    "Admission.test_largest_plan",
    "Admission.test_links_nested_and_nonregular",
    "Admission.test_malformed_plan",
    "Admission.test_mislabeled_and_malformed",
    "Admission.test_missing_attempt",
    "Admission.test_no_receipt_is_a_refusal",
    "Admission.test_one_crates_failure_is_its_own",
    "Admission.test_one_shard_cannot_write_another_crates_attempt",
    "Admission.test_one_shard_cannot_write_another_crates_register",
    "Admission.test_output_is_never_overwritten",
    "Admission.test_oversize",
    "Admission.test_paginated_inventory",
    "Admission.test_partial_output_is_removed",
    "Admission.test_printed_reasons_cannot_start_a_workflow_command",
    "Admission.test_read_refuses_at_open",
    "Admission.test_real_module_file_names",
    "Admission.test_register_digest_is_the_parity_oracle",
    "Admission.test_run_identity_and_carried_attempts",
    "Admission.test_sentinel_cannot_name_a_crate",
    "Admission.test_sentinel_layouts",
    "Admission.test_sentinel_must_be_this_plan",
    "Admission.test_total_bytes_are_bounded",
    "Admission.test_unplanned_artifact",
    "Admission.test_verdict_rederives_the_receipt",
    "Inventory.test_incomplete_results_are_refused",
    "Workflow.test_list_job_uploads_the_sentinel",
    "Workflow.test_merge_job",
    "Workflow.test_shard_job_name_is_what_admission_reconciles",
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
                getattr(clean, field).append(("CI-03 planted control", "refused"))
                self.assertFalse(complete_result(clean, REQUIRED_NAMES))
                getattr(clean, field).clear()


def main():
    suite, names = discovered()
    result = unittest.TextTestRunner(verbosity=1).run(suite)
    if complete_result(result, names):
        return 0
    missing, unexpected = sorted(set(REQUIRED_NAMES) - set(names)), sorted(set(names) - set(REQUIRED_NAMES))
    print(f"CI-03: controls incomplete: missing {missing}, unexpected {unexpected}, ran {result.testsRun} of "
          f"{len(REQUIRED_NAMES)}, skipped {len(result.skipped)}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
