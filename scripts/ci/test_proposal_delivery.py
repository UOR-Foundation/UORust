"""Offline C47 adapter controls; no provider calls or credentials."""
import importlib.util
import io
import json
import os
import sqlite3
import subprocess
import zipfile
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location(
    'proposal_delivery', Path(__file__).with_name('proposal_delivery.py'))
d = importlib.util.module_from_spec(spec)
spec.loader.exec_module(d)


class Delivery(unittest.TestCase):
    def setUp(self):
        self.temp = self.enterContext(tempfile.TemporaryDirectory())
        self.db = Path(self.temp) / 'replay.sqlite'
        self.identity = dict(run_id=7, attempt=2, artifact_id=9, manifest_digest='a' * 64)
        self.proposal = dict(base='b' * 40, candidate='c' * 40)

    def cert(self, uri=None, repo=None):
        return [dict(verificationResult=dict(signature=dict(certificate=dict(
            sourceRepositoryIdentifier=repo or str(d.POLICY['repository_id']),
            runInvocationURI=uri or f'https://github.com/{d.REPO}/actions/runs/7/attempts/2'))))]

    def test_signed_attempt(self):
        d.verify_attempt(self.cert(), 7, 2)

    def test_wrong_attempt_or_repo_refused(self):
        for cert in (self.cert(uri=f'https://github.com/{d.REPO}/actions/runs/7/attempts/1'),
                     self.cert(repo='123'), []):
            with self.assertRaises(ValueError):
                d.verify_attempt(cert, 7, 2)

    def test_unsigned_predicate_cannot_supply_attempt(self):
        cert = self.cert()
        r = cert[0]['verificationResult']
        r['signature']['certificate'].pop('runInvocationURI')
        r['statement'] = dict(predicate=dict(runDetails=dict(metadata=dict(
            invocationId=f'https://github.com/{d.REPO}/actions/runs/7/attempts/2'))))
        with self.assertRaises(ValueError):
            d.verify_attempt(cert, 7, 2)

    def test_reservation_survives_restart_and_unknown_write(self):
        d.Replay(self.db).reserve(self.identity, self.proposal)
        for identity, proposal in (
            (self.identity, self.proposal),
            (dict(self.identity, artifact_id=10), self.proposal),
            (dict(self.identity, run_id=8, artifact_id=10), self.proposal),
            (dict(self.identity, run_id=8), dict(self.proposal, candidate='d' * 40))):
            with self.assertRaisesRegex(ValueError, 'replay'):
                d.Replay(self.db).reserve(identity, proposal)
        d.Replay(self.db).record(self.identity, 12)
        with self.assertRaises(ValueError):
            d.Replay(self.db).record(self.identity, 13)

    def test_separate_credentials_required(self):
        for r, w in (('', 'b'), ('a', ''), ('a', 'a')):
            with self.assertRaises(ValueError):
                d.Provider(r, w)

    def test_validation_environment_isolates_all_writer_credentials(self):
        names = d.CREDENTIALS + ('GIT_DIR', 'GIT_INDEX_FILE')
        sentinel = {key: 'fixture-secret' for key in names}
        with patch.dict(os.environ, sentinel):
            with self.assertRaisesRegex(RuntimeError, 'fixture'):
                with d.isolated_environment():
                    self.assertTrue(all(key not in os.environ for key in names))
                    raise RuntimeError('fixture')
            self.assertTrue(all(os.environ[key] == value for key, value in sentinel.items()))
            self.assertTrue(all(key not in d.clean_env() for key in names))

    def test_writer_authority_refuses_cross_scope_before_network(self):
        for writer, kwargs in (
                ('release-bump', {}), ('translator-pin', {}), ('upstream', {}),
                ('release-formula', {}), ('ordinary', dict(formula_authority=True))):
            provider = d.Provider('read', 'write', **kwargs)
            with self.subTest(writer=writer), self.assertRaisesRegex(ValueError, 'authority'):
                provider.publish('.', 'b'*40, 'c'*40, 'generated/c47-'+'c'*40,
                                 identity=dict(writer=writer, producer_conclusion='success'))
        with self.assertRaisesRegex(ValueError, 'mixed'):
            d.Provider('read', 'write', pin_authority=True, formula_authority=True)

    def test_write_endpoint_refused(self):
        p = d.Provider('read', 'write')
        with self.assertRaises(ValueError):
            p.request('/git/refs', dict(ref='refs/heads/main'))

    def test_branch_escape_refused_without_network(self):
        p = d.Provider('read', 'write')
        for branch in ('main', 'generated/c47-' + 'd' * 40, '../main'):
            with self.assertRaises(ValueError):
                p.publish('.', 'b' * 40, 'c' * 40, branch)


class IntegratedDelivery(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.source = self.root / 'source'
        self.consumer = self.root / 'consumer'
        for path in (self.source, self.consumer):
            subprocess.run(['git', 'init', '-q', '-b', 'main', str(path)], check=True)
        self.git(self.source, 'config', 'user.name', 'fixture')
        self.git(self.source, 'config', 'user.email', 'fixture@example.invalid')
        (self.source / 'frontier.toml').write_bytes(b'old\n')
        self.git(self.source, 'add', '.')
        self.git(self.source, 'commit', '-qm', 'base')
        self.base = self.git(self.source, 'rev-parse', 'HEAD')
        (self.source / 'frontier.toml').write_bytes(b'new\n')
        self.git(self.source, 'commit', '-qam', 'generated')
        self.head = self.git(self.source, 'rev-parse', 'HEAD')
        self.db = self.root / 'replay.sqlite'
        self.replay = d.Replay(self.db)
        self.events = []
        self.configure(self.head)

    def git(self, repo, *args):
        # Like the real provider, fixture Git never inherits credentials or
        # Git overrides from the adapter's own environment.
        return subprocess.check_output(['git', '-C', str(repo), *args],
                                       env=d.clean_env()).decode().strip()

    def configure(self, head):
        from proposal_producer import package_transport
        self.manifest, payload = package_transport(self.source, self.base, head)
        self.candidate = json.loads(self.manifest)['candidate']
        out = io.BytesIO()
        with zipfile.ZipFile(out, 'w') as z:
            z.writestr('manifest.json', self.manifest)
            z.writestr('payload.zip', payload)
        self.archive = out.getvalue()
        from proposal_custody import sha
        identity = dict(id=d.POLICY['repository_id'], full_name=d.REPO)
        self.run = dict(id=7, run_attempt=2, workflow_id=d.POLICY['workflow_id'],
                        path=d.POLICY['path'], head_branch='main', head_sha=self.base,
                        event='push', status='completed', conclusion='success',
                        repository=identity, head_repository=identity)
        self.artifact = dict(id=9, expired=False, name='ordinary-proposal-7-2',
                             size_in_bytes=len(self.archive), digest='sha256:' + sha(self.archive),
                             workflow_run=dict(id=7, repository_id=identity['id'],
                                 head_repository_id=identity['id'], head_branch='main',
                                 head_sha=self.base))

    def main(self):
        return self.base

    def get(self, path):
        return self.artifact if path == '/actions/artifacts/9' else self.run

    def request(self, path, **kwargs):
        self.assertEqual(path, '/actions/artifacts/9/zip')
        return self.archive

    def verify(self, manifest, base, run_id, attempt):
        self.assertEqual((manifest, base, run_id, attempt), (self.manifest, self.base, 7, 2))
        self.events.append('verify')

    def fetch_base(self, repo, base):
        self.assertEqual(self.events[-1], 'verify')
        self.git(repo, 'fetch', '-q', str(self.source), base)

    def publish(self, repo, base, candidate, branch, identity=None):
        self.assertEqual(identity['writer'], 'ordinary')
        self.assertEqual(identity['producer_conclusion'], 'success')
        self.assertEqual((base, candidate, branch),
                         (self.base, self.candidate, 'generated/c47-' + self.candidate))
        self.assertEqual(self.git(repo, 'cat-file', '-t', candidate), 'commit')
        with sqlite3.connect(self.db) as db:
            self.assertEqual(db.execute('SELECT pr FROM proposals').fetchall(), [(None,)])
        self.events.append('publish')
        return 12

    def deliver(self):
        return d.deliver(self, self.replay, self.consumer, 7, 2, 9)

    def test_real_transport_custody_reservation_and_pr(self):
        result = self.deliver()
        self.assertEqual((result['delivery'], result['pr'], result['acceptance']),
                         ('PR_CREATED', 12, False))
        self.assertEqual(self.events, ['verify', 'publish'])
        with self.assertRaisesRegex(ValueError, 'replay'):
            self.deliver()
        self.assertEqual(self.events.count('publish'), 1)

    def test_no_change_never_publishes(self):
        self.configure(self.base)
        self.assertEqual(self.deliver()['delivery'], 'NO_CHANGE')
        self.assertEqual(self.events, ['verify'])

    def test_failed_authentication_never_reserves_or_publishes(self):
        with patch.object(self, 'verify', side_effect=ValueError('signature')):
            with self.assertRaisesRegex(ValueError, 'signature'):
                self.deliver()
        with sqlite3.connect(self.db) as db:
            self.assertEqual(db.execute('SELECT count(*) FROM proposals').fetchone(), (0,))
        self.assertEqual(self.events, [])

    def test_stale_main_never_publishes(self):
        with patch.object(self, 'main', side_effect=[self.base, 'f' * 40]):
            with self.assertRaisesRegex(ValueError, 'main moved'):
                self.deliver()
        self.assertNotIn('publish', self.events)

    def test_validation_subprocesses_inherit_no_credentials_or_git_overrides(self):
        import os
        import proposal_validation
        seen = []
        real = proposal_validation.subprocess.check_output

        def spy(*args, **kwargs):
            env = kwargs.get('env')
            seen.append(dict(os.environ if env is None else env))
            return real(*args, **kwargs)

        planted = dict(C47_READ_TOKEN='read-secret', C47_APP_TOKEN='app-secret',
                       GH_TOKEN='gh-secret', GIT_DIR=str(self.root / 'elsewhere'))
        with patch.dict(os.environ, planted), \
                patch.object(proposal_validation.subprocess, 'check_output', spy):
            self.assertEqual(self.deliver()['delivery'], 'PR_CREATED')
            self.assertEqual(os.environ['C47_APP_TOKEN'], 'app-secret')
        self.assertTrue(seen)
        for env in seen:
            self.assertFalse(set(planted) & set(env), sorted(set(planted) & set(env)))

    def test_ambiguous_write_never_retries(self):
        with patch.object(self, 'publish', side_effect=TimeoutError('unknown outcome')):
            with self.assertRaises(TimeoutError):
                self.deliver()
        with self.assertRaisesRegex(ValueError, 'replay'):
            self.deliver()
        self.assertNotIn('publish', self.events)


if __name__ == '__main__':
    unittest.main()
