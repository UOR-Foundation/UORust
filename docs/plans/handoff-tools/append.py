#!/usr/bin/env python3
"""Resolve append-only conflicts: result = ours + (theirs minus the merge base),
valid only when theirs == base + tail (pure append). Refuses otherwise.
usage: append.py BASE_REV OURS_REV THEIRS_REV FILE..."""
import subprocess, sys
base, ours, theirs, *files = sys.argv[1:]
def show(rev, f):
    return subprocess.run(['git', 'show', f'{rev}:{f}'], capture_output=True, check=True).stdout.decode()
bad = 0
for f in files:
    b, o, t = show(base, f), show(ours, f), show(theirs, f)
    if not t.startswith(b) or not o.startswith(b):
        # allow ours to have edits not at end; only theirs must be a pure append
        if not t.startswith(b):
            print(f'REFUSE {f}: theirs is not a pure append of the base'); bad = 1; continue
    tail = t[len(b):]
    sep = '' if o.endswith('\n\n') or not tail.strip() else '\n'
    open(f, 'w', encoding='utf-8').write(o + (sep if f.endswith('.toml') and not o.endswith('\n\n') else '') + tail)
    print(f'ok {f}: +{len(tail.splitlines())} lines')
sys.exit(bad)
