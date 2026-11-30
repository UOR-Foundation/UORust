#!/usr/bin/env python3
"""Read-only HL-01 evidence and original snapshot preflight (Python 3.11+)."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import stat

INVENTORY = '7cdb4b55d1469cacebca243a845a1caeb701be29'
RECEIPT = '664a8b92dc5d3d6258c3452526925c0cbcd4b14f'
SUMMARY = 'bded9fc909e6e2722879aa2d28dd04fae2eddfe9'
NAMES = [f'{root}_{i}' for root, n in [('boot_print_at_std', 160), ('boot_print_semantic_module_std', 48)] for i in range(n)]
RECEIPTS = {f'outputs-{variant}-r{i}.json' for variant in ('base','debugnone','group4','group16','group64') for i in range(1,4)}


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def unique_pairs(pairs):
    result = {}
    for k, v in pairs:
        require(k not in result, 'duplicate JSON key')
        result[k] = v
    return result


def sha(data):
    return hashlib.sha256(data).hexdigest()


def blob(data):
    return hashlib.sha1(f'blob {len(data)}\0'.encode() + data, usedforsecurity=False).hexdigest()


def read_file(root, relative):
    parts = relative.split('/')
    require(all(re.fullmatch(r'[A-Za-z0-9_.-]+', p) and p not in ('.','..') for p in parts), 'invalid path')
    path = root
    require(root.is_dir() and not root.is_symlink(), 'invalid root')
    for i, p in enumerate(parts):
        path = path / p
        mode = path.lstat().st_mode
        require(stat.S_ISREG(mode) if i == len(parts)-1 else stat.S_ISDIR(mode), f'nonregular path: {relative}')
    require(path.stat().st_size <= 64*1024*1024, 'file too large for preflight')
    return path.read_bytes()


def pinned_json(root, name, expected):
    data = read_file(root, name)
    require(blob(data) == expected, f'Git blob mismatch: {name}')
    return json.loads(data, object_pairs_hook=unique_pairs), data


def analyze(inv, receipts):
    rows = inv['subset']['inventory']
    require([r['chunk'] for r in rows] == NAMES, 'unexpected chunk inventory')
    require(inv['subset']['chunks'] == len(rows), 'wrong declared count')
    require(set(receipts) == RECEIPTS and set(inv['outputs']) == RECEIPTS, 'incomplete receipt inventory')
    base = receipts['outputs-base-r1.json']
    for name, r in receipts.items():
        require(set(r) == set(NAMES), f'missing or foreign chunk: {name}')
        for n in NAMES:
            require(type(r[n]['exit']) is int and r[n]['exit'] == 0 and re.fullmatch('[0-9a-f]{64}', r[n]['stdout_sha256']) and r[n] == base[n], f'output mismatch: {name}/{n}')
    groups = {}
    for r in rows:
        for field in ('main_rs_sha256','cargo_toml_sha256'):
            require(re.fullmatch('[0-9a-f]{64}', r[field]), 'malformed source/manifest hash')
        groups.setdefault(r['main_rs_sha256'], []).append(r)
    duplicates = []
    for h, members in groups.items():
        if len(members) > 1:
            names = [r['chunk'] for r in members]
            duplicates.append({'source':h, 'chunks':names, 'distinct_manifests':len({r['cargo_toml_sha256'] for r in members}), 'distinct_outputs':len({base[n]['stdout_sha256'] for n in names})})
    return {'chunks':len(rows), 'historical_comparisons':len(rows)*len(receipts), 'unique_sources':len(groups), 'unique_source_manifest_pairs':len({(r['main_rs_sha256'],r['cargo_toml_sha256']) for r in rows}), 'duplicates':duplicates, 'reuse_authority':False}


def verify_snapshot(root, inv):
    expected = dict(inv['snapshot']['package_files_sha256'])
    expected.update({'Cargo.toml':inv['snapshot']['workspace_cargo_toml_sha256'], 'Cargo.lock':inv['snapshot']['cargo_lock_sha256']})
    for r in inv['subset']['inventory']:
        prefix = f"h/run_{r['chunk']}"
        expected[prefix+'/Cargo.toml'] = r['cargo_toml_sha256']
        expected[prefix+'/src/main.rs'] = r['main_rs_sha256']
    for name, digest in expected.items():
        require(sha(read_file(root,name)) == digest, f'snapshot mismatch: {name}')
    return {'listed_files_verified':len(expected), 'complete_compiler_input_closure':False, 'native_execution_authorized':False}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('experiments', type=Path)
    p.add_argument('--snapshot', type=Path)
    a = p.parse_args()
    inv, _ = pinned_json(a.experiments,'inventory.json',INVENTORY)
    summary, _ = pinned_json(a.experiments,'summary.json',SUMMARY)
    receipts = {}
    for name in sorted(RECEIPTS):
        receipts[name], raw = pinned_json(a.experiments,name,RECEIPT)
        require(sha(raw) == inv['outputs'][name], f'receipt SHA256 mismatch: {name}')
    result = analyze(inv, receipts)
    result['historical_variants'] = {k:{'build_wall_s':v['build_wall_s'],'peak_rustc_rss_mib':v['peak_rustc_rss_mib']} for k,v in summary.items() if not k.startswith('_')}
    result['snapshot'] = verify_snapshot(a.snapshot,inv) if a.snapshot else 'NOT_PROVIDED'
    print(json.dumps(result,indent=2,sort_keys=True))


if __name__ == '__main__':
    main()
