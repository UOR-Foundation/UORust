"""C47 frame proposal: exact existing frame inventory and upstream fix custody."""
import hashlib
import json
import re
import tomllib
from upstream_rows import without_patch

TEMPLATE = 'UOR-Foundation/template'
FRAME_PATHS = frozenset((
    'bootstrap/frame-sync.mjs', 'bootstrap/icons.py', 'bootstrap/og.py',
    'bootstrap/page.mjs', 'bootstrap/precache.mjs', 'bootstrap/register.mjs',
    'bootstrap/screens.mjs', 'lighthouserc.json', 'site/acceptance-result.mjs',
    'site/app.mjs', 'site/guest-worker.mjs', 'site/page.template.html',
    'site/prism-page.css', 'site/spec.css', 'site/spec.mjs', 'site/sw.js',
    'site/theme.js',
))
PATHS = FRAME_PATHS | {'frame.lock', 'upstream.toml'}


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def sha(value):
    return isinstance(value, str) and re.fullmatch(r'[0-9a-f]{40}', value)


def inventory(lock):
    require(isinstance(lock, dict) and lock.get('spec') == 'prism/frame-lock/1',
            'wrong frame lock format')
    rows = lock.get('files')
    require(isinstance(rows, list) and len(rows) == len(FRAME_PATHS),
            'frame inventory change needs separate review')
    found = {}
    for row in rows:
        require(isinstance(row, dict) and set(row) == {'path', 'sha256'}
                and row['path'] in FRAME_PATHS and row['path'] not in found
                and re.fullmatch(r'[0-9a-f]{64}', row['sha256']),
                'invalid frame inventory')
        found[row['path']] = row['sha256']
    require(set(found) == FRAME_PATHS, 'frame inventory mismatch')
    return found


def verify_frame(read, base, candidate):
    """No candidate execution. Only one authorized frame patch can be retired."""
    old = json.loads(read(base, 'frame.lock'))
    lock = json.loads(read(candidate, 'frame.lock'))
    inventory(old)
    hashes = inventory(lock)
    require(set(lock) == {'spec', 'source', 'files'}, 'invalid downstream frame lock')
    source = lock['source']
    commit = source.get('commit')
    require(sha(commit) and source == dict(repository=TEMPLATE, commit=commit,
            raw=f'https://raw.githubusercontent.com/{TEMPLATE}/{commit}/'),
            'untrusted frame origin')
    for path, digest in hashes.items():
        require(hashlib.sha256(read(candidate, path)).hexdigest() == digest,
                'frame bytes differ: ' + path)
    before = read(base, 'upstream.toml').decode()
    after = read(candidate, 'upstream.toml').decode()
    matches = [row for row in tomllib.loads(before).get('patch', [])
               if row.get('repin') == 'frame' and row.get('repository') == TEMPLATE
               and row.get('release') == {'kind': 'branch'}
               and without_patch(before, row['id']) == after]
    require(len(matches) == 1 and old.get('source', {}).get('commit') != commit,
            'frame must retire exactly one eligible patch and advance the pin')
    row = matches[0]
    fix, pull = row.get('fix'), row.get('pull')
    require((fix is None or sha(fix)) and type(pull) is int and pull > 0,
            'invalid upstream fix identity')
    return dict(commit=commit, patch=row['id'], fix=fix, pull=pull, hashes=hashes)


def verify_upstream(evidence, get, read_lock):
    """Independent authenticated provider metadata and upstream lock bytes."""
    commit, fix, pull = evidence['commit'], evidence['fix'], evidence['pull']
    pr = get(f'/pulls/{pull}')
    require(pr.get('number') == pull and pr.get('merged') is True
            and sha(pr.get('merge_commit_sha'))
            and (pr.get('base', {}).get('repo') or {}).get('full_name') == TEMPLATE,
            'upstream fix is not merged in the trusted template')
    merged = pr['merge_commit_sha']
    if fix is None:
        fix = merged
    else:
        require(fix == merged or get(f'/compare/{merged}...{fix}').get('status') in ('ahead', 'identical'),
                'fixed commit does not carry merged patch')
    require(get(f'/compare/{fix}...{commit}').get('status') in ('ahead', 'identical'),
            'template commit does not carry fix')
    repo = get('')
    default = repo.get('default_branch')
    require(repo.get('full_name') == TEMPLATE and isinstance(default, str)
            and re.fullmatch(r'[A-Za-z0-9_-]+', default), 'invalid template default branch')
    ref = get('/git/ref/heads/' + default)
    head = ref.get('object', {}).get('sha')
    require(ref.get('ref') == 'refs/heads/' + default and ref['object'].get('type') == 'commit'
            and sha(head) and get(f'/compare/{commit}...{head}').get('status') in ('ahead', 'identical'),
            'template commit is not on default branch')
    upstream = json.loads(read_lock(commit))
    require(set(upstream) == {'spec', 'files'} and inventory(upstream) == evidence['hashes'],
            'proposal frame differs from exact upstream lock')
