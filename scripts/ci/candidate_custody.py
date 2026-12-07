"""Diagnostic candidate custody only; never publishes, admits, or changes the real index."""
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

EXACT = frozenset({
    'CONFORMANCE.md', 'README.md', 'frontier.toml', 'lift-verdicts.toml',
    'crates/uorust/assets/compiler-semantics.txt',
    'crates/uorust/tests/fixtures/mir-path/lift-verdicts.toml',
    'model/routes.toml', 'app/lexlean.lock',
    *('app/src/' + n + '.lex.tex' for n in (
        'Architecture', 'Design', 'Features', 'Security', 'Quality', 'Release',
        'Cadence', 'Users', 'Routes', 'Guide', 'System', 'Brand',
        'Foundation/Experience/V1/Model')),
})
FIXTURE = 'crates/uorust/tests/fixtures/thermostat-prism/'
LIMIT = 16 * 1024 * 1024


def capture(repo, base, out):
    def git(*args, env=None):
        return subprocess.check_output(['git', '--no-replace-objects', '-C', str(repo), *args], env=env, timeout=120)
    if not re.fullmatch(r'[0-9a-f]{40}', base) or git('rev-parse', 'HEAD').decode().strip() != base:
        raise ValueError('exact subject required')
    if git('diff', '--cached', '--name-only', '-z'):
        raise ValueError('real index already changed')
    out.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory() as tmp:
        env = dict(os.environ, GIT_INDEX_FILE=str(Path(tmp) / 'index'))
        git('read-tree', base, env=env)
        git('add', '-A', '--', '.', env=env)
        tree = git('write-tree', env=env).decode().strip()
    fields = git('diff-tree', '-r', '--raw', '--no-renames', '--no-commit-id', '--abbrev=40', '-z', base, tree).split(b'\0')
    if fields[-1] != b'' or len(fields) % 2 != 1:
        raise ValueError('malformed complete diff')
    rows, total, errors = [], 0, []
    for header, raw_path in zip(fields[0:-1:2], fields[1:-1:2]):
        path = raw_path.decode('ascii')
        old_mode, new_mode, old, new, status = header[1:].decode().split()
        if not header.startswith(b':') or status not in {'A', 'M', 'D'} or old_mode not in {'000000', '100644'} or new_mode not in {'000000', '100644'}:
            errors.append('unexpected change type/mode: ' + path)
        fixture_allowed = path.startswith(FIXTURE) and all(re.fullmatch(r'[A-Za-z0-9_.-]+', part) and part not in {'.', '..', '.git', '.env'} for part in path[len(FIXTURE):].split('/')) and (path.endswith(('.toml', '.json', '.lock', '.lex.tex', '.manifest', '.md')) or Path(path).name in {'.gitattributes', '.gitignore', 'lean-toolchain'})
        if path not in EXACT and not fixture_allowed:
            errors.append('outside candidate evidence scope: ' + path)
        rows.append(dict(path=path, status=status, oldMode=old_mode, newMode=new_mode, oldBlob=old, newBlob=new))
    report = dict(schema='uorust/candidate-custody/1', subject=base, tree=tree, acceptance=False, rows=rows, errors=errors)
    (out/'census.json').write_text(json.dumps(report, sort_keys=True, indent=2)+'\n')
    if errors or len(rows)>512:
        raise ValueError('complete diff rejected; census only')
    def sha(data): return hashlib.sha256(data).hexdigest()
    for row in rows:
        for side, mode, blob in [('old',row['oldMode'],row['oldBlob']), ('new',row['newMode'],row['newBlob'])]:
            if mode == '000000':
                row[side+'Sha256'] = None
                continue
            size=int(git('cat-file','-s',blob))
            total += size
            if total>LIMIT: raise ValueError('candidate evidence byte ceiling')
            data=git('cat-file','blob',blob)
            if len(data)!=size: raise ValueError('blob length mismatch')
            row[side+'Sha256']=sha(data)
            if side=='new':
                dst=out/'files'/row['path']; dst.parent.mkdir(parents=True,exist_ok=True); dst.write_bytes(data)
    patch=git('diff','--binary','--no-ext-diff','--no-renames',base,tree)
    if len(patch)>LIMIT: raise ValueError('patch byte ceiling')
    (out/'generated.patch').write_bytes(patch)
    report['patchSha256']=sha(patch)
    (out/'census.json').write_text(json.dumps(report,sort_keys=True,indent=2)+'\n')
    (out/'SHA256SUMS').write_text(''.join(f'{sha(p.read_bytes())}  {p.relative_to(out).as_posix()}\n' for p in sorted(out.rglob('*')) if p.is_file() and p.name!='SHA256SUMS'))
    return report

if __name__=='__main__':
    capture(Path(sys.argv[1]),sys.argv[2],Path(sys.argv[3]))
