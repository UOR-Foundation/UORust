"""Real Git and ZIP fixtures; no provider authority or network."""
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('proposal_validation', HERE / 'proposal_validation.py')
v = importlib.util.module_from_spec(spec)
spec.loader.exec_module(v)


class ProposalValidation(unittest.TestCase):
    def setUp(self):
        self.repo = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.git('init', '-q', '-b', 'main')
        self.git('config', 'user.name', 'fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        for path in ('frontier.toml', 'template.lock', 'app/src/Brand.lex.tex'):
            file = self.repo / path
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_bytes(b'old\n')
        self.base = self.commit()
        (self.repo / 'frontier.toml').write_bytes(b'new\n')
        self.head = self.commit()
        self.manifest = dict(schema='uor/research-producer/1', base=self.base, candidate=self.head,
                             files=[dict(path='frontier.toml', old=v.digest(b'old\n'), next=v.digest(b'new\n'),
                                         oldMode='100644', newMode='100644', bytes=4)],
                             claim='producer', acceptance=False)
        self.archive = self.zip([('frontier.toml', b'new\n')])

    def git(self, *args):
        return subprocess.check_output(['git', '-C', str(self.repo), *args]).decode().strip()

    def commit(self):
        self.git('add', '-A')
        self.git('commit', '-qm', 'fixture')
        return self.git('rev-parse', 'HEAD')

    def zip(self, entries, mode=0o100644):
        buf = io.BytesIO()
        with zipfile.ZipFile(buf, 'w') as z:
            for path, data in entries:
                info = zipfile.ZipInfo(path)
                info.create_system = 3
                info.external_attr = mode << 16
                z.writestr(info, data, compress_type=zipfile.ZIP_DEFLATED)
        return buf.getvalue()

    def check(self, *, base=None, manifest=None, archive=None, digest=None):
        m = dict(self.manifest if manifest is None else manifest)
        a = self.archive if archive is None else archive
        m.update(archiveDigest=v.digest(a), archiveBytes=len(a))
        raw = json.dumps(m, sort_keys=True).encode()
        return v.validate(self.repo, base or self.base, raw, a, digest or v.digest(raw))

    def test_valid_is_not_acceptance(self):
        self.assertEqual(self.check()['outcome'], 'VALIDATED_PROPOSAL')
        self.assertFalse(self.check()['acceptance'])

    def test_noop(self):
        m = dict(self.manifest, candidate=self.base, files=[])
        self.assertEqual(self.check(manifest=m, archive=self.zip([]))['outcome'], 'NO_CHANGE')

    def test_stale_and_digest_refused(self):
        for kw in (dict(base=self.head), dict(digest='0' * 64)):
            with self.subTest(kw=kw), self.assertRaises(ValueError):
                self.check(**kw)

    def test_forged_manifest_and_claim_refused(self):
        for m in (dict(self.manifest, acceptance=True), dict(self.manifest, files=[]),
                  dict(self.manifest, files=[dict(self.manifest['files'][0], bytes=8)])):
            with self.assertRaises(ValueError):
                self.check(manifest=m)

    def test_archive_injection_and_tampering(self):
        for a in (self.zip([('frontier.toml', b'bad\n')]),
                  self.zip([('../frontier.toml', b'new\n')]),
                  self.zip([('frontier.toml', b'new\n'), ('extra', b'x')]),
                  self.zip([('frontier.toml', b'new\n')], mode=0o120777)):
            with self.assertRaises(ValueError):
                self.check(archive=a)

    def test_protected_scope_and_non_direct_commit(self):
        self.git('reset', '--hard', self.base)
        for path in ('template.lock', 'app/src/Brand.lex.tex'):
            (self.repo / path).write_bytes(b'new\n')
            head = self.commit()
            with self.assertRaisesRegex(ValueError, 'scope'):
                self.check(manifest=dict(self.manifest, candidate=head))
            self.git('reset', '--hard', self.base)
        self.git('reset', '--hard', self.head)
        (self.repo / 'frontier.toml').write_bytes(b'newer\n')
        with self.assertRaisesRegex(ValueError, 'direct'):
            self.check(manifest=dict(self.manifest, candidate=self.commit()))

    def test_duplicate_manifest_key(self):
        raw = b'{"base": 1, "base": 2}'
        with self.assertRaisesRegex(ValueError, 'duplicate'):
            v.validate(self.repo, self.base, raw, self.archive, v.digest(raw))


    def test_producer_roundtrip_deterministic(self):
        producer = self.producer()
        raw, archive = producer.package(self.repo, self.base, self.head)
        self.assertEqual((raw, archive), producer.package(self.repo, self.base, self.head))
        self.assertEqual(v.validate(self.repo, self.base, raw, archive, v.digest(raw))['outcome'],
                         'VALIDATED_PROPOSAL')
        self.assertEqual(self.git('rev-parse', 'HEAD'), self.head)

    def producer(self):
        spec = importlib.util.spec_from_file_location('proposal_producer', HERE / 'proposal_producer.py')
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def test_transport_roundtrip_between_independent_repositories(self):
        consumer = Path(self.enterContext(tempfile.TemporaryDirectory()))
        subprocess.check_call(['git', 'init', '-q', '-b', 'main', str(consumer)])
        subprocess.check_call(['git', '-C', str(consumer), 'fetch', '-q',
                               str(self.repo), self.base])
        subprocess.check_call(['git', '-C', str(consumer), 'checkout', '-q',
                               '--detach', self.base])
        raw, archive = self.producer().package_transport(self.repo, self.base, self.head)
        candidate = json.loads(raw)['candidate']
        self.assertNotEqual(candidate, self.head)
        self.assertNotEqual(subprocess.run(
            ['git', '-C', str(consumer), 'cat-file', '-e', candidate],
            stderr=subprocess.DEVNULL).returncode, 0)
        self.assertEqual(v.validate(consumer, self.base, raw, archive, v.digest(raw))['candidate'],
                         candidate)
        self.assertEqual(subprocess.check_output(
            ['git', '-C', str(consumer), 'rev-parse', 'HEAD']).decode().strip(), self.base)
        self.assertEqual(subprocess.check_output(
            ['git', '-C', str(consumer), 'status', '--porcelain']), b'')

    def test_transport_forged_candidate_refused(self):
        consumer = Path(self.enterContext(tempfile.TemporaryDirectory()))
        subprocess.check_call(['git', 'init', '-q', '-b', 'main', str(consumer)])
        subprocess.check_call(['git', '-C', str(consumer), 'fetch', '-q',
                               str(self.repo), self.base])
        raw, archive = self.producer().package_transport(self.repo, self.base, self.head)
        manifest = json.loads(raw)
        manifest['candidate'] = 'f' * 40
        raw = json.dumps(manifest).encode()
        with self.assertRaisesRegex(ValueError, 'transport candidate mismatch'):
            v.validate(consumer, self.base, raw, archive, v.digest(raw))

    def test_worktree_producer_preserves_index_and_head(self):
        self.git('reset', '--hard', self.base)
        (self.repo / 'frontier.toml').write_bytes(b'new\n')
        status = self.git('status', '--porcelain')
        producer = self.producer()
        raw, archive = producer.package_worktree(self.repo, self.base)
        self.assertEqual((raw, archive), producer.package_worktree(self.repo, self.base))
        self.assertEqual(v.validate(self.repo, self.base, raw, archive, v.digest(raw))['outcome'],
                         'VALIDATED_PROPOSAL')
        self.assertEqual(self.git('rev-parse', 'HEAD'), self.base)
        self.assertEqual(self.git('status', '--porcelain'), status)
        self.assertEqual(self.git('diff', '--cached', '--name-only'), '')

    def test_worktree_refuses_untracked_and_protected_changes(self):
        self.git('reset', '--hard', self.base)
        producer = self.producer()
        for path in ('template.lock', 'new-output'):
            file = self.repo / path
            file.write_bytes(b'new\n')
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, 'scope'):
                producer.package_worktree(self.repo, self.base)
            if path == 'new-output':
                file.unlink()
            else:
                self.git('restore', '--', path)
        self.assertEqual(self.git('diff', '--cached', '--name-only'), '')

    def test_worktree_noop_staged_and_stale_controls(self):
        self.git('reset', '--hard', self.base)
        producer = self.producer()
        raw, archive = producer.package_worktree(self.repo, self.base)
        self.assertEqual(v.validate(self.repo, self.base, raw, archive, v.digest(raw))['outcome'],
                         'NO_CHANGE')
        with self.assertRaisesRegex(ValueError, 'checkout base mismatch'):
            producer.package_worktree(self.repo, self.head)
        (self.repo / 'frontier.toml').write_bytes(b'new\n')
        self.git('add', 'frontier.toml')
        with self.assertRaisesRegex(ValueError, 'pre-staged'):
            producer.package_worktree(self.repo, self.base)

    def test_library_scopes_are_disjoint_and_base_bound(self):
        self.git('reset', '--hard', self.base)
        core = 'crates/uorust/core/num.toml'
        std = 'crates/uorust/std/num.toml'
        ledger = 'crates/uorust/ledger/core.toml'
        for path in (core, std, ledger):
            f = self.repo / path
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_bytes(b'old\n')
        base = self.commit()
        producer = self.producer()
        for path in (core, ledger):
            (self.repo / path).write_bytes(b'new\n')
        raw, archive = producer.package_worktree(self.repo, base, 'core')
        self.assertEqual(v.validate(self.repo, base, raw, archive, v.digest(raw),
                                    writer='core')['outcome'], 'VALIDATED_PROPOSAL')
        for scope in ('ordinary', 'std'):
            with self.assertRaisesRegex(ValueError, 'scope'):
                v.validate(self.repo, base, raw, archive, v.digest(raw), writer=scope)
        (self.repo / std).write_bytes(b'new\n')
        with self.assertRaisesRegex(ValueError, 'scope'):
            producer.package_worktree(self.repo, base, 'core')

    def test_library_scope_refuses_new_deleted_and_nested_files(self):
        self.git('reset', '--hard', self.base)
        path = self.repo / 'crates/uorust/core/num.toml'
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(b'old\n')
        base = self.commit()
        producer = self.producer()
        path.unlink()
        with self.assertRaises(ValueError):
            producer.package_worktree(self.repo, base, 'core')
        path.write_bytes(b'old\n')
        for relative in ('crates/uorust/core/new.toml',
                         'crates/uorust/core/sub/num.toml'):
            f = self.repo / relative
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_bytes(b'new\n')
            with self.assertRaises(ValueError):
                producer.package_worktree(self.repo, base, 'core')
            f.unlink()

    def test_crates_add_delete_and_modify_roundtrip(self):
        self.git('reset', '--hard', self.base)
        root = self.repo / 'crates/uorust/crates/example'
        root.mkdir(parents=True)
        (root / 'frontier.toml').write_bytes(b'old\n')
        (root / 'removed.toml').write_bytes(b'old\n')
        base = self.commit()
        (root / 'frontier.toml').write_bytes(b'new\n')
        (root / 'removed.toml').unlink()
        (root / 'new#1.toml').write_bytes(b'new\n')
        raw, archive = self.producer().package_worktree(self.repo, base, 'crates')
        consumer = Path(self.enterContext(tempfile.TemporaryDirectory()))
        subprocess.check_call(['git', 'init', '-q', '-b', 'main', str(consumer)])
        subprocess.check_call(['git', '-C', str(consumer), 'fetch', '-q', str(self.repo), base])
        result = v.validate(consumer, base, raw, archive, v.digest(raw), writer='crates')
        self.assertEqual(result['outcome'], 'VALIDATED_PROPOSAL')
        self.assertFalse(result['acceptance'])
        self.assertEqual(result['candidate'], json.loads(raw)['candidate'])
        with self.assertRaisesRegex(ValueError, 'scope'):
            v.validate(consumer, base, raw, archive, v.digest(raw), writer='core')

    def test_crates_scope_refuses_nonregister_and_ledger_deletion(self):
        self.git('reset', '--hard', self.base)
        ledger = self.repo / 'crates/uorust/ledger/crates.toml'
        ledger.parent.mkdir(parents=True)
        ledger.write_bytes(b'old\n')
        base = self.commit()
        ledger.unlink()
        with self.assertRaises(ValueError):
            self.producer().package_worktree(self.repo, base, 'crates')
        ledger.write_bytes(b'old\n')
        for rel in ('crates/uorust/crates/example/run.sh',
                    'crates/uorust/crates/example/nested/file.toml',
                    'crates/uorust/ledger/core.toml'):
            p = self.repo / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_bytes(b'x')
            with self.assertRaises(ValueError):
                self.producer().package_worktree(self.repo, base, 'crates')
            p.unlink()

    def test_crates_deleted_entry_cannot_carry_archive_bytes(self):
        self.git('reset', '--hard', self.base)
        path = 'crates/uorust/crates/example/removed.toml'
        f = self.repo / path
        f.parent.mkdir(parents=True)
        f.write_bytes(b'old\n')
        base = self.commit()
        f.unlink()
        raw, archive = self.producer().package_worktree(self.repo, base, 'crates')
        forged = self.zip([(path, b'old\n')])
        manifest = json.loads(raw)
        manifest.update(archiveDigest=v.digest(forged), archiveBytes=len(forged))
        raw = json.dumps(manifest).encode()
        with self.assertRaisesRegex(ValueError, 'inventory'):
            v.validate(self.repo, base, raw, forged, v.digest(raw), writer='crates')

    def test_certified_scope_roundtrip_and_no_other_source(self):
        self.git('reset', '--hard', self.base)
        roots = self.repo / 'crates/certified/roots'
        roots.mkdir(parents=True)
        old = roots / 'uorust_certified_old.rs'
        old.write_bytes(b'old\n')
        adapter = self.repo / 'crates/uorust/src/certified.rs'
        adapter.parent.mkdir(parents=True)
        adapter.write_bytes(b'old\n')
        base = self.commit()
        old.unlink()
        (roots / 'uorust_certified_new.rs').write_bytes(b'new\n')
        adapter.write_bytes(b'new\n')
        raw, archive = self.producer().package_worktree(self.repo, base, 'certified')
        consumer = Path(self.enterContext(tempfile.TemporaryDirectory()))
        subprocess.check_call(['git', 'init', '-q', '-b', 'main', str(consumer)])
        subprocess.check_call(['git', '-C', str(consumer), 'fetch', '-q', str(self.repo), base])
        result = v.validate(consumer, base, raw, archive, v.digest(raw), writer='certified')
        self.assertEqual(result['candidate'], json.loads(raw)['candidate'])
        self.assertFalse(result['acceptance'])
        with self.assertRaisesRegex(ValueError, 'scope'):
            v.validate(consumer, base, raw, archive, v.digest(raw), writer='ordinary')
        for relative in ('crates/uorust/src/lib.rs', 'crates/certified/build.rs',
                         'Cargo.lock', 'crates/certified/targets.json'):
            path = self.repo / relative
            path.write_bytes(b'outside\n')
            with self.assertRaises(ValueError):
                self.producer().package_worktree(self.repo, base, 'certified')
            path.unlink()

    def test_certified_adapter_cannot_be_deleted(self):
        self.git('reset', '--hard', self.base)
        path = self.repo / 'crates/uorust/src/certified.rs'
        path.parent.mkdir(parents=True)
        path.write_bytes(b'old\n')
        base = self.commit()
        path.unlink()
        with self.assertRaises(ValueError):
            self.producer().package_worktree(self.repo, base, 'certified')

    def test_translator_pin_transport_exact_base(self):
        self.git('reset', '--hard', self.base)
        pin = self.repo / 'TRANSLATOR_REV'
        pin.write_text('a'*40 + '\nblake3:' + 'b'*64 + '\n')
        base = self.commit()
        pin.write_text(base + '\nblake3:' + 'c'*64 + '\n')
        raw, archive = self.producer().package_worktree(self.repo, base, 'translator-pin')
        consumer = Path(self.enterContext(tempfile.TemporaryDirectory()))
        subprocess.check_call(['git', 'init', '-q', '-b', 'main', str(consumer)])
        subprocess.check_call(['git', '-C', str(consumer), 'fetch', '-q', str(self.repo), base])
        result = v.validate(consumer, base, raw, archive, v.digest(raw), writer='translator-pin')
        self.assertEqual(result['candidate'], json.loads(raw)['candidate'])
        self.assertFalse(result['acceptance'])
        with self.assertRaises(ValueError):
            v.validate(consumer, base, raw, archive, v.digest(raw))

    def test_translator_pin_refuses_stale_malformed_and_same_fingerprint(self):
        self.git('reset', '--hard', self.base)
        pin = self.repo / 'TRANSLATOR_REV'
        pin.write_text('a'*40 + '\nblake3:' + 'b'*64 + '\n')
        base = self.commit()
        for text in ('a'*40 + '\nblake3:' + 'c'*64 + '\n',
                     base + '\nblake3:' + 'b'*64 + '\n',
                     base + '\nblake3:short\n'):
            pin.write_text(text)
            raw, archive = self.producer().package_worktree(self.repo, base, 'translator-pin')
            with self.subTest(text=text), self.assertRaises(ValueError):
                v.validate(self.repo, base, raw, archive, v.digest(raw), writer='translator-pin')
        self.git('reset', '--hard', base)
        raw, archive = self.producer().package_worktree(self.repo, base, 'translator-pin')
        self.assertEqual(v.validate(self.repo, base, raw, archive, v.digest(raw), writer='translator-pin')['outcome'], 'NO_CHANGE')

    def test_producer_no_change(self):
        raw, archive = self.producer().package(self.repo, self.base, self.base)
        self.assertEqual(v.validate(self.repo, self.base, raw, archive, v.digest(raw))['outcome'],
                         'NO_CHANGE')

    def test_producer_scope_and_history(self):
        producer = self.producer()
        for path in ('template.lock', 'app/src/Brand.lex.tex', 'CONFORMANCE.md'):
            self.git('reset', '--hard', self.base)
            (self.repo / path).write_bytes(b'new\n')
            with self.subTest(path=path), self.assertRaises(ValueError):
                producer.package(self.repo, self.base, self.commit())
        self.git('reset', '--hard', self.head)
        (self.repo / 'frontier.toml').write_bytes(b'newer\n')
        with self.assertRaisesRegex(ValueError, 'direct'):
            producer.package(self.repo, self.base, self.commit())

    def test_producer_refuses_symbolic_and_nonregular(self):
        producer = self.producer()
        with self.assertRaises(ValueError):
            producer.package(self.repo, self.base, 'HEAD')
        self.git('reset', '--hard', self.base)
        (self.repo / 'frontier.toml').unlink()
        (self.repo / 'frontier.toml').symlink_to('template.lock')
        with self.assertRaises(ValueError):
            producer.package(self.repo, self.base, self.commit())


if __name__ == '__main__':
    unittest.main()
