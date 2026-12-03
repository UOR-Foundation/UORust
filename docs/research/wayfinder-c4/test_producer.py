import io
import os
import subprocess
import tempfile
import unittest
import zipfile
from pathlib import Path
from producer import package, digest


class Producer(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = Path(self.tmp.name)
        self.git('init', '-q', '-b', 'main')
        self.git('config', 'user.name', 'fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        (self.repo / 'frontier.toml').write_bytes(b'old\n')
        (self.repo / 'template.lock').write_bytes(b'locked\n')
        self.base = self.commit()

    def git(self, *args):
        return subprocess.check_output(['git', '-C', str(self.repo), *args]).decode().strip()

    def commit(self):
        self.git('add', '-A')
        self.git('commit', '-qm', 'fixture')
        return self.git('rev-parse', 'HEAD')

    def modify(self, path='frontier.toml', data=b'new\n'):
        (self.repo / path).write_bytes(data)
        return self.commit()

    def test_positive(self):
        head = self.modify()
        manifest, archive = package(self.repo, self.base, head)
        self.assertEqual((manifest, archive), package(self.repo, self.base, head))
        self.assertEqual(manifest['archiveDigest'], digest(archive))
        self.assertEqual(manifest['files'][0]['old'], digest(b'old\n'))
        self.assertFalse(manifest['acceptance'])
        with zipfile.ZipFile(io.BytesIO(archive)) as z:
            self.assertEqual(z.namelist(), ['frontier.toml'])
            self.assertEqual(z.read('frontier.toml'), b'new\n')

    def test_empty(self):
        m, a = package(self.repo, self.base, self.base)
        self.assertEqual(m['files'], [])
        self.assertEqual(len(a), 22)

    def test_lock(self):
        with self.assertRaisesRegex(ValueError, 'allowlist'):
            package(self.repo, self.base, self.modify('template.lock'))

    def test_add(self):
        with self.assertRaisesRegex(ValueError, 'existing regular'):
            package(self.repo, self.base, self.modify('CONFORMANCE.md'))

    def test_delete(self):
        (self.repo / 'frontier.toml').unlink()
        with self.assertRaisesRegex(ValueError, 'existing regular'):
            package(self.repo, self.base, self.commit())

    def test_mode(self):
        os.chmod(self.repo / 'frontier.toml', 0o755)
        with self.assertRaisesRegex(ValueError, 'existing regular'):
            package(self.repo, self.base, self.commit())

    def test_symlink(self):
        (self.repo / 'frontier.toml').unlink()
        (self.repo / 'frontier.toml').symlink_to('template.lock')
        with self.assertRaisesRegex(ValueError, 'existing regular'):
            package(self.repo, self.base, self.commit())

    def test_stale_base(self):
        self.modify()
        with self.assertRaisesRegex(ValueError, 'direct single-parent'):
            package(self.repo, self.base, self.modify(data=b'again'))

    def test_byte_ceiling(self):
        with self.assertRaisesRegex(ValueError, 'byte ceiling'):
            package(self.repo, self.base, self.modify(data=b'x' * (16 * 1024 * 1024)))

    def test_symbolic_ref(self):
        with self.assertRaisesRegex(ValueError, 'exact commit'):
            package(self.repo, self.base, 'HEAD')


if __name__ == '__main__':
    unittest.main()
