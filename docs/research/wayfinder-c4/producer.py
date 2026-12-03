"""Research producer for #47: package committed output, never publish it."""
import hashlib
import io
import json
import re
import subprocess
import zipfile
from pathlib import Path
import sys

PATHS = frozenset((
    'frontier.toml', 'lift-verdicts.toml', 'CONFORMANCE.md',
    'crates/uorust/tests/fixtures/mir-path/lift-verdicts.toml',
    'app/src/Architecture.lex.tex', 'app/src/Design.lex.tex',
    'app/src/Features.lex.tex', 'app/src/Security.lex.tex',
    'app/src/Quality.lex.tex', 'app/src/Release.lex.tex',
    'app/src/Cadence.lex.tex', 'app/src/Brand.lex.tex',
    'app/src/Users.lex.tex', 'app/src/Foundation/Experience/V1/Model.lex.tex',
))
LIMIT = 16 * 1024 * 1024


def require(ok, message):
    if not ok:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def package(repo, base, candidate):
    def git(*args):
        return subprocess.check_output(['git', '--no-replace-objects', '-C', str(repo), *args], timeout=30)

    for oid in (base, candidate):
        require(re.fullmatch(r'[0-9a-f]{40}', oid), 'exact commit required')
        require(git('cat-file', '-t', oid) == b'commit\n', 'not a commit')
    if base != candidate:
        parents = git('rev-list', '--parents', '-n', '1', candidate).decode().split()
        require(parents == [candidate, base], 'candidate is not direct single-parent child')
    raw = git('diff-tree', '--no-commit-id', '--no-renames', '-r', '--raw', '-z', '--abbrev=40', base, candidate)
    fields = raw.split(b'\0')
    require(fields[-1] == b'' and len(fields) % 2 == 1, 'invalid diff')
    rows, payload, total = [], {}, 0
    for header, path_bytes in zip(fields[0:-1:2], fields[1:-1:2]):
        path = path_bytes.decode('ascii')
        require(path in PATHS and path not in payload, 'path outside exact allowlist')
        old_mode, mode, old, new, status = header[1:].decode('ascii').split()
        require(header.startswith(b':') and old_mode == mode == '100644' and status == 'M', 'only existing regular file modifications allowed')
        size = int(git('cat-file', '-s', new))
        old_size = int(git('cat-file', '-s', old))
        total += size + old_size
        require(total <= LIMIT, 'byte ceiling')
        before, after = git('cat-file', 'blob', old), git('cat-file', 'blob', new)
        require(len(before) == old_size and len(after) == size, 'size mismatch')
        payload[path] = after
        rows.append(dict(path=path, old=digest(before), next=digest(after), oldMode=old_mode, newMode=mode, bytes=size))
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, 'w') as z:
        for path in sorted(payload):
            info = zipfile.ZipInfo(path, (1980, 1, 1, 0, 0, 0))
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            z.writestr(info, payload[path], compress_type=zipfile.ZIP_DEFLATED)
    archive = buf.getvalue()
    require(len(archive) <= LIMIT, 'archive ceiling')
    return dict(schema='uor/research-producer/1', base=base, candidate=candidate,
                files=sorted(rows, key=lambda row: row['path']), archiveDigest=digest(archive),
                archiveBytes=len(archive), claim='producer', acceptance=False), archive


if __name__ == '__main__':
    if len(sys.argv) != 5:
        sys.exit('usage: producer.py REPO BASE CANDIDATE NEW_OUTPUT_DIRECTORY')
    repo, base, candidate, output = sys.argv[1:]
    dest = Path(output).resolve()
    require(not dest.is_relative_to(Path(repo).resolve()), 'output must be outside checkout')
    manifest, archive = package(repo, base, candidate)
    dest.mkdir(mode=0o700)
    (dest / 'payload.zip').write_bytes(archive)
    (dest / 'manifest.json').write_text(json.dumps(manifest, sort_keys=True) + '\n', encoding='utf-8')
