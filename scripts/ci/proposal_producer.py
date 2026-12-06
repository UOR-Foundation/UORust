"""C47: package ordinary generated output; never authenticate or publish it."""
import argparse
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
from proposal_release import observation_shape
from proposal_formula import evidence_shape

# Deliberately independent of the privileged consumer. Keep this narrow
# ordinary-output contract aligned by round-trip and refusal controls.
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


def require(ok, message):
    if not ok:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def package(repo, base, candidate, writer='ordinary'):
    """Return inert manifest and ZIP bytes from exact commits, with no writes."""
    def git(*args):
        return subprocess.check_output(['git', '--no-replace-objects', '-C', str(repo), *args], timeout=30)

    for oid in (base, candidate):
        require(isinstance(oid, str) and re.fullmatch(r'[0-9a-f]{40}', oid), 'exact commit required')
        require(git('cat-file', '-t', oid) == b'commit\n', 'not a commit')
    if base != candidate:
        parents = git('rev-list', '--parents', '-n', '1', candidate).decode().split()
        require(parents == [candidate, base], 'candidate is not direct single-parent child')
    raw = git('diff-tree', '--no-commit-id', '--no-renames', '-r', '--raw', '-z', '--abbrev=40', base, candidate)
    fields = raw.split(b'\0')
    require(fields[-1] == b'' and len(fields) % 2 == 1, 'invalid diff')
    require(len(fields) // 2 <= max_rows(writer, PATHS), 'proposal row ceiling')
    rows, payload, total = [], {}, 0
    for header, path_bytes in zip(fields[0:-1:2], fields[1:-1:2]):
        path = path_bytes.decode('ascii')
        require(allows(writer, path, PATHS) and path not in payload, 'path outside ordinary output scope')
        old_mode, mode, old, new, status = header[1:].decode('ascii').split()
        require(header.startswith(b':') and change_allowed(writer, path, old_mode, mode, status),
                'file change outside writer scope or regular mode')
        size = 0 if status == 'D' else int(git('cat-file', '-s', new))
        old_size = 0 if status == 'A' else int(git('cat-file', '-s', old))
        total += size + old_size
        require(total <= LIMIT, 'byte ceiling')
        before = None if status == 'A' else git('cat-file', 'blob', old)
        after = None if status == 'D' else git('cat-file', 'blob', new)
        require(len(before or b'') == old_size and len(after or b'') == size, 'size mismatch')
        if after is not None:
            payload[path] = after
        rows.append(dict(path=path, old=None if before is None else digest(before),
                         next=None if after is None else digest(after),
                         oldMode=old_mode, newMode=mode, bytes=size))
    modes = {row['path']: int(row['newMode'], 8) for row in rows}
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, 'w') as z:
        for path in sorted(payload):
            info = zipfile.ZipInfo(path, (1980, 1, 1, 0, 0, 0))
            info.create_system = 3
            info.external_attr = modes[path] << 16
            z.writestr(info, payload[path], compress_type=zipfile.ZIP_DEFLATED)
    archive = buf.getvalue()
    require(len(archive) <= LIMIT, 'archive ceiling')
    manifest = dict(schema='uor/research-producer/1', base=base, candidate=candidate,
                    files=sorted(rows, key=lambda row: row['path']), archiveDigest=digest(archive),
                    archiveBytes=len(archive), claim='producer', acceptance=False)
    return (json.dumps(manifest, sort_keys=True) + '\n').encode('utf-8'), archive


def canonical_commit(git, base, tree):
    """Stable, unsigned transport object; it conveys no admission authority."""
    raw = (f'tree {tree}\nparent {base}\n'
           'author UORust proposal <proposal@uorust.invalid> 0 +0000\n'
           'committer UORust proposal <proposal@uorust.invalid> 0 +0000\n\n'
           'Ordinary generated-output proposal\n').encode('ascii')
    return git('hash-object', '-t', 'commit', '-w', '--stdin', data=raw).decode().strip()


def package_transport(repo, base, candidate, writer='ordinary'):
    """Package a reconstructible commit without modifying a branch or index."""
    # Validate the original commit before constructing its transport identity.
    package(repo, base, candidate, writer)
    if candidate == base:
        return package(repo, base, base, writer)

    def git(*args, data=None):
        return subprocess.check_output(
            ['git', '--no-replace-objects', '-C', str(repo), *args],
            input=data, timeout=30)

    tree = git('rev-parse', candidate + '^{tree}').decode().strip()
    if tree == git('rev-parse', base + '^{tree}').decode().strip():
        return package(repo, base, base, writer)
    return package(repo, base, canonical_commit(git, base, tree), writer)


def package_worktree(repo, base, writer='ordinary'):
    """Capture the entire non-ignored working tree against an exact base.

    Use a private index. Never hide an out-of-scope change by staging only
    the allowlist. Existing proposal validation checks the complete diff.
    """
    require(isinstance(base, str) and re.fullmatch(r'[0-9a-f]{40}', base),
            'exact base required')
    def git(*args, data=None, env=None):
        return subprocess.check_output(
            ['git', '--no-replace-objects', '-C', str(repo), *args],
            input=data, env=env, timeout=120)
    require(git('rev-parse', 'HEAD').decode().strip() == base, 'checkout base mismatch')
    require(not git('diff', '--cached', '--name-only', '-z'), 'pre-staged changes refused')
    with tempfile.TemporaryDirectory(prefix='uorust-producer-') as tmp:
        env = dict(os.environ, GIT_INDEX_FILE=str(Path(tmp) / 'index'))
        git('read-tree', base, env=env)
        git('add', '-A', '--', '.', env=env)
        tree = git('write-tree', env=env).decode().strip()
    if tree == git('rev-parse', base + '^{tree}').decode().strip():
        return package(repo, base, base, writer)
    return package(repo, base, canonical_commit(git, base, tree), writer)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('repo', type=Path)
    parser.add_argument('base')
    parser.add_argument('candidate')
    parser.add_argument('output', type=Path)
    parser.add_argument('--worktree', action='store_true',
                        help='capture the entire working tree at base; candidate must equal base')
    parser.add_argument('--writer', choices=('ordinary', 'core', 'std', 'crates', 'certified', 'release-bump', 'translator-pin', 'upstream', 'release-formula'), default='ordinary')
    parser.add_argument('--observation', type=Path, help='release-bump only: exact green run identity')
    parser.add_argument('--formula-evidence', type=Path, help='release-formula only: published asset binding')
    args = parser.parse_args()
    require((args.writer == 'release-formula') == (args.formula_evidence is not None), 'formula evidence required only for release-formula')
    require((args.writer == 'release-bump') == (args.observation is not None), 'release observation required only for release-bump')
    if args.worktree:
        require(args.base == args.candidate, 'worktree capture requires base identity')
        manifest, archive = package_worktree(args.repo, args.base, args.writer)
    else:
        manifest, archive = package_transport(args.repo, args.base, args.candidate, args.writer)
    if args.observation is not None:
        require(args.observation.stat().st_size <= 4096, 'release observation byte ceiling')
        m = json.loads(manifest)
        m['releaseObservation'] = observation_shape(json.loads(args.observation.read_bytes()))
        manifest = (json.dumps(m, sort_keys=True) + '\n').encode()
    if args.formula_evidence is not None:
        require(args.formula_evidence.stat().st_size <= 16384, 'formula evidence byte ceiling')
        m = json.loads(manifest)
        m['formulaEvidence'] = evidence_shape(json.loads(args.formula_evidence.read_bytes()))
        manifest = (json.dumps(m, sort_keys=True) + '\n').encode()
    require(len(manifest) <= 64 * 1024 and len(manifest) + len(archive) <= LIMIT - 4096,
            'provider envelope byte ceiling')
    args.output.mkdir(mode=0o700)
    (args.output / 'manifest.json').write_bytes(manifest)
    (args.output / 'payload.zip').write_bytes(archive)


if __name__ == '__main__':
    main()
