"""Offline C47 adapter controls; no provider calls or credentials."""
import importlib.util
from pathlib import Path
import tempfile
import unittest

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

    def test_write_endpoint_refused(self):
        p = d.Provider('read', 'write')
        with self.assertRaises(ValueError):
            p.request('/git/refs', dict(ref='refs/heads/main'))

    def test_branch_escape_refused_without_network(self):
        p = d.Provider('read', 'write')
        for branch in ('main', 'generated/c47-' + 'd' * 40, '../main'):
            with self.assertRaises(ValueError):
                p.publish('.', 'b' * 40, 'c' * 40, branch)


if __name__ == '__main__':
    unittest.main()
