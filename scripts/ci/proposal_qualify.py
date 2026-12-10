"""Read-only qualification identity for a base-bound local proposal.

The caller supplies an independently obtained manifest digest. Reconstruct
and validate the candidate in Git's object store without changing refs or
checking out producer code. The gate separately checks out the exact result.
This is not provider authentication or terminal acceptance.
"""
import argparse
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from proposal_policy import WORKFLOWS
from proposal_validation import validate, LIMIT, MANIFEST_LIMIT


def bounded(path, limit):
    with path.open('rb') as handle:
        data = handle.read(limit + 1)
    if len(data) > limit:
        raise ValueError('qualification input exceeds bound')
    return data


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('repo', type=Path)
    p.add_argument('base')
    p.add_argument('proposal', type=Path)
    p.add_argument('digest')
    p.add_argument('writer', choices=tuple(WORKFLOWS))
    args = p.parse_args()
    result = validate(args.repo, args.base,
                      bounded(args.proposal / 'manifest.json', MANIFEST_LIMIT),
                      bounded(args.proposal / 'payload.zip', LIMIT),
                      args.digest, writer=args.writer)
    print(json.dumps(result, sort_keys=True))


if __name__ == '__main__':
    main()
