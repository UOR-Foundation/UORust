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
from proposal_policy import allows, change_allowed, max_rows
from proposal_release import verify_release, observation_shape
from proposal_upstream import verify_frame
from proposal_formula import verify_formula, evidence_shape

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
    paths, stored, payload = [], [], {}
    for row in rows:
        require(isinstance(row, dict) and set(row) ==
                {'path', 'old', 'next', 'oldMode', 'newMode', 'bytes'}, 'transport row shape')
        path = row['path']
        mode_pair = (row['oldMode'], row['newMode'])
        status = {('100644', '100644'): 'M', ('100755', '100755'): 'M', ('000000', '100644'): 'A',
                  ('100644', '000000'): 'D'}.get(mode_pair) if all(isinstance(m, str) for m in mode_pair) else None
        require(isinstance(path, str) and allows(writer, path, PATHS) and path not in paths
                and change_allowed(writer, path, *mode_pair, status)
                and type(row['bytes']) is int and 0 <= row['bytes'] <= LIMIT
                and (row['old'] is None if status == 'A' else isinstance(row['old'], str))
                and (row['next'] is None and row['bytes'] == 0 if status == 'D'
                     else isinstance(row['next'], str)), 'transport scope or mode')
        paths.append(path)
        if status != 'D':
            stored.append(path)
    require(paths == sorted(paths), 'transport order')
    total = 0
    with zipfile.ZipFile(io.BytesIO(archive)) as z:
        infos = z.infolist()
        require([i.filename for i in infos] == stored, 'transport archive inventory')
        by_path = {i.filename: i for i in infos}
        for row in rows:
            path = row['path']
            line = git('ls-tree', base, '--', path).decode('ascii').rstrip('\n')
            fields = line.split()
            before = None
            if row['oldMode'] == '000000':
                require(not line, 'transport addition already exists')
            else:
                require(len(fields) == 4 and fields[:2] == [row['oldMode'], 'blob']
                        and fields[3] == path, 'transport base path or mode')
                old_size = int(git('cat-file', '-s', fields[2]))
                total += old_size
                require(total <= LIMIT, 'transport byte ceiling')
                before = git('cat-file', 'blob', fields[2])
                require(len(before) == old_size and digest(before) == row['old'],
                        'transport old blob mismatch')
            after = None
            if row['newMode'] != '000000':
                info = by_path[path]
                require(info.create_system == 3 and info.external_attr >> 16 == int(row['newMode'], 8)
                        and info.compress_type == zipfile.ZIP_DEFLATED and not info.flag_bits & 1
                        and info.file_size == row['bytes'], 'transport entry type or size')
                total += info.file_size
                require(total <= LIMIT, 'transport byte ceiling')
                with z.open(info) as source:
                    after = source.read(info.file_size + 1)
                require(len(after) == info.file_size and digest(after) == row['next'],
                        'transport new blob mismatch')
            require(before != after, 'transport unchanged blob')
            payload[path] = after

    modes = {row['path']: row['newMode'] for row in rows}
    with tempfile.TemporaryDirectory(prefix='uorust-proposal-') as temp:
        env = dict(os.environ, GIT_INDEX_FILE=str(Path(temp) / 'index'))
        git('read-tree', base, env=env)
        for path, data in payload.items():
            if data is None:
                git('update-index', '--force-remove', '--', path, env=env)
            else:
                oid = git('hash-object', '-w', '--stdin', data=data).decode().strip()
                git('update-index', '--add', '--cacheinfo', f'{modes[path]},{oid},{path}', env=env)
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
    keys = {'schema', 'base', 'candidate', 'files', 'archiveDigest', 'archiveBytes', 'claim', 'acceptance'}
    if writer == 'release-bump':
        keys.add('releaseObservation')
    if writer == 'release-formula':
        keys.add('formulaEvidence')
    require(isinstance(m, dict) and set(m) == keys, 'manifest shape')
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
        require(header.startswith(b':') and change_allowed(writer, path, old_mode, mode, status),
                'file change outside writer scope or regular mode')
        old_size = 0 if status == 'A' else int(git('cat-file', '-s', old))
        size = 0 if status == 'D' else int(git('cat-file', '-s', new))
        total += old_size + size
        require(total <= LIMIT, 'Git payload byte ceiling')
        before = None if status == 'A' else git('cat-file', 'blob', old)
        after = None if status == 'D' else git('cat-file', 'blob', new)
        require(len(before or b'') == old_size and len(after or b'') == size, 'Git blob size mismatch')
        if after is not None:
            payload[path] = after
        rows.append(dict(path=path, old=None if before is None else digest(before),
                         next=None if after is None else digest(after), oldMode=old_mode,
                         newMode=mode, bytes=size))
    require(m['files'] == sorted(rows, key=lambda row: row['path']), 'manifest differs from Git diff')
    modes = {row['path']: int(row['newMode'], 8) for row in rows}
    with zipfile.ZipFile(io.BytesIO(archive)) as z:
        infos = z.infolist()
        require([i.filename for i in infos] == sorted(payload), 'archive inventory differs from Git diff')
        for info in infos:
            expected = payload[info.filename]
            require(info.create_system == 3 and info.external_attr >> 16 == modes[info.filename]
                    and info.compress_type == zipfile.ZIP_DEFLATED and not info.flag_bits & 1
                    and info.file_size == len(expected), 'archive entry type or size mismatch')
            with z.open(info) as source:
                require(source.read(len(expected) + 1) == expected, 'archive bytes differ from Git')
    if writer == 'translator-pin':
        prior = git('cat-file', 'blob', base + ':TRANSLATOR_REV')
        require(re.fullmatch(rb'[0-9a-f]{40}\nblake3:[0-9a-f]{64}\n', prior),
                'invalid previous translator pin')
        if candidate != base:
            pin = payload.get('TRANSLATOR_REV', b'')
            require(re.fullmatch(base.encode() + rb'\nblake3:[0-9a-f]{64}\n', pin),
                    'translator pin must bind the exact built base')
            require(prior.splitlines()[1] != pin.splitlines()[1],
                    'translator pin unchanged fingerprint')
    extra = {}
    if writer == 'release-formula':
        evidence = evidence_shape(m['formulaEvidence'])
        require(git('merge-base', base, evidence['source']).decode().strip() == evidence['source'],
                'formula release source is not on main')
        def read_formula(revision, path):
            ref = revision + ':' + path
            size = int(git('cat-file', '-s', ref))
            require(0 < size <= LIMIT, 'formula input size')
            return git('cat-file', 'blob', ref)
        verify_formula(read_formula, base, candidate, evidence)
        extra['formulaEvidence'] = evidence
    if writer == 'upstream' and candidate != base:
        def read_frame(revision, path):
            ref = revision + ':' + path
            size = int(git('cat-file', '-s', ref))
            require(0 < size <= LIMIT, 'frame input size')
            return git('cat-file', 'blob', ref)
        extra['upstreamFrame'] = verify_frame(read_frame, base, candidate)
    if writer == 'release-bump':
        obs = observation_shape(m['releaseObservation'])
        require(git('merge-base', base, obs['head']).decode().strip() == obs['head'],
                'release observation is not an ancestor of base')

        def read(revision, path):
            ref = revision + ':' + path
            size = int(git('cat-file', '-s', ref))
            require(0 < size <= LIMIT, 'release input size')
            return git('cat-file', 'blob', ref)

        verify_release(read, base, candidate, obs)
    return {'base': base, 'candidate': candidate, 'manifestDigest': expected_digest,
            'archiveDigest': m['archiveDigest'], 'outcome': 'NO_CHANGE' if not rows else 'VALIDATED_PROPOSAL',
            'acceptance': False, **extra}
