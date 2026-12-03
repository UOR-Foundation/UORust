"""Trusted C47 writer-scope registry. No scope comes from a proposal manifest.

Ordinary keeps its exact explicit list; library scopes permit only existing
regular flat TOML module registers and their own ledger. No new module,
deletion, executable, lock, workflow, source, or cross-writer output is allowed.
The producer and consumer each enforce the complete Git diff independently.
"""
import re

REPOSITORY = 'UOR-Foundation/UORust'
REPOSITORY_ID = 1454313193
WORKFLOWS = {
    'ordinary': (416277722, '.github/workflows/generate.yml'),
    'core': (416740776, '.github/workflows/core.yml'),
    'std': (416814443, '.github/workflows/std.yml'),
}


def policy(writer):
    workflow, path = WORKFLOWS[writer]
    return dict(repository=REPOSITORY, repository_id=REPOSITORY_ID,
                workflow_id=workflow, path=path)


def scope_for_path(path):
    return next((writer for writer, (_, p) in WORKFLOWS.items() if path == p), None)


def artifact_name(writer, run_id, attempt):
    if writer not in WORKFLOWS:
        raise ValueError('unknown writer scope')
    return f'{writer}-proposal-{run_id}-{attempt}'


def allows(writer, path, ordinary_paths):
    if writer == 'ordinary':
        return path in ordinary_paths
    if writer in ('core', 'std'):
        return (path == f'crates/uorust/ledger/{writer}.toml'
                or re.fullmatch(rf'crates/uorust/{writer}/[A-Za-z0-9_]+\.toml', path)
                is not None)
    return False


def max_rows(writer, ordinary_paths):
    if writer == 'ordinary':
        return len(ordinary_paths)
    if writer in ('core', 'std'):
        return 256
    raise ValueError('unknown writer scope')
