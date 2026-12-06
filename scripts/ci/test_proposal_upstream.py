"""Offline frame authority and byte custody; no provider or network."""
import hashlib
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import proposal_upstream as u


class Frame(unittest.TestCase):
    def setUp(self):
        self.base, self.head = 'a'*40, 'b'*40
        self.commit, self.fix, self.tip = 'c'*40, 'd'*40, 'e'*40
        self.old = {path: b'old' for path in u.FRAME_PATHS}
        self.new = dict(self.old, **{'site/app.mjs': b'new'})
        self.old['upstream.toml'] = b'[[patch]]\nid = "frame-fix"\nrepository = "UOR-Foundation/template"\npull = 7\nrepin = "frame"\nrelease = { kind = "branch" }\n\n[[gap]]\nid = "keep"\n'
        self.new['upstream.toml'] = b'[[gap]]\nid = "keep"\n'
        for data, commit in ((self.old, self.base), (self.new, self.commit)):
            lock = dict(spec='prism/frame-lock/1', source=dict(repository=u.TEMPLATE, commit=commit,
                raw=f'https://raw.githubusercontent.com/{u.TEMPLATE}/{commit}/'),
                files=[dict(path=p, sha256=hashlib.sha256(data[p]).hexdigest()) for p in sorted(u.FRAME_PATHS)])
            data['frame.lock'] = json.dumps(lock).encode()

    def verify(self):
        return u.verify_frame(lambda rev,p: (self.old if rev == self.base else self.new)[p],
                              self.base, self.head)

    def test_frame(self):
        self.assertEqual(self.verify()['commit'], self.commit)

    def test_frame_bytes(self):
        self.new['site/app.mjs'] = b'forged'
        with self.assertRaisesRegex(ValueError, 'bytes'):
            self.verify()

    def test_unrelated_patch_removal(self):
        self.new['upstream.toml'] = b''
        with self.assertRaisesRegex(ValueError, 'patch'):
            self.verify()

    def test_lock_origin_and_inventory(self):
        raw = self.new['frame.lock']
        lock = json.loads(raw)
        lock['source']['raw'] = 'https://wrong.invalid/'
        self.new['frame.lock'] = json.dumps(lock).encode()
        with self.assertRaisesRegex(ValueError, 'origin'):
            self.verify()
        lock = json.loads(raw)
        lock['files'].pop()
        self.new['frame.lock'] = json.dumps(lock).encode()
        with self.assertRaisesRegex(ValueError, 'inventory'):
            self.verify()

    def test_provider_custody(self):
        ev = self.verify()
        lock = json.loads(self.new['frame.lock'])
        lock.pop('source')
        replies = {
            '/pulls/7': dict(number=7, merged=True, merge_commit_sha=self.fix,
                            base=dict(repo=dict(full_name=u.TEMPLATE))),
            f'/compare/{self.fix}...{self.commit}': dict(status='ahead'),
            '': dict(full_name=u.TEMPLATE, default_branch='main'),
            '/git/ref/heads/main': dict(ref='refs/heads/main', object=dict(type='commit', sha=self.tip)),
            f'/compare/{self.commit}...{self.tip}': dict(status='ahead'),
        }
        u.verify_upstream(ev, replies.__getitem__, lambda c: json.dumps(lock).encode())
        replies[f'/compare/{self.fix}...{self.commit}']['status'] = 'diverged'
        with self.assertRaisesRegex(ValueError, 'carry fix'):
            u.verify_upstream(ev, replies.__getitem__, lambda c: json.dumps(lock).encode())


if __name__ == '__main__':
    unittest.main()
