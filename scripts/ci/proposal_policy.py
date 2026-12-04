"""Trusted C47 writer-scope registry. No scope comes from a proposal manifest.

Ordinary keeps its exact explicit list; library scopes permit only existing
regular flat TOML module registers and their own ledger. The crates and
certified scopes permit their own regular generated file additions/deletions.
No executable, lock, workflow, arbitrary source or cross-writer output is allowed.
The producer and consumer each enforce the complete Git diff independently.
"""
import re
from proposal_release import PATHS as RELEASE_PATHS
from proposal_upstream import PATHS as UPSTREAM_PATHS

REPOSITORY = 'UOR-Foundation/UORust'
REPOSITORY_ID = 1454313193
WORKFLOWS = {
    'ordinary': (416277722, '.github/workflows/generate.yml'),
    'core': (416740776, '.github/workflows/core.yml'),
    'std': (416814443, '.github/workflows/std.yml'),
    'crates': (416814441, '.github/workflows/crates.yml'),
    'certified': (417301183, '.github/workflows/certified.yml'),
    'release-bump': (417310848, '.github/workflows/release-bump.yml'),
    'translator-pin': (416821346, '.github/workflows/translator-pin.yml'),
    'upstream': (416277725, '.github/workflows/upstream.yml'),
    # Resolve the new workflow's provider-assigned ID by exact path on the trusted host.
    'release-formula': (None, '.github/workflows/release-formula.yml'),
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
    if writer == 'crates':
        return (path == 'crates/uorust/ledger/crates.toml'
                or re.fullmatch(r'crates/uorust/crates/[A-Za-z][A-Za-z0-9_-]{0,63}/[a-z_][A-Za-z0-9_#]{0,127}\.toml', path)
                is not None)
    if writer == 'certified':
        return (path in ('crates/certified/Cargo.toml', 'crates/certified/manifest.toml',
                         'crates/certified/src/lib.rs', 'crates/uorust/src/certified.rs')
                or re.fullmatch(r'crates/certified/roots/uorust_certified_[a-zA-Z0-9_]+\.rs', path)
                is not None)
    if writer == 'release-bump':
        return path in RELEASE_PATHS
    if writer == 'translator-pin':
        return path == 'TRANSLATOR_REV'
    if writer == 'upstream':
        return path in UPSTREAM_PATHS
    if writer == 'release-formula':
        return path == 'Formula/uorust.rb'
    return False


def change_allowed(writer, path, old_mode, new_mode, status):
    if writer == 'release-bump' and path == 'install.sh':
        return (old_mode, new_mode, status) == ('100755', '100755', 'M')
    if (old_mode, new_mode, status) == ('100644', '100644', 'M'):
        return True
    return (((writer == 'crates' and path.startswith('crates/uorust/crates/'))
             or (writer == 'certified' and path.startswith('crates/certified/roots/')))
            and (old_mode, new_mode, status) in (
                ('000000', '100644', 'A'), ('100644', '000000', 'D')))


def max_rows(writer, ordinary_paths):
    if writer == 'ordinary':
        return len(ordinary_paths)
    if writer == 'release-bump':
        return len(RELEASE_PATHS)
    if writer in ('translator-pin', 'release-formula'):
        return 1
    if writer == 'upstream':
        return len(UPSTREAM_PATHS)
    if writer in ('core', 'std', 'crates', 'certified'):
        return 256
    raise ValueError('unknown writer scope')
