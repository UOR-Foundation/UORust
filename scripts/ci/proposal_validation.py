"""C47: validate an inert generated-output proposal against immutable Git objects.

The caller must independently authenticate the producer, manifest digest and
current protected-main identity. This module grants no publication authority.
It never extracts an archive, writes a ref, runs a producer or opens a PR.
"""
import hashlib
import io
import json
import re
import subprocess
import zipfile
from pathlib import Path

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


def validate(repo, current_main, manifest_bytes, archive, expected_digest):
    """Return immutable proposal identity; never an admission/acceptance receipt."""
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

    def git(*args):
        return subprocess.check_output(['git', '--no-replace-objects', '-C', str(Path(repo)), *args], timeout=30)

    for oid in (base, candidate):
        require(git('cat-file', '-t', oid) == b'commit\n', 'not a commit')
    if candidate != base:
        require(git('rev-list', '--parents', '-n', '1', candidate).decode().split() == [candidate, base],
                'not a direct single-parent child')
    raw = git('diff-tree', '--no-commit-id', '--no-renames', '-r', '--raw', '-z', '--abbrev=40', base, candidate)
    fields = raw.split(b'\0')
    require(fields[-1] == b'' and len(fields) % 2 == 1, 'invalid diff')
    rows, payload, total = [], {}, 0
    for header, name in zip(fields[0:-1:2], fields[1:-1:2]):
        path = name.decode('ascii')
        require(path in PATHS and path not in payload, 'path outside ordinary output scope')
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
