"""Offline exact tag-object binding controls; no network or publishing."""
import importlib.util
import unittest
from pathlib import Path
from unittest import mock

spec = importlib.util.spec_from_file_location("qualify_tag", Path(__file__).with_name("qualify_tag.py"))
q = importlib.util.module_from_spec(spec)
spec.loader.exec_module(q)
REPO, TAG, HEAD, ANNOTATED = "UOR-Foundation/UORust", "v0.4.0+build.1", "a" * 40, "b" * 40
ENDPOINT = f"repos/{REPO}/git/ref/tags/v0.4.0%2Bbuild.1"


def remote_ref(raw, kind):
    return {"ref": "refs/tags/" + TAG, "object": {"sha": raw, "type": kind}}


def run_qualification(raw, ref, peeled=HEAD, expected=None):
    run = {"id": 123, "head_sha": HEAD, "path": ".github/workflows/bootstrap.yml",
           "event": "push", "head_branch": "main", "status": "completed",
           "conclusion": "success", "run_attempt": 2, "repository": {"full_name": REPO}}
    jobs = {"total_count": 2, "jobs": [{"name": name, "status": "completed",
             "conclusion": "success", "run_id": 123, "head_sha": HEAD} for name in sorted(q.NATIVE)]}

    def git(args, **kwargs):
        if args[-1] == "HEAD":
            return HEAD + "\n"
        if args[-1] == "refs/tags/" + TAG:
            return raw + "\n"
        if args[-1] in ("refs/tags/" + TAG + "^{commit}", raw + "^{commit}"):
            return peeled + "\n"
        raise AssertionError(args)

    def provider(endpoint, token):
        if endpoint.endswith("/git/ref/heads/main"):
            return {"ref": "refs/heads/main", "object": {"type": "commit", "sha": HEAD}}
        if "/workflows/bootstrap.yml/runs?" in endpoint:
            return {"total_count": 1, "workflow_runs": [run]}
        if "/actions/runs/123/attempts/2/jobs?" in endpoint:
            return jobs
        if endpoint == ENDPOINT:
            if isinstance(ref, Exception):
                raise ref
            return ref
        raise AssertionError(endpoint)

    argv = ["qualify_tag", "--repo", REPO, "--tag", TAG]
    if expected is not None:
        argv += ["--expected-tag-object", expected]
    with mock.patch.object(q.sys, "argv", argv), \
            mock.patch.object(q.subprocess, "check_output", side_effect=git), \
            mock.patch.object(q.Path, "read_text", return_value='[workspace.package]\nversion = "0.4.0+build.1"\n'), \
            mock.patch.dict(q.os.environ, {"GH_TOKEN": "fixture-token"}), \
            mock.patch.object(q, "get_api", side_effect=provider) as api:
        q.main()
        return api.call_args_list


class TagBindingTest(unittest.TestCase):
    def test_lightweight_tag_is_checked_at_end(self):
        calls = run_qualification(HEAD, remote_ref(HEAD, "commit"))
        self.assertEqual(calls[-1], mock.call(ENDPOINT, "fixture-token"))

    def test_annotated_tag_exact_object_is_checked(self):
        calls = run_qualification(ANNOTATED, remote_ref(ANNOTATED, "tag"))
        self.assertEqual(calls[-1], mock.call(ENDPOINT, "fixture-token"))

    def test_moved_lightweight_and_annotated_tags_refused(self):
        for raw, replacement in ((HEAD, remote_ref("c" * 40, "commit")),
                                 (ANNOTATED, remote_ref("c" * 40, "tag")),
                                 (ANNOTATED, remote_ref(HEAD, "commit"))):
            with self.subTest(raw=raw, replacement=replacement), self.assertRaises(q.Refused):
                run_qualification(raw, replacement)

    def test_missing_wrong_type_wrong_ref_malformed_identity_refused(self):
        for ref in ({}, remote_ref(HEAD, "tree"), remote_ref(HEAD, "tag"),
                    remote_ref("bad", "commit"), remote_ref(None, "commit"),
                    {"ref": "refs/heads/" + TAG, "object": remote_ref(HEAD, "commit")["object"]}):
            with self.subTest(ref=ref), self.assertRaises(q.Refused):
                run_qualification(HEAD, ref)

    def test_provider_failure_is_not_acceptance(self):
        with self.assertRaises(OSError):
            run_qualification(HEAD, OSError("provider unavailable"))

    def test_publication_rechecks_original_tag_object(self):
        calls = run_qualification(ANNOTATED, remote_ref(ANNOTATED, "tag"), expected=ANNOTATED)
        self.assertEqual(calls[-1], mock.call(ENDPOINT, "fixture-token"))

    def test_publication_refuses_replaced_annotated_tag_same_commit(self):
        # The new tag can still peel to HEAD and have a valid native receipt.
        replacement = "c" * 40
        with self.assertRaises(q.Refused):
            run_qualification(replacement, remote_ref(replacement, "tag"), expected=ANNOTATED)

    def test_publication_refuses_malformed_expected_object(self):
        for expected in ("", "bad", "A" * 40):
            with self.subTest(expected=expected), self.assertRaises(q.Refused):
                run_qualification(HEAD, remote_ref(HEAD, "commit"), expected=expected)

    def test_publication_refuses_remote_move_after_local_checkout(self):
        with self.assertRaises(q.Refused):
            run_qualification(ANNOTATED, remote_ref("c" * 40, "tag"), expected=ANNOTATED)

    def test_wrong_local_peeled_source_refused(self):
        with self.assertRaises(q.Refused):
            run_qualification(ANNOTATED, remote_ref(ANNOTATED, "tag"), peeled="c" * 40)


if __name__ == "__main__":
    unittest.main()
