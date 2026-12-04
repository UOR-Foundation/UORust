"""Offline provider-shaped metadata and actual ZIP bytes; no live authentication."""
import copy
import importlib.util
import io
from pathlib import Path
import unittest
import zipfile

spec = importlib.util.spec_from_file_location('custody', Path(__file__).with_name('proposal_custody.py'))
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)


class Custody(unittest.TestCase):
    def setUp(self):
        self.base = 'a' * 40
        self.policy = dict(repository_id=3, repository='UOR-Foundation/UORust', workflow_id=4,
                           path='.github/workflows/generate.yml')
        identity = dict(id=3, full_name=self.policy['repository'])
        self.run = dict(id=10, run_attempt=2, workflow_id=4, path=self.policy['path'],
                        head_branch='main', head_sha=self.base, event='push', status='completed',
                        conclusion='success', repository=identity, head_repository=identity)
        self.attempt = copy.deepcopy(self.run)
        self.archive = self.zip([('manifest.json', b'{}'), ('payload.zip', b'zip fixture')])
        self.artifact = dict(id=11, expired=False, name='ordinary-proposal-10-2',
                             workflow_run=dict(id=10, repository_id=3, head_repository_id=3,
                                               head_branch='main', head_sha=self.base))
        self.bind_bytes(self.archive)

    def zip(self, entries, mode=0o100644):
        buf = io.BytesIO()
        with zipfile.ZipFile(buf, 'w') as z:
            for name, data in entries:
                info = zipfile.ZipInfo(name)
                info.create_system = 3
                info.external_attr = mode << 16
                z.writestr(info, data, compress_type=zipfile.ZIP_DEFLATED)
        return buf.getvalue()

    def bind_bytes(self, archive):
        self.artifact.update(size_in_bytes=len(archive), digest='sha256:' + c.sha(archive))
        self.archive = archive

    def check(self):
        return c.bind(self.policy, self.run, self.attempt, self.artifact, self.archive, self.base)

    def test_valid_not_acceptance(self):
        identity, data = self.check()
        self.assertFalse(identity['acceptance'])
        self.assertEqual(identity['manifest_digest'], c.sha(b'{}'))
        self.assertEqual(data['payload.zip'], b'zip fixture')

    def test_wrong_attempt(self):
        self.attempt['run_attempt'] = 1
        with self.assertRaisesRegex(ValueError, 'attempt'):
            self.check()

    def test_wrong_workflow(self):
        self.run['workflow_id'] = 5
        with self.assertRaisesRegex(ValueError, 'run or attempt'):
            self.check()

    def test_fork(self):
        self.attempt['head_repository'] = dict(id=8, full_name='fork/UORust')
        with self.assertRaisesRegex(ValueError, 'repository'):
            self.check()

    def test_stale_base(self):
        self.base = 'b' * 40
        with self.assertRaisesRegex(ValueError, 'run or attempt'):
            self.check()

    def test_failed_run(self):
        self.run['conclusion'] = 'failure'
        with self.assertRaisesRegex(ValueError, 'run or attempt'):
            self.check()

    def test_artifact_other_run(self):
        self.artifact['workflow_run']['id'] = 12
        with self.assertRaisesRegex(ValueError, 'artifact run'):
            self.check()

    def test_artifact_other_attempt_name(self):
        self.artifact['name'] = 'ordinary-proposal-10-1'
        with self.assertRaisesRegex(ValueError, 'artifact identity'):
            self.check()

    def test_library_artifact_identity_cannot_cross_scope(self):
        path = '.github/workflows/core.yml'
        self.policy.update(path=path)
        for run in (self.run, self.attempt):
            run['path'] = path
        self.artifact['name'] = 'core-proposal-10-2'
        identity, _ = self.check()
        self.assertEqual(identity['writer'], 'core')
        self.artifact['name'] = 'std-proposal-10-2'
        with self.assertRaisesRegex(ValueError, 'artifact identity'):
            self.check()

    def test_partial_crates_attempt_requires_successful_preparation_and_signing(self):
        jobs = []
        for i, (name, conclusion) in enumerate((
                ('Prepare crates proposal', 'success'),
                ('Sign crates proposal', 'success'),
                ('Report crates admission verdict', 'failure'),
                ('lift example@1.0.0', 'failure'))):
            jobs.append(dict(id=i+1, name=name, conclusion=conclusion, run_id=10,
                             run_attempt=2, head_sha=self.base, status='completed'))
        path = '.github/workflows/crates.yml'
        self.policy.update(path=path)
        self.run.update(path=path, conclusion='failure')
        self.attempt.update(path=path, conclusion='failure')
        self.artifact['name'] = 'crates-proposal-10-2'
        identity, _ = c.bind(self.policy, self.run, self.attempt, self.artifact,
                             self.archive, self.base, jobs=jobs)
        self.assertEqual(identity['producer_conclusion'], 'failure')
        self.assertFalse(identity['acceptance'])
        for mutation in ({'conclusion': 'failure'}, {'run_attempt': 1},
                         {'head_sha': 'b'*40}, {'name': 'unrelated job'}):
            wrong = [dict(j) for j in jobs]
            wrong[1].update(mutation)
            with self.subTest(mutation=mutation), self.assertRaises(ValueError):
                c.bind(self.policy, self.run, self.attempt, self.artifact,
                       self.archive, self.base, jobs=wrong)
        with self.assertRaises(ValueError):
            c.bind(self.policy, self.run, self.attempt, self.artifact, self.archive, self.base)

    def test_digest(self):
        self.artifact['digest'] = 'sha256:' + '0' * 64
        with self.assertRaisesRegex(ValueError, 'bytes'):
            self.check()

    def test_extra_archive_entry(self):
        self.bind_bytes(self.zip([('manifest.json', b'{}'), ('payload.zip', b'x'), ('../evil', b'x')]))
        with self.assertRaisesRegex(ValueError, 'inventory'):
            self.check()

    def test_symlink(self):
        self.bind_bytes(self.zip([('manifest.json', b'{}'), ('payload.zip', b'x')], 0o120777))
        with self.assertRaisesRegex(ValueError, 'entry'):
            self.check()

    def test_oversize_manifest(self):
        self.bind_bytes(self.zip([('manifest.json', b'x' * (c.MANIFEST_LIMIT + 1)), ('payload.zip', b'x')]))
        with self.assertRaisesRegex(ValueError, 'entry'):
            self.check()


if __name__ == '__main__':
    unittest.main()
