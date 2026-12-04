"""C47 trusted-host delivery: validate, reserve, create a proposal PR, never merge.

Run from reviewed adapter code in a dedicated trusted Git store. The App
installation token must be minted by the protected host, not the producer.
The SQLite file must live on persistent, host-owned storage shared by all
invocations. An ambiguous write burns the reservation; reconcile manually.
"""
import argparse
import base64
import json
import os
from pathlib import Path
import re
import sqlite3
from contextlib import closing, contextmanager
import subprocess
import sys
import tempfile
import urllib.error
import urllib.parse
import urllib.request

sys.path.insert(0, str(Path(__file__).resolve().parent))
from proposal_custody import bind, LIMIT, require
from proposal_validation import validate
from proposal_policy import WORKFLOWS, policy as writer_policy
from proposal_release import check_green, observation_shape
from proposal_upstream import verify_upstream
from proposal_formula import verify_published

REPO = 'UOR-Foundation/UORust'
POLICY = dict(repository=REPO, repository_id=1454313193,
              workflow_id=416277722, path='.github/workflows/generate.yml')
API = 'https://api.github.com/repos/' + REPO
REMOTE = 'https://github.com/' + REPO + '.git'


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


CREDENTIALS = ('C47_READ_TOKEN', 'C47_APP_TOKEN', 'C47_RELEASE_PR_TOKEN', 'C47_PIN_PR_TOKEN', 'C47_UPSTREAM_PR_TOKEN', 'C47_FORMULA_PR_TOKEN',
               'GH_TOKEN', 'GITHUB_TOKEN', 'GH_ENTERPRISE_TOKEN',
               'GITHUB_ENTERPRISE_TOKEN')


def clean_env():
    return {k: v for k, v in os.environ.items()
            if k not in CREDENTIALS and not k.startswith('GIT_')}


@contextmanager
def isolated_environment():
    """Run local validation without credentials or inherited Git overrides.

    proposal_validation starts its local git subprocesses from os.environ; a
    token there would reach them, and an inherited GIT_DIR or GIT_INDEX_FILE
    would silently redirect validation to another store.
    """
    saved = {k: os.environ.pop(k) for k in list(os.environ)
             if k in CREDENTIALS or k.startswith('GIT_')}
    try:
        yield
    finally:
        os.environ.update(saved)


class Provider:
    def __init__(self, read_token, app_token, release_authority=False, pin_authority=False, upstream_authority=False, formula_authority=False):
        require(bool(read_token) and bool(app_token) and read_token != app_token,
                'separate protected credentials required')
        self.read_token, self.app_token = read_token, app_token
        require(sum((release_authority, pin_authority, upstream_authority, formula_authority)) <= 1, 'mixed PR authority')
        self.release_authority = release_authority
        self.pin_authority = pin_authority
        self.upstream_authority = upstream_authority
        self.formula_authority = formula_authority
        self.opener = urllib.request.build_opener(NoRedirect())

    def request(self, path, body=None, limit=2 * 1024 * 1024):
        require(path.startswith('/') and not path.startswith('//'), 'invalid API path')
        # Only the explicit pull creation endpoint can receive a write token.
        require(body is None or path == '/pulls', 'write endpoint refused')
        token = self.read_token if body is None else self.app_token
        req = urllib.request.Request(API + path,
                data=None if body is None else json.dumps(body).encode(),
                headers={'Authorization': 'Bearer ' + token,
                         'Accept': 'application/vnd.github+json',
                         'Content-Type': 'application/json',
                         'X-GitHub-Api-Version': '2022-11-28'})
        try:
            with self.opener.open(req, timeout=30) as response:
                data = response.read(limit + 1)
        except urllib.error.HTTPError as error:
            # Artifact API returns a short-lived signed storage URL. Never
            # forward the GitHub bearer token to that storage origin.
            if not (body is None and path.endswith('/zip') and error.code == 302):
                raise ValueError(f'provider HTTP {error.code}') from None
            url = error.headers.get('Location', '')
            parsed = urllib.parse.urlsplit(url)
            host = parsed.hostname or ''
            require(parsed.scheme == 'https' and parsed.port in (None, 443)
                    and not parsed.username and not parsed.password
                    and (host.endswith('.blob.core.windows.net')
                         or host.endswith('.actions.githubusercontent.com')),
                    'unapproved artifact storage origin')
            with self.opener.open(urllib.request.Request(url), timeout=30) as response:
                data = response.read(limit + 1)
        require(len(data) <= limit, 'provider byte ceiling')
        return data

    def get(self, path):
        return json.loads(self.request(path))

    def attempt_jobs(self, run_id, attempt):
        jobs, expected = [], None
        for page in range(1, 65):
            result = self.get(f'/actions/runs/{run_id}/attempts/{attempt}/jobs?per_page=100&page={page}')
            total, rows = result.get('total_count'), result.get('jobs')
            require(type(total) is int and 0 < total <= 4096 and isinstance(rows, list)
                    and len(rows) <= 100 and (expected is None or expected == total),
                    'invalid exact attempt job census')
            expected = total
            jobs.extend(rows)
            require(len(jobs) <= expected, 'job census overrun')
            if len(jobs) == expected:
                return jobs
            require(len(rows) == 100, 'incomplete exact attempt job census')
        raise ValueError('job census page ceiling')

    def main(self):
        result = self.get('/git/ref/heads/main')
        require(result.get('ref') == 'refs/heads/main'
                and result.get('object', {}).get('type') == 'commit', 'invalid main ref')
        sha = result['object']['sha']
        require(re.fullmatch(r'[0-9a-f]{40}', sha), 'invalid main SHA')
        return sha

    def git(self, repo, token, *args):
        auth = base64.b64encode(('x-access-token:' + token).encode()).decode('ascii')
        env = dict(clean_env(), GIT_TERMINAL_PROMPT='0', GIT_CONFIG_COUNT='4',
                   GIT_CONFIG_KEY_0='http.extraHeader',
                   GIT_CONFIG_VALUE_0='AUTHORIZATION: basic ' + auth,
                   GIT_CONFIG_KEY_1='credential.helper', GIT_CONFIG_VALUE_1='',
                   GIT_CONFIG_KEY_2='core.hooksPath', GIT_CONFIG_VALUE_2='/dev/null',
                   GIT_CONFIG_KEY_3='http.followRedirects', GIT_CONFIG_VALUE_3='false')
        subprocess.run(['git', '--no-replace-objects', '-C', str(repo), *args],
                       env=env, check=True, timeout=120, capture_output=True)

    def fetch_base(self, repo, base):
        self.git(repo, self.read_token, 'fetch', '--no-tags', '--no-write-fetch-head',
                 REMOTE, base)

    def verify(self, manifest, base, run_id, attempt, policy=POLICY):
        with tempfile.TemporaryDirectory(prefix='uorust-attestation-') as tmp:
            path = Path(tmp) / 'manifest.json'
            path.write_bytes(manifest)
            env = dict(clean_env(), GH_TOKEN=self.read_token, GH_HOST='github.com',
                       GH_CONFIG_DIR=tmp, GH_PROMPT_DISABLED='1')
            result = subprocess.run(
                ['gh', 'attestation', 'verify', str(path), '--repo', REPO,
                 '--signer-workflow', REPO + '/' + policy['path'],
                 '--signer-digest', base, '--source-digest', base,
                 '--source-ref', 'refs/heads/main', '--deny-self-hosted-runners',
                 '--format', 'json'], env=env, capture_output=True,
                timeout=120, check=True)
            verify_attempt(json.loads(result.stdout), run_id, attempt)

    def verify_release_observation(self, manifest):
        require(self.release_authority, 'separate release proposal authority required')
        observation = observation_shape(json.loads(manifest)['releaseObservation'])
        run, attempt = observation['run'], observation['attempt']
        check_green(observation, self.get(f'/actions/runs/{run}'),
                    self.get(f'/actions/runs/{run}/attempts/{attempt}'))

    def verify_upstream_frame(self, evidence):
        require(self.upstream_authority, 'separate upstream PR authority required')
        def get(path):
            request = urllib.request.Request('https://api.github.com/repos/UOR-Foundation/template' + path,
                        headers={'Authorization': 'Bearer ' + self.read_token,
                                 'Accept': 'application/vnd.github+json',
                                 'X-GitHub-Api-Version': '2022-11-28'})
            with self.opener.open(request, timeout=30) as response:
                body = response.read(2 * 1024 * 1024 + 1)
            require(len(body) <= 2 * 1024 * 1024, 'upstream metadata byte ceiling')
            return json.loads(body)
        def read_lock(commit):
            row = get('/contents/frame.lock?ref=' + commit)
            require(row.get('type') == 'file' and row.get('path') == 'frame.lock'
                    and row.get('encoding') == 'base64' and type(row.get('size')) is int
                    and 0 < row['size'] <= 65536, 'upstream frame lock refused')
            data = base64.b64decode(row['content'].replace('\n', ''), validate=True)
            require(len(data) == row['size'], 'upstream frame lock size mismatch')
            return data
        verify_upstream(evidence, get, read_lock)

    def verify_release_formula(self, evidence):
        require(self.formula_authority, 'separate formula PR authority required')
        verify_published(evidence, self.get)

    def publish(self, repo, base, candidate, branch, identity=None):
        require(re.fullmatch(r'generated/c47-[0-9a-f]{40}', branch)
                and branch == 'generated/c47-' + candidate, 'invalid proposal branch')
        identity = identity or dict(writer='ordinary', producer_conclusion='success')
        writer = identity['writer']
        conclusion = identity['producer_conclusion']
        require((writer == 'release-bump') == getattr(self, 'release_authority', False),
                'wrong PR authority for writer')
        require((writer == 'translator-pin') == getattr(self, 'pin_authority', False),
                'wrong translator pin PR authority')
        require((writer == 'upstream') == getattr(self, 'upstream_authority', False),
                'wrong upstream PR authority')
        require((writer == 'release-formula') == getattr(self, 'formula_authority', False),
                'wrong formula PR authority')
        require(writer in WORKFLOWS and conclusion in ('success', 'failure')
                and (writer == 'crates' or conclusion == 'success'), 'invalid publication identity')
        require(self.main() == base, 'main moved before branch write')
        ref = 'refs/heads/' + branch
        # The empty lease means the ref must not exist. Never update a ref.
        self.git(repo, self.app_token, 'push', '--force-with-lease=' + ref + ':',
                 REMOTE, candidate + ':' + ref)
        require(self.main() == base, 'main moved before PR creation')
        result = json.loads(self.request('/pulls', dict(
            title=f'C47 {writer} generated-output proposal', head=branch, base='main',
            body=f'C47 {writer} proposal; requires normal protected admission.\n'
                 f'Producer conclusion: {conclusion}. This is not acceptance.\n'
                 f'Run: {identity.get("run_id")} attempt: {identity.get("attempt")}\n'
                 f'Artifact: {identity.get("artifact_id")}\n'
                 f'Base: {base}\nCandidate: {candidate}\n')))
        number = result.get('number')
        require(type(number) is int and number > 0, 'PR identity missing')
        pr = self.get(f'/pulls/{number}')
        require(pr.get('state') == 'open' and pr.get('head', {}).get('sha') == candidate
                and pr['head'].get('ref') == branch
                and pr['head'].get('repo', {}).get('id') == POLICY['repository_id']
                and pr.get('base', {}).get('ref') == 'main'
                and pr['base'].get('repo', {}).get('id') == POLICY['repository_id']
                and pr['base'].get('sha') == base and self.main() == base,
                'PR readback or current base mismatch')
        return number


def verify_attempt(verified, run_id, attempt):
    # Only the verified certificate fields, not the user-controllable SLSA
    # predicate, establish run/attempt identity.
    uri = f'https://github.com/{REPO}/actions/runs/{run_id}/attempts/{attempt}'
    require(isinstance(verified, list) and any(
        str(cert.get('sourceRepositoryIdentifier')) == str(POLICY['repository_id'])
        and cert.get('runInvocationURI') == uri
        for cert in (row['verificationResult']['signature']['certificate']
                     for row in verified)), 'no signed exact-attempt identity')


class Replay:
    def __init__(self, path):
        # Caller supplies an existing protected directory, not runner temp.
        self.path = Path(path)
        require(self.path.parent.is_dir() and not self.path.is_symlink(),
                'persistent replay directory and regular database required')
        if os.name == 'posix':
            require(self.path.parent.stat().st_uid == os.geteuid()
                    and self.path.parent.stat().st_mode & 0o077 == 0,
                    'replay directory must be private to the adapter owner')
        with closing(sqlite3.connect(self.path)) as db, db:
            db.execute('''CREATE TABLE IF NOT EXISTS proposals (
                run_id INTEGER NOT NULL, attempt INTEGER NOT NULL,
                artifact INTEGER NOT NULL UNIQUE, base TEXT NOT NULL,
                candidate TEXT NOT NULL, digest TEXT NOT NULL,
                pr INTEGER, PRIMARY KEY (run_id, attempt), UNIQUE (base, candidate))''')

    def reserve(self, identity, proposal):
        try:
            with closing(sqlite3.connect(self.path)) as db, db:
                db.execute('INSERT INTO proposals VALUES (?, ?, ?, ?, ?, ?, NULL)',
                           (identity['run_id'], identity['attempt'], identity['artifact_id'],
                            proposal['base'], proposal['candidate'], identity['manifest_digest']))
        except sqlite3.IntegrityError:
            raise ValueError('replay or unresolved reservation') from None

    def record(self, identity, number):
        with closing(sqlite3.connect(self.path)) as db, db:
            cursor = db.execute('UPDATE proposals SET pr=? WHERE run_id=? AND attempt=? AND pr IS NULL',
                                (number, identity['run_id'], identity['attempt']))
            require(cursor.rowcount == 1, 'reservation missing or already completed')


def deliver(provider, replay, repo, run_id, attempt, artifact_id, writer='ordinary'):
    policy = writer_policy(writer)
    if writer == 'release-formula':
        row = provider.get('/actions/workflows/release-formula.yml')
        require(row.get('path') == policy['path'] and row.get('state') == 'active'
                and type(row.get('id')) is int and row['id'] > 0, 'unregistered formula workflow')
        policy['workflow_id'] = row['id']
    for n in (run_id, attempt, artifact_id):
        require(type(n) is int and n > 0, 'invalid provider ID')
    base = provider.main()
    latest = provider.get(f'/actions/runs/{run_id}')
    exact = provider.get(f'/actions/runs/{run_id}/attempts/{attempt}')
    artifact = provider.get(f'/actions/artifacts/{artifact_id}')
    require(latest.get('id') == run_id and latest.get('run_attempt') == attempt
            and artifact.get('id') == artifact_id
            and type(artifact.get('size_in_bytes')) is int
            and 0 < artifact['size_in_bytes'] <= LIMIT, 'requested identity or size mismatch')
    archive = provider.request(f'/actions/artifacts/{artifact_id}/zip', limit=LIMIT)
    jobs = provider.attempt_jobs(run_id, attempt) if writer == 'crates' else None
    identity, files = bind(policy, latest, exact, artifact, archive, base, jobs=jobs)
    if writer == 'ordinary':
        provider.verify(files['manifest.json'], base, run_id, attempt)
    else:
        provider.verify(files['manifest.json'], base, run_id, attempt, policy=policy)
    if writer == 'release-bump':
        provider.verify_release_observation(files['manifest.json'])
    provider.fetch_base(repo, base)
    with isolated_environment():
        proposal = validate(repo, base, files['manifest.json'], files['payload.zip'],
                            identity['manifest_digest'], writer=writer)
    require(provider.main() == base, 'main moved during validation')
    require(provider.get(f'/actions/runs/{run_id}').get('run_attempt') == attempt,
            'producer attempt superseded')
    proposal = dict(proposal, writer=writer, producer_conclusion=identity['producer_conclusion'])
    if writer == 'release-formula':
        provider.verify_release_formula(proposal['formulaEvidence'])
    if proposal['outcome'] == 'NO_CHANGE':
        return dict(proposal, delivery='NO_CHANGE')
    if writer == 'release-bump':
        provider.verify_release_observation(files['manifest.json'])
    if writer == 'upstream':
        provider.verify_upstream_frame(proposal['upstreamFrame'])
    replay.reserve(identity, proposal)
    number = provider.publish(repo, base, proposal['candidate'],
                              'generated/c47-' + proposal['candidate'], identity=identity)
    replay.record(identity, number)
    return dict(proposal, delivery='PR_CREATED', pr=number)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('repo', type=Path)
    p.add_argument('state_db', type=Path)
    for arg in ('run_id', 'attempt', 'artifact_id'):
        p.add_argument(arg, type=int)
    p.add_argument('--writer', choices=tuple(WORKFLOWS), default='ordinary')
    args = p.parse_args()
    release = args.writer == 'release-bump'
    pin = args.writer == 'translator-pin'
    upstream = args.writer == 'upstream'
    formula = args.writer == 'release-formula'
    key = {'release-bump': 'C47_RELEASE_PR_TOKEN',
           'translator-pin': 'C47_PIN_PR_TOKEN', 'upstream': 'C47_UPSTREAM_PR_TOKEN',
           'release-formula': 'C47_FORMULA_PR_TOKEN'}.get(args.writer, 'C47_APP_TOKEN')
    token = os.environ[key]
    require(all(token != os.environ.get(other) for other in
                ('C47_APP_TOKEN', 'C47_RELEASE_PR_TOKEN', 'C47_PIN_PR_TOKEN', 'C47_UPSTREAM_PR_TOKEN', 'C47_FORMULA_PR_TOKEN')
                if other != key), 'PR authority credentials must differ')
    provider = Provider(os.environ['C47_READ_TOKEN'], token,
                        release_authority=release, pin_authority=pin, upstream_authority=upstream, formula_authority=formula)
    print(json.dumps(deliver(provider, Replay(args.state_db), args.repo,
                             args.run_id, args.attempt, args.artifact_id, writer=args.writer), sort_keys=True))


if __name__ == '__main__':
    main()
