"""Offline release semantics and authority controls."""
import copy
import hashlib
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import proposal_release as r
import proposal_policy as policy


class Release(unittest.TestCase):
    def setUp(self):
        self.base, self.head = 'a' * 40, 'b' * 40
        self.obs = dict(run=7, attempt=2, head=self.base)
        self.old = {
            'model/cadence.toml': b'[[release]]\nversion = "0.4.0"\ntranslated = 2\ncertified = 1\n',
            'crates/uorust/core/frontier.toml': b'translated = 3\nbodies = 5\n',
            'frontier.toml': b'[[lifted]]\nfunction = "uorust::mir::a"\n',
            'Cargo.toml': b'[workspace.package]\nversion = "0.4.0"\n' + b'\n'.join(
                ('[dep' + str(i) + ']\nversion = "0.4.0"').encode() for i in range(4)),
            'Cargo.lock': b'version = 4\n' + b''.join(
                ('[[package]]\nname = "' + name + '"\nversion = "0.4.0"\n').encode()
                for name in sorted(r.MEMBERS)),
            'app/lakefile.toml': b'version = "0.4.0"\n',
            'README.md': b'--tag v0.4.0 such as \x600.4.0\x60 download v0.4.0 \n',
            'install.sh': b'e.g. 0.4.0 \n',
            'install.ps1': b'e.g. 0.4.0 \n',
            'app/src/System.lex.tex': b'version := "0.4.0"\nversion := "0.4.0"\nproductVersion := "0.4.0"\n'
                + (b'applicationModelDigest := "sha256:' + b'a'*64 + b'"\n')*2,
        }
        self.old['app/lexlean.lock'] = (
            b'project_config_sha256 = "' + b'a'*64 + b'"\ncompiler_semantics = "' + b'c'*64
            + b'"\n[[workspace_file]]\npath = "lakefile.toml"\nsha256 = "'
            + hashlib.sha256(self.old['app/lakefile.toml']).hexdigest().encode() + b'"\n')
        self.new = {k: v.replace(b'0.4.0', b'0.5.0') for k, v in self.old.items()}
        self.new['model/cadence.toml'] = self.old['model/cadence.toml'] + r.expected_append(
            dict(version='0.5.0', translated=3, certified=1, green=1,
                 observed_translated=3, observed_certified=1, core_bodies=5))
        self.new['app/lexlean.lock'] = self.old['app/lexlean.lock'].replace(
            hashlib.sha256(self.old['app/lakefile.toml']).hexdigest().encode(),
            hashlib.sha256(self.new['app/lakefile.toml']).hexdigest().encode())

    def verify(self, candidate=None):
        def read(revision, path):
            return (self.old if revision == self.base else self.new)[path]
        return r.verify_release(read, self.base, candidate or self.head, self.obs)

    def test_exact_release(self):
        self.verify()

    def test_historical_edit_refused(self):
        self.new['model/cadence.toml'] = self.new['model/cadence.toml'].replace(b'translated = 2', b'translated = 0')
        with self.assertRaisesRegex(ValueError, 'history'):
            self.verify()

    def test_no_growth(self):
        self.old['crates/uorust/core/frontier.toml'] = b'translated = 2\nbodies = 5\n'
        self.verify(self.base)
        with self.assertRaisesRegex(ValueError, 'growth'):
            self.verify()

    def test_version_only(self):
        for path in ('Cargo.toml', 'app/lakefile.toml', 'README.md', 'install.sh',
                     'install.ps1', 'app/src/System.lex.tex'):
            before = self.new[path]
            self.new[path] += b'other edit\n'
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, 'non-version'):
                self.verify()
            self.new[path] = before

    def test_lock_authority(self):
        self.new['Cargo.lock'] += b'checksum = "different"\n'
        with self.assertRaisesRegex(ValueError, 'Cargo.lock'):
            self.verify()
        self.new['Cargo.lock'] = self.old['Cargo.lock'].replace(b'0.4.0', b'0.5.0')
        self.new['app/lexlean.lock'] = self.new['app/lexlean.lock'].replace(b'c'*64, b'd'*64)
        with self.assertRaisesRegex(ValueError, 'LexLean lock'):
            self.verify()

    def test_green_exact_attempt(self):
        identity = dict(id=r.REPO_ID, full_name=r.REPO)
        run = dict(id=7, run_attempt=2, head_sha=self.base, workflow_id=r.BOOTSTRAP_ID,
                   path='.github/workflows/bootstrap.yml', head_branch='main', status='completed',
                   conclusion='success', event='push', repository=identity, head_repository=identity)
        r.check_green(self.obs, run, run)
        for mutation in (dict(run_attempt=1), dict(conclusion='failure'), dict(head_branch='other'),
                         dict(head_sha=self.head), dict(workflow_id=1), dict(event='pull_request'),
                         dict(head_repository=dict(id=1, full_name=r.REPO))):
            wrong = copy.deepcopy(run)
            wrong.update(mutation)
            with self.subTest(mutation=mutation), self.assertRaises(ValueError):
                r.check_green(self.obs, run, wrong)

    def test_scope_and_mode(self):
        self.assertTrue(policy.allows('release-bump', 'install.sh', ()))
        self.assertTrue(policy.change_allowed('release-bump', 'install.sh', '100755', '100755', 'M'))
        self.assertFalse(policy.change_allowed('ordinary', 'install.sh', '100755', '100755', 'M'))
        self.assertFalse(policy.change_allowed('release-bump', 'install.sh', '100755', '100644', 'M'))
        for path in ('frontier.toml', 'app/src/Brand.lex.tex', 'brand/foundation.lock',
                     'prismpm.lock', '.github/workflows/release.yml', 'rust-toolchain.toml'):
            self.assertFalse(policy.allows('release-bump', path, ()))


if __name__ == '__main__':
    unittest.main()
