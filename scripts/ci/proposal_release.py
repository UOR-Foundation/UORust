"""Release-bump is a separate authority, not ordinary generated output.

Validate exact cadence and version changes using Git object bytes; never
execute the candidate or let an observation grant publication authority.
"""
import hashlib
import re
import tomllib

REPO = 'UOR-Foundation/UORust'
REPO_ID = 1454313193
BOOTSTRAP_ID = 414984523
SHA = r'[0-9a-f]{40}'
HEX = r'[0-9a-f]{64}'
VERSION = r'[0-9]+\.[0-9]+\.[0-9]+'
TRANSLATOR = ('uorust::mir::', 'uorust::lift::', 'uorust::lex::')
MEMBERS = {'repo-model', 'repo-conformance', 'uorust', 'uorust-certified', 'xtask'}
PATHS = frozenset((
    'Cargo.toml', 'Cargo.lock', 'app/lakefile.toml', 'app/lexlean.lock',
    'app/src/System.lex.tex', 'README.md', 'install.sh', 'install.ps1',
    'model/cadence.toml', 'model/routes.toml', 'app/src/Routes.lex.tex',
    'app/src/Guide.lex.tex', 'app/src/Release.lex.tex', 'app/src/Cadence.lex.tex',
    'app/src/Architecture.lex.tex', 'app/src/Design.lex.tex',
    'app/src/Features.lex.tex', 'app/src/Security.lex.tex', 'app/src/Quality.lex.tex',
))


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def observation_shape(observation):
    require(isinstance(observation, dict) and set(observation) == {'run', 'attempt', 'head'}
            and all(type(observation[k]) is int and observation[k] > 0 for k in ('run', 'attempt'))
            and isinstance(observation['head'], str) and re.fullmatch(SHA, observation['head']),
            'invalid release observation')
    return observation


def check_green(observation, latest, exact):
    o = observation_shape(observation)
    for run in (latest, exact):
        require(run.get('id') == o['run'] and run.get('run_attempt') == o['attempt']
                and run.get('workflow_id') == BOOTSTRAP_ID
                and run.get('path') == '.github/workflows/bootstrap.yml'
                and run.get('head_branch') == 'main' and run.get('head_sha') == o['head']
                and run.get('status') == 'completed' and run.get('conclusion') == 'success'
                and run.get('event') in ('push', 'workflow_dispatch', 'schedule'),
                'release observation is not the exact green bootstrap attempt')
        for key in ('repository', 'head_repository'):
            identity = run.get(key) or {}
            require(identity.get('id') == REPO_ID and identity.get('full_name') == REPO,
                    'release observation repository mismatch')


def toml(data):
    return tomllib.loads(data.decode('utf-8'))


def release_row(last, core, own):
    previous = last['version']
    require(re.fullmatch(VERSION, previous), 'invalid previous release version')
    major, minor, patch = map(int, previous.split('.'))
    translated = core['translated']
    bodies = core['bodies']
    certified = sum(row['function'].startswith(TRANSLATOR) for row in own.get('lifted', []))
    require(type(translated) is int and type(bodies) is int and 0 <= translated <= bodies,
            'invalid release observation counts')
    if translated <= last['translated'] and certified <= last['certified']:
        return None
    version = '1.0.0' if translated == bodies and major == 0 else f'{major}.{minor + 1}.0'
    return dict(version=version, translated=max(last['translated'], translated),
                certified=max(last['certified'], certified), green=1,
                observed_translated=translated, observed_certified=certified, core_bodies=bodies)


def expected_append(row):
    return ('\n[[release]]\n' + ''.join(
        f'{key} = "{value}"\n' if key == 'version' else f'{key} = {value}\n'
        for key, value in row.items())).encode()


def version_edit(before, old, new, edits):
    for pattern, count in edits:
        needle = pattern.format(old).encode()
        require(before.count(needle) == count, 'unexpected version occurrence')
        before = before.replace(needle, pattern.format(new).encode())
    return before


def verify_release(read, base, candidate, observation):
    """read(revision, path) is a bounded, non-executing Git object reader."""
    o = observation_shape(observation)
    original = read(base, 'model/cadence.toml')
    previous = toml(original)['release'][-1]
    row = release_row(previous, toml(read(o['head'], 'crates/uorust/core/frontier.toml')),
                      toml(read(o['head'], 'frontier.toml')))
    old = previous['version']
    require(toml(read(base, 'Cargo.toml'))['workspace']['package']['version'] == old,
            'base cadence/version mismatch')
    if row is None:
        require(candidate == base, 'release without observed growth')
        return
    require(candidate != base, 'missing required release candidate')
    new = row['version']
    require(read(candidate, 'model/cadence.toml') == original + expected_append(row),
            'release history or cadence decision differs')
    edits = {
        'Cargo.toml': [('version = "{}"', 5)],
        'app/lakefile.toml': [('version = "{}"', 1)],
        'README.md': [('--tag v{} ', 1), ('such as `{}`', 1), ('download v{} ', 1)],
        'install.sh': [('e.g. {} ', 1)],
        'install.ps1': [('e.g. {} ', 1)],
        'app/src/System.lex.tex': [('version := "{}"', 2), ('productVersion := "{}"', 1)],
    }
    for path, rules in edits.items():
        expected = version_edit(read(base, path), old, new, rules)
        actual = read(candidate, path)
        if path == 'app/src/System.lex.tex':
            pattern = rb'applicationModelDigest := "sha256:([0-9a-f]{64})"'
            before, after = re.findall(pattern, expected), re.findall(pattern, actual)
            require(len(before) == len(after) == 2 and len(set(before)) == len(set(after)) == 1,
                    'invalid application model digest binding')
            expected = re.sub(pattern, b'applicationModelDigest := "sha256:' + after[0] + b'"', expected)
        require(expected == actual, 'non-version change in ' + path)
    # Cargo must not change dependencies, registry sources or checksums.
    old_lock, new_lock = toml(read(base, 'Cargo.lock')), toml(read(candidate, 'Cargo.lock'))
    members = set()
    for package in old_lock['package']:
        if package['name'] in MEMBERS and 'source' not in package:
            require(package['version'] == old and package['name'] not in members,
                    'unexpected internal lock package')
            members.add(package['name'])
            package['version'] = new
    require(members == MEMBERS and old_lock == new_lock, 'unrelated Cargo.lock change')
    # LexLean may refresh the project config and lakefile content identity,
    # but not compiler semantics, external packages or other workspace inputs.
    previous_lock = toml(read(base, 'app/lexlean.lock'))
    next_lock = toml(read(candidate, 'app/lexlean.lock'))
    digest = next_lock.get('project_config_sha256')
    require(isinstance(digest, str) and re.fullmatch(HEX, digest), 'invalid project config digest')
    previous_lock['project_config_sha256'] = digest
    lakefile = hashlib.sha256(read(candidate, 'app/lakefile.toml')).hexdigest()
    matches = [x for x in previous_lock['workspace_file'] if x['path'] == 'lakefile.toml']
    require(len(matches) == 1, 'missing lakefile lock identity')
    matches[0]['sha256'] = lakefile
    require(previous_lock == next_lock, 'unrelated LexLean lock change')


def main():
    import json
    import sys
    from pathlib import Path
    require(len(sys.argv) == 3, 'expected latest and exact Bootstrap metadata')
    latest, exact = (json.loads(Path(path).read_bytes()) for path in sys.argv[1:])
    observation = dict(run=latest.get('id'), attempt=latest.get('run_attempt'),
                       head=latest.get('head_sha'))
    check_green(observation, latest, exact)
    print(json.dumps(observation, sort_keys=True))


if __name__ == '__main__':
    main()
