"""Diagnostic-only resource-budget change; all theorem bytes stay fixed."""
import hashlib
import sys
import tomllib
from pathlib import Path, PurePosixPath

OLD = b'child_timeout_ms = 300000\n'
NEW = b'child_timeout_ms = 900000\n'


def need(ok, reason):
    if not ok:
        raise ValueError(reason)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def manifest(path):
    rows = {}
    for line in path.read_text().splitlines():
        digest, name = line.split('  ', 1)
        need(name.startswith('./'), 'unexpected input path')
        p = PurePosixPath(name[2:])
        need(not p.is_absolute() and '..' not in p.parts and p.parts and p.as_posix() == name[2:], 'unsafe input path')
        need(name not in rows and len(digest) == 64, 'invalid input manifest')
        rows[name] = digest
    need(len(rows) == 84 and './lexlean.toml' in rows and './lexlean.lock' in rows, 'unexpected trial roster')
    return rows


def snapshot(trial, rows):
    return {name: sha((trial / name[2:]).read_bytes()) for name in rows}


def prepare(trial, evidence):
    rows = manifest(evidence / 'trial-inputs.sha256')
    need(snapshot(trial, rows) == rows, 'original input mismatch')
    config = (trial / 'lexlean.toml').read_bytes()
    lock = (trial / 'lexlean.lock').read_bytes()
    need(config.count(OLD) == 1 and tomllib.loads(config.decode())['limits']['child_timeout_ms'] == 300000, 'unexpected old timeout')
    (evidence / 'original-lexlean.toml').write_bytes(config)
    (evidence / 'original-lexlean.lock').write_bytes(lock)
    (trial / 'lexlean.toml').write_bytes(config.replace(OLD, NEW))
    print('diagnostic config: only child_timeout_ms 300000 -> 900000; canonical config untouched')


def seal(trial, evidence):
    rows = manifest(evidence / 'trial-inputs.sha256')
    old_config = (evidence / 'original-lexlean.toml').read_bytes()
    old_lock = (evidence / 'original-lexlean.lock').read_bytes()
    need(sha(old_config) == rows['./lexlean.toml'] and sha(old_lock) == rows['./lexlean.lock'], 'original config or lock mismatch')
    config = (trial / 'lexlean.toml').read_bytes()
    lock = (trial / 'lexlean.lock').read_bytes()
    need(config == old_config.replace(OLD, NEW) and old_config.count(OLD) == 1, 'unexpected config delta')
    a = tomllib.loads(old_lock.decode())
    b = tomllib.loads(lock.decode())
    before = a.pop('project_config_sha256')
    after = b.pop('project_config_sha256')
    need(a == b and before != after and len(after) == 64, 'SDK lock changed beyond project config identity')
    actual = snapshot(trial, rows)
    changed = {name for name in rows if actual[name] != rows[name]}
    need(changed == {'./lexlean.toml', './lexlean.lock'}, 'unexpected input delta: '+repr(changed))
    (evidence / 'diagnostic-lexlean.toml').write_bytes(config)
    (evidence / 'diagnostic-lexlean.lock').write_bytes(lock)
    (evidence / 'diagnostic-inputs.sha256').write_text(''.join(f'{digest}  {name}\n' for name,digest in sorted(actual.items())))
    print('84 input identities checked; only config resource budget and SDK lock identity changed; no proof admission')


if __name__ == '__main__':
    if len(sys.argv) != 4 or sys.argv[1] not in ('prepare', 'seal'):
        raise SystemExit('usage: timeout-probe.py prepare|seal TRIAL EVIDENCE')
    {'prepare': prepare, 'seal': seal}[sys.argv[1]](*map(Path, sys.argv[2:]))
