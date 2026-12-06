"""Offline exact tag-object binding controls; no network or publishing."""
import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import textwrap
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


class CreateOnlyPublicationTest(unittest.TestCase):
    def execute(self, existing=False, qualify_exit=0, create_exit=0):
        workflow = Path(__file__).resolve().parents[2] / ".github/workflows/release.yml"
        start = "      - name: Create the release with the archives, their sums and SHA256SUMS\n"
        self.assertEqual(workflow.read_text().count(start), 1)
        step = workflow.read_text().split(start, 1)[1].split("\n  # crates.io:", 1)[0]
        command = textwrap.dedent(step.split("        run: |\n", 1)[1])
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "dist").mkdir()
            (root / "dist/archive.tar.gz").write_bytes(b"candidate")
            log = root / "calls.jsonl"
            for name in ("gh", "python3"):
                tool = root / name
                tool.write_text(f"#!{sys.executable}\n" + """import json, os, sys
from pathlib import Path
name = Path(sys.argv[0]).name
args = sys.argv[1:]
with open(os.environ['CALL_LOG'], 'a') as f:
    f.write(json.dumps([name, *args]) + '\\n')
if name == 'python3':
    if 'scripts/release/platforms.py' in args:
        print('fixture windows note')
        sys.exit(0)
    if 'scripts/release/qualify_tag.py' in args:
        sys.exit(int(os.environ['QUALIFY_EXIT']))
if args[:2] == ['release', 'view']:
    sys.exit(0 if os.environ['EXISTING'] == '1' else 1)
if args[:2] == ['release', 'create']:
    sys.exit(1 if os.environ['EXISTING'] == '1' else int(os.environ['CREATE_EXIT']))
if args[:2] == ['release', 'upload']:
    sys.exit(0)
sys.exit(99)
""")
                tool.chmod(0o755)
            env = dict(os.environ, PATH=str(root) + os.pathsep + os.environ["PATH"],
                       CALL_LOG=str(log), EXISTING=str(int(existing)), QUALIFY_EXIT=str(qualify_exit),
                       CREATE_EXIT=str(create_exit), TAG=TAG, REPOSITORY=REPO,
                       EXPECTED_TAG_OBJECT=ANNOTATED, GH_TOKEN="fixture-only")
            result = subprocess.run(["bash", "-c", command], cwd=root, env=env,
                                    capture_output=True, text=True, timeout=10)
            calls = [json.loads(line) for line in log.read_text().splitlines()]
            return result.returncode, calls

    def test_new_release_creates_once_with_verified_tag(self):
        code, calls = self.execute()
        self.assertEqual(code, 0)
        gh = [call for call in calls if call[0] == "gh"]
        self.assertEqual(len(gh), 1)
        self.assertEqual(gh[0][:4], ["gh", "release", "create", TAG])
        self.assertIn("--verify-tag", gh[0])
        self.assertIn("--expected-tag-object", calls[1])
        self.assertIn(ANNOTATED, calls[1])

    def test_existing_release_never_uploads_or_overwrites(self):
        code, calls = self.execute(existing=True)
        self.assertNotEqual(code, 0)
        self.assertEqual([call[:3] for call in calls if call[0] == "gh"],
                         [["gh", "release", "create"]])
        self.assertFalse(any("--clobber" in call for call in calls))

    def test_failed_requalification_cannot_publish(self):
        code, calls = self.execute(qualify_exit=17)
        self.assertEqual(code, 17)
        self.assertFalse(any(call[0] == "gh" for call in calls))

    def test_failed_create_does_not_retry_with_mutation(self):
        code, calls = self.execute(create_exit=42)
        self.assertEqual(code, 42)
        self.assertEqual([call[:3] for call in calls if call[0] == "gh"],
                         [["gh", "release", "create"]])


if __name__ == "__main__":
    unittest.main()
