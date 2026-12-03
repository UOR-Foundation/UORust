"""C47: validate an inert generated-output proposal against immutable Git objects.

The caller must independently authenticate the producer, manifest digest and
current protected-main identity. This module grants no publication authority.
It never extracts an archive, writes a ref, runs a producer or opens a PR.
"""
import hashlib
import io
import json
import os
import re
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from proposal_policy import allows, max_rows

# Ordinary regeneration only. Brand authority, release versions, SDK and
# translator export have separate authorization; never accept directory globs.
PATHS = frozenset((
    'frontier.toml', 'lift-verdicts.toml', 'CONFORMANCE.md',
    'crates/uorust/tests/fixtures/mir-path/lift-verdicts.toml',
    'app/src/Architecture.lex.tex', 'app/src/Design.lex.tex',
    'app/src/Features.lex.tex', 'app/src/Security.lex.tex',
    'app/src/Quality.lex.tex', 'app/src/Release.lex.tex',
    'app/src/Cadence.lex.tex', 'app/src/Users.lex.tex',
    'app/src/Foundation/Experience/V1/Model.lex.tex',
))
LIMIT = 16 * 1024 * 1024
MANIFEST_LIMIT = 64 * 1024


def require(ok, why):
    if not ok:
        raise ValueError(why)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def unique_object(pairs):
    obj = {}
    for key, value in pairs:
        require(key not in obj, 'duplicate manifest key')
        obj[key] = value
    return obj


def canonical_commit(git, base, tree):
    """Stable, unsigned transport object; it conveys no admission authority."""
    raw = (f'tree {tree}\nparent {base}\n'
           'author UORust proposal <proposal@uorust.invalid> 0 +0000\n'
           'committer UORust proposal <proposal@uorust.invalid> 0 +0000\n\n'
           'Ordinary generated-output proposal\n').encode('ascii')
    return git('hash-object', '-t', 'commit', '-w', '--stdin', data=raw).decode().strip()


def restore_candidate(git, base, candidate, rows, archive, writer):
    """Reconstruct only an ordinary transport object in a temporary index.

    No extraction, checkout, producer execution, ref or PR write occurs.
    The caller has already checked the manifest digest and current base.
    """
    require(isinstance(rows, list) and 0 < len(rows) <= max_rows(writer, PATHS), 'transport inventory')
    paths = []
    for row in rows:
        require(isinstance(row, dict) and set(row) ==
                {'path', 'old', 'next', 'oldMode', 'newMode', 'bytes'}, 'transport row shape')
        path = row['path']
        require(isinstance(path, str) and allows(writer, path, PATHS) and path not in paths
                and row['oldMode'] == row['newMode'] == '100644'
                and type(row['bytes']) is int and 0 <= row['bytes'] <= LIMIT,
                'transport scope or mode')
        paths.append(path)
    require(paths == sorted(paths), 'transport order')
    payload = {}
    total = 0
    with zipfile.ZipFile(io.BytesIO(archive)) as z:
        infos = z.infolist()
        require([i.filename for i in infos] == paths, 'transport archive inventory')
        for row, info in zip(rows, infos):
            path = row['path']
            require(info.create_system == 3 and info.external_attr >> 16 == 0o100644
                    and info.compress_type == zipfile.ZIP_DEFLATED and not info.flag_bits & 1
                    and info.file_size == row['bytes'], 'transport entry type or size')
            line = git('ls-tree', base, '--', path).decode('ascii').rstrip('\n')
            fields = line.split()
            require(len(fields) == 4 and fields[:2] == ['100644', 'blob']
                    and fields[3] == path, 'transport base path or mode')
            old_size = int(git('cat-file', '-s', fields[2]))
            total += old_size + info.file_size
            require(total <= LIMIT, 'transport byte ceiling')
            before = git('cat-file', 'blob', fields[2])
            with z.open(info) as source:
                after = source.read(info.file_size + 1)
            require(len(before) == old_size and len(after) == info.file_size
                    and digest(before) == row['old'] and digest(after) == row['next']
                    and before != after, 'transport blob mismatch')
            payload[path] = after

    with tempfile.TemporaryDirectory(prefix='uorust-proposal-') as temp:
        env = dict(os.environ, GIT_INDEX_FILE=str(Path(temp) / 'index'))
        git('read-tree', base, env=env)
        for path, data in payload.items():
            oid = git('hash-object', '-w', '--stdin', data=data).decode().strip()
            git('update-index', '--cacheinfo', f'100644,{oid},{path}', env=env)
        tree = git('write-tree', env=env).decode().strip()
        require(canonical_commit(git, base, tree) == candidate, 'transport candidate mismatch')


def validate(repo, current_main, manifest_bytes, archive, expected_digest, writer='ordinary'):
    """Return immutable proposal identity; never an admission/acceptance receipt."""
    max_rows(writer, PATHS)
    require(isinstance(manifest_bytes, bytes) and len(manifest_bytes) <= MANIFEST_LIMIT,
            'manifest size or type')
    require(isinstance(archive, bytes) and len(archive) <= LIMIT, 'archive size or type')
    require(isinstance(expected_digest, str) and digest(manifest_bytes) == expected_digest,
            'manifest authentication binding mismatch')
    m = json.loads(manifest_bytes, object_pairs_hook=unique_object)
    require(isinstance(m, dict) and set(m) == {
        'schema', 'base', 'candidate', 'files', 'archiveDigest', 'archiveBytes', 'claim', 'acceptance'},
        'manifest shape')
    require(m['schema'] == 'uor/research-producer/1' and m['claim'] == 'producer'
            and m['acceptance'] is False, 'producer claim is not acceptance')
    require(type(m['archiveBytes']) is int and m['archiveBytes'] == len(archive)
            and m['archiveDigest'] == digest(archive), 'archive identity mismatch')
    base, candidate = m['base'], m['candidate']
    for oid in (current_main, base, candidate):
        require(isinstance(oid, str) and re.fullmatch(r'[0-9a-f]{40}', oid), 'exact commit required')
    require(base == current_main, 'stale base')

    def git(*args, data=None, env=None):
        return subprocess.check_output(
            ['git', '--no-replace-objects', '-C', str(Path(repo)), *args],
            input=data, env=env, timeout=30)

    require(git('cat-file', '-t', base) == b'commit\n', 'not a base commit')
    exists = subprocess.run(
        ['git', '--no-replace-objects', '-C', str(Path(repo)),
         'cat-file', '-e', candidate], stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL, timeout=30).returncode
    if exists != 0:
        restore_candidate(git, base, candidate, m['files'], archive, writer)
    require(git('cat-file', '-t', candidate) == b'commit\n', 'not a commit')
    if candidate != base:
        require(git('rev-list', '--parents', '-n', '1', candidate).decode().split() == [candidate, base],
                'not a direct single-parent child')
    raw = git('diff-tree', '--no-commit-id', '--no-renames', '-r', '--raw', '-z', '--abbrev=40', base, candidate)
    fields = raw.split(b'\0')
    require(fields[-1] == b'' and len(fields) % 2 == 1, 'invalid diff')
    require(len(fields) // 2 <= max_rows(writer, PATHS), 'proposal row ceiling')
    rows, payload, total = [], {}, 0
    for header, name in zip(fields[0:-1:2], fields[1:-1:2]):
        path = name.decode('ascii')
        require(allows(writer, path, PATHS) and path not in payload, 'path outside ordinary output scope')
        old_mode, mode, old, new, status = header[1:].decode('ascii').split()
        require(header.startswith(b':') and old_mode == mode == '100644' and status == 'M',
                'only existing regular file modifications allowed')
        old_size, size = (int(git('cat-file', '-s', oid)) for oid in (old, new))
        total += old_size + size
        require(total <= LIMIT, 'Git payload byte ceiling')
        before, after = git('cat-file', 'blob', old), git('cat-file', 'blob', new)
        require(len(before) == old_size and len(after) == size, 'Git blob size mismatch')
        payload[path] = after
        rows.append(dict(path=path, old=digest(before), next=digest(after), oldMode=old_mode,
                         newMode=mode, bytes=size))
    require(m['files'] == sorted(rows, key=lambda row: row['path']), 'manifest differs from Git diff')
    with zipfile.ZipFile(io.BytesIO(archive)) as z:
        infos = z.infolist()
        require([i.filename for i in infos] == sorted(payload), 'archive inventory differs from Git diff')
        for info in infos:
            expected = payload[info.filename]
            require(info.create_system == 3 and info.external_attr >> 16 == 0o100644
                    and info.compress_type == zipfile.ZIP_DEFLATED and not info.flag_bits & 1
                    and info.file_size == len(expected), 'archive entry type or size mismatch')
            with z.open(info) as source:
                require(source.read(len(expected) + 1) == expected, 'archive bytes differ from Git')
    return {'base': base, 'candidate': candidate, 'manifestDigest': expected_digest,
            'archiveDigest': m['archiveDigest'], 'outcome': 'NO_CHANGE' if not rows else 'VALIDATED_PROPOSAL',
            'acceptance': False}
