"""Negative exact-tag acceptance receipt fixtures; no network, no publishing."""
import importlib.util
import unittest
from copy import deepcopy
from pathlib import Path
from unittest import mock

spec = importlib.util.spec_from_file_location("qualify_tag", Path(__file__).with_name("qualify_tag.py"))
q = importlib.util.module_from_spec(spec)
spec.loader.exec_module(q)
REPO, TAG, SHA = "afflom/UORust", "v0.4.0", "a" * 40

def evidence():
    run = {"id": 123, "head_sha": SHA, "path": ".github/workflows/bootstrap.yml",
           "event": "push", "head_branch": "main", "status": "completed",
           "conclusion": "success", "run_attempt": 1, "repository": {"full_name": REPO}}
    jobs = {"total_count": 2, "jobs": [{"name": name, "status": "completed",
              "conclusion": "success", "run_id": 123, "head_sha": SHA} for name in sorted(q.NATIVE)]}
    return {"total_count": 1, "workflow_runs": [run]}, jobs

def select(data, jobs):
    return q.select_receipt(data, lambda _run, _attempt: jobs, REPO, TAG, SHA)

class QualificationTest(unittest.TestCase):
    def test_exact_tag_and_main_receipts_pass(self):
        data, jobs = evidence()
        self.assertEqual(select(data, jobs), 123)
        data["workflow_runs"][0]["head_branch"] = TAG
        self.assertEqual(select(data, jobs), 123)

    def test_wrong_sha_event_ref_path_repo_and_run_status_refuse(self):
        for attr, bad in [("head_sha", "b" * 40), ("event", "pull_request"),
                ("head_branch", "feature"), ("status", "in_progress"),
                ("conclusion", "failure"), ("conclusion", "cancelled"),
                ("path", ".github/workflows/other.yml"), ("id", None)]:
            data, jobs = evidence()
            data["workflow_runs"][0][attr] = bad
            with self.subTest(attr=attr), self.assertRaises(q.Refused):
                select(data, jobs)
        data, jobs = evidence()
        data["workflow_runs"][0]["repository"]["full_name"] = "another/repo"
        with self.assertRaises(q.Refused): select(data, jobs)

    def test_missing_failed_duplicate_and_partial_native_jobs_refuse(self):
        changes = [
            lambda j: j["jobs"].pop(),
            lambda j: j["jobs"][0].update(conclusion="failure"),
            lambda j: j["jobs"][1].update(status="in_progress"),
            lambda j: j["jobs"][1].update(name=j["jobs"][0]["name"]),
            lambda j: j.update(total_count=3)]
        for modify in changes:
            data, jobs = evidence()
            modify(jobs)
            with self.assertRaises(q.Refused): select(data, jobs)

    def test_missing_and_paginated_run_evidence_refuses(self):
        data, jobs = evidence()
        data["total_count"] = 2
        with self.assertRaises(q.Refused): select(data, jobs)
        with self.assertRaises(q.Refused): select({"total_count": 0, "workflow_runs": []}, jobs)

    def test_one_failed_run_does_not_hide_another_completed_run(self):
        data, jobs = evidence()
        bad = deepcopy(data["workflow_runs"][0])
        bad["id"] = 122
        bad["conclusion"] = "failure"
        data["workflow_runs"].insert(0, bad)
        data["total_count"] = 2
        self.assertEqual(select(data, jobs), 123)

class MainAncestryTest(unittest.TestCase):
    MAIN = "b" * 40

    def ref(self, sha=None):
        return {"ref": "refs/heads/main", "object": {"type": "commit", "sha": sha or self.MAIN}}

    def comparison(self):
        return {"status": "ahead", "behind_by": 0, "base_commit": {"sha": SHA},
                "merge_base_commit": {"sha": SHA}}

    def check(self, ref, compare=None):
        with mock.patch.object(q, "get_api", side_effect=[ref, compare]) as api:
            q.require_main_ancestry(REPO, SHA, "test-token")
        return api.call_args_list

    def test_main_tip_passes_without_comparison(self):
        calls = self.check(self.ref(SHA))
        self.assertEqual(calls, [mock.call(f"repos/{REPO}/git/ref/heads/main", "test-token")])

    def test_ancestor_passes_against_exact_main_sha(self):
        calls = self.check(self.ref(), self.comparison())
        self.assertEqual(calls[-1], mock.call(f"repos/{REPO}/compare/{SHA}...{self.MAIN}?per_page=1", "test-token"))

    def test_unmerged_or_diverged_commit_refused(self):
        for status in ("behind", "diverged"):
            comparison = self.comparison()
            comparison.update(status=status, behind_by=1, merge_base_commit={"sha": "c" * 40})
            with self.subTest(status=status), self.assertRaises(q.Refused):
                self.check(self.ref(), comparison)

    def test_malformed_main_reference_refused(self):
        for ref in ({}, {"ref": "refs/tags/main", "object": self.ref()["object"]},
                    {"ref": "refs/heads/main", "object": {"type": "tag", "sha": self.MAIN}},
                    self.ref("bad"), {"ref": "refs/heads/main", "object": None}):
            with self.subTest(ref=ref), self.assertRaises(q.Refused):
                self.check(ref)

    def test_missing_or_inconsistent_ancestry_refused(self):
        for field, bad in (("base_commit", {"sha": self.MAIN}),
                           ("merge_base_commit", {"sha": self.MAIN}),
                           ("behind_by", 1), ("behind_by", False), ("status", "identical"),
                           ("merge_base_commit", None)):
            comparison = self.comparison()
            comparison[field] = bad
            with self.subTest(field=field, bad=bad), self.assertRaises(q.Refused):
                self.check(self.ref(), comparison)
        with self.assertRaises(q.Refused):
            self.check(self.ref(), {})

    def test_main_ref_provider_failure_is_not_acceptance(self):
        with mock.patch.object(q, "get_api", side_effect=OSError("unavailable")):
            with self.assertRaises(OSError):
                q.require_main_ancestry(REPO, SHA, "test-token")

    def test_green_off_main_tag_refused_before_receipt_lookup(self):
        comparison = self.comparison()
        comparison.update(status="diverged", behind_by=1, merge_base_commit={"sha": "c" * 40})
        data, jobs = evidence()
        data["workflow_runs"][0]["head_branch"] = TAG
        def provider(endpoint, token):
            if endpoint.endswith("/git/ref/heads/main"):
                return self.ref()
            if "/compare/" in endpoint:
                return comparison
            if "/workflows/bootstrap.yml/runs?" in endpoint:
                return data
            if "/actions/runs/123/attempts/1/jobs?" in endpoint:
                return jobs
            raise AssertionError(endpoint)
        with mock.patch.object(q.sys, "argv", ["qualify_tag", "--repo", REPO, "--tag", TAG]), \
                mock.patch.object(q.subprocess, "check_output", return_value=SHA + "\n"), \
                mock.patch.object(q.Path, "read_text", return_value='[workspace.package]\nversion = "0.4.0"\n'), \
                mock.patch.dict(q.os.environ, {"GH_TOKEN": "test-token"}), \
                mock.patch.object(q, "get_api", side_effect=provider) as api:
            with self.assertRaises(q.Refused):
                q.main()
            self.assertEqual(api.call_count, 2)

    def test_admitted_ancestor_still_requires_native_receipts(self):
        with mock.patch.object(q.sys, "argv", ["qualify_tag", "--repo", REPO, "--tag", TAG]), \
                mock.patch.object(q.subprocess, "check_output", return_value=SHA + "\n"), \
                mock.patch.object(q.Path, "read_text", return_value='[workspace.package]\nversion = "0.4.0"\n'), \
                mock.patch.dict(q.os.environ, {"GH_TOKEN": "test-token"}), \
                mock.patch.object(q, "get_api", side_effect=[self.ref(), self.comparison(), {"total_count": 0, "workflow_runs": []}]):
            with self.assertRaisesRegex(q.Refused, "no successful complete"):
                q.main()

class AttemptReceiptTest(unittest.TestCase):
    def test_selected_attempt_is_bound(self):
        data, jobs = evidence()
        data["workflow_runs"][0]["run_attempt"] = 2
        provider = mock.Mock(return_value=jobs)
        self.assertEqual(q.select_receipt(data, provider, REPO, TAG, SHA), 123)
        provider.assert_called_once_with(123, 2)

    def test_mismatched_job_identity_refused(self):
        for key, value in (("run_id", 124), ("head_sha", "b" * 40), ("run_id", None), ("head_sha", None)):
            data, jobs = evidence()
            data["workflow_runs"][0]["run_attempt"] = 2
            jobs["jobs"][0][key] = value
            with self.subTest(key=key, value=value), self.assertRaises(q.Refused):
                q.select_receipt(data, mock.Mock(return_value=jobs), REPO, TAG, SHA)

    def test_boolean_run_or_attempt_refused(self):
        for key in ("id", "run_attempt"):
            data, jobs = evidence()
            data["workflow_runs"][0]["run_attempt"] = 2
            data["workflow_runs"][0][key] = True
            provider = mock.Mock(return_value=jobs)
            with self.subTest(key=key), self.assertRaises(q.Refused):
                q.select_receipt(data, provider, REPO, TAG, SHA)
            provider.assert_not_called()

    def test_main_fetches_jobs_for_exact_attempt(self):
        data, jobs = evidence()
        data["workflow_runs"][0]["run_attempt"] = 2
        root = f"repos/{REPO}"
        with mock.patch.object(q.sys, "argv", ["qualify_tag", "--repo", REPO, "--tag", TAG]), \
                mock.patch.object(q.subprocess, "check_output", return_value=SHA + "\n"), \
                mock.patch.object(q.Path, "read_text", return_value='[workspace.package]\nversion = "0.4.0"\n'), \
                mock.patch.dict(q.os.environ, {"GH_TOKEN": "test-token"}), \
                mock.patch.object(q, "get_api", side_effect=[{"ref": "refs/heads/main", "object": {"type": "commit", "sha": SHA}}, data, jobs, {"ref": "refs/tags/" + TAG, "object": {"type": "commit", "sha": SHA}}]) as api:
            q.main()
            self.assertEqual(api.call_args_list[-2], mock.call(root + "/actions/runs/123/attempts/2/jobs?per_page=100", "test-token"))


# Load the tag-object controls through the existing release gate.
def load_tests(loader, tests, pattern):
    tests.addTests(loader.discover(str(Path(__file__).parent), pattern="test_tag_binding.py"))
    return tests


if __name__ == "__main__":
    unittest.main()
