"""Read-only C47 provider evidence boundary; no credential or publication authority.

The trusted adapter must supply policy from its own protected configuration,
metadata from authenticated provider GETs, and the exact downloaded ZIP bytes.
Names and timestamps are consistency checks, not cryptographic attempt proof.
No acceptance receipt is produced; the adapter must establish actual producer
and attempt custody, re-read main and reserve replay identity before PR writes.
"""
import hashlib
import io
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from proposal_policy import artifact_name, scope_for_path
import zipfile

LIMIT = 16 * 1024 * 1024
MANIFEST_LIMIT = 64 * 1024


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def crates_job_custody(jobs, run_id, attempt, head, conclusion):
    """A failed census can supply a proposal only from a successful isolated
    preparation and signing job on the exact attempt. Never call it green."""
    require(isinstance(jobs, list) and 3 <= len(jobs) <= 4096, 'missing crates job evidence')
    names, ids = {}, set()
    for job in jobs:
        require(isinstance(job, dict) and type(job.get('id')) is int
                and job['id'] > 0 and job['id'] not in ids
                and isinstance(job.get('name'), str) and job['name'] not in names
                and job.get('run_id') == run_id and job.get('run_attempt') == attempt
                and job.get('head_sha') == head and job.get('status') == 'completed',
                'crates job identity mismatch')
        names[job['name']] = job.get('conclusion')
        ids.add(job['id'])
    for name in ('Prepare crates proposal', 'Sign crates proposal'):
        require(names.get(name) == 'success', 'crates preparation or signing failed')
    require(names.get('Report crates admission verdict') in ('success', 'failure'),
            'missing crates admission verdict')
    failures = {name for name, result in names.items() if result != 'success'}
    # Failed shards remain visible. A canceled, unknown or skipped unrelated
    # prerequisite never becomes proposal authority.
    for name in failures:
        require(names[name] == 'failure' and (name == 'Report crates admission verdict'
                or re.fullmatch(r'lift [A-Za-z][A-Za-z0-9_-]{0,63}@[0-9A-Za-z.+-]{1,64}', name)),
                'unapproved failed crates job')
    require((conclusion == 'failure') == bool(failures), 'crates conclusion disagrees with jobs')


def bind(policy, latest, attempt, artifact, archive, current_main, jobs=None):
    """Check provider-shaped evidence; return inert payload bytes and identity."""
    repo_id, repo, workflow_id, path = (policy[k] for k in
                                       ('repository_id', 'repository', 'workflow_id', 'path'))
    writer = scope_for_path(path)
    require(type(repo_id) is int and repo_id > 0 and type(workflow_id) is int and workflow_id > 0
            and repo == 'UOR-Foundation/UORust' and writer is not None,
            'unapproved producer policy')
    require(isinstance(current_main, str) and re.fullmatch(r'[0-9a-f]{40}', current_main),
            'invalid base identity')
    run_id, run_attempt = latest.get('id'), latest.get('run_attempt')
    require(type(run_id) is int and run_id > 0 and type(run_attempt) is int and run_attempt > 0,
            'invalid run identity')
    conclusion = latest.get('conclusion')
    allowed_conclusions = ('success', 'failure') if writer == 'crates' else ('success',)
    require(conclusion in allowed_conclusions, 'run or attempt conclusion')
    events = ('push', 'schedule', 'workflow_dispatch')
    if writer in ('release-bump', 'translator-pin', 'release-formula'):
        events += ('workflow_run',)
    for run in (latest, attempt):
        require(run.get('id') == run_id and run.get('run_attempt') == run_attempt
                and run.get('workflow_id') == workflow_id and run.get('path') == path
                and run.get('head_branch') == 'main' and run.get('head_sha') == current_main
                and run.get('event') in events
                and run.get('status') == 'completed' and run.get('conclusion') == conclusion,
                'run or attempt mismatch')
        for key in ('repository', 'head_repository'):
            identity = run.get(key) or {}
            require(identity.get('id') == repo_id and identity.get('full_name') == repo,
                    'repository identity mismatch')
    if writer == 'crates':
        crates_job_custody(jobs, run_id, run_attempt, current_main, conclusion)
    artifact_id = artifact.get('id')
    require(type(artifact_id) is int and artifact_id > 0 and artifact.get('expired') is False
            and artifact.get('name') == artifact_name(writer, run_id, run_attempt),
            'artifact identity mismatch')
    origin = artifact.get('workflow_run') or {}
    require(origin.get('id') == run_id and origin.get('repository_id') == repo_id
            and origin.get('head_repository_id') == repo_id and origin.get('head_branch') == 'main'
            and origin.get('head_sha') == current_main, 'artifact run mismatch')
    require(isinstance(archive, bytes) and len(archive) <= LIMIT
            and type(artifact.get('size_in_bytes')) is int and artifact['size_in_bytes'] == len(archive)
            and artifact.get('digest') == 'sha256:' + sha(archive), 'artifact bytes mismatch')
    with zipfile.ZipFile(io.BytesIO(archive)) as z:
        infos = z.infolist()
        require(sorted(i.filename for i in infos) == ['manifest.json', 'payload.zip'],
                'artifact inventory mismatch')
        out = {}
        for info in infos:
            limit = MANIFEST_LIMIT if info.filename == 'manifest.json' else LIMIT
            mode = info.external_attr >> 16
            require(not info.is_dir() and not info.flag_bits & 1
                    and (mode & 0o170000) in (0, 0o100000)
                    and info.compress_type in (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED)
                    and 0 < info.file_size <= limit, 'artifact entry refused')
            with z.open(info) as f:
                data = f.read(limit + 1)
            require(len(data) == info.file_size, 'artifact entry length mismatch')
            out[info.filename] = data
        require(sum(map(len, out.values())) <= LIMIT, 'artifact payload ceiling')
    return {'writer': writer, 'producer_conclusion': conclusion, 'repository_id': repo_id, 'run_id': run_id, 'attempt': run_attempt,
            'artifact_id': artifact_id, 'base': current_main, 'artifact_digest': sha(archive),
            'manifest_digest': sha(out['manifest.json']), 'acceptance': False}, out
