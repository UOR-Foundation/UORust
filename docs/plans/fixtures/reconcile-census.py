#!/usr/bin/env python3
"""Read-only E1 evidence: reconcile committed translation and embedding rows.

Run from a UORust checkout: python3 reconcile-census.py --repo . --ref <sha>
No SDK, network, working-tree reads, generated writes, or proof claims.
Requires Python 3.11+ and Git. Exit 1 for inconsistent inventory, 2 for errors.
"""
import argparse
import json
import re
import subprocess
import sys
import tomllib
from collections import Counter
from pathlib import Path

HEX = re.compile(r"[0-9a-f]{64}\Z")


def git(repo, *args):
    return subprocess.check_output(["git", "-C", str(repo), *args])


def count(value):
    if type(value) is not int or value < 0:
        raise ValueError(f"invalid count: {value!r}")
    return value


def measure(summary, modules):
    errors, missing, seen, blocked = [], [], set(), Counter()
    totals = Counter({k: 0 for k in ("bodies", "translated", "residue", "embedded", "evaluable", "blocked")})
    expected = summary["module"]
    for name in sorted(set(modules) - set(expected)):
        errors.append(f"unexpected register module: {name}")
    for name, spec in sorted(expected.items()):
        rows = modules.get(name)
        if rows is None:
            if count(spec["bodies"]) != 0:
                errors.append(f"missing nonempty module: {name}")
            rows = []
        if not isinstance(rows, list):
            raise ValueError(f"{name}: fn is not an array")
        local = Counter()
        for row in rows:
            k, path, status = row["kappa"], row["path"], row["status"]
            if not HEX.fullmatch(k) or not isinstance(path, str) or not path or status not in ("translated", "residue"):
                raise ValueError(f"{name}: invalid row identity/status")
            if k in seen:
                errors.append(f"duplicate kappa: {name}:{k}")
            seen.add(k)
            local["bodies"] += 1
            local[status] += 1
            has_stamp = "embedded" in row
            causes = row.get("blocked", [])
            if not isinstance(causes, list) or not all(isinstance(c, str) and c for c in causes) or len(set(causes)) != len(causes):
                raise ValueError(f"{name}:{k}: invalid blockers")
            if not has_stamp:
                if causes:
                    errors.append(f"blockers without embedding: {name}:{k}")
                missing.append({"module": name, "path": path, "kappa": k, "at": row.get("at"), "status": status, "cause": row.get("cause")})
                continue
            if not isinstance(row["embedded"], str) or not HEX.fullmatch(row["embedded"]):
                raise ValueError(f"{name}:{k}: invalid embedding digest")
            local["embedded"] += 1
            local["blocked" if causes else "evaluable"] += 1
            blocked.update(causes)
        for key in ("bodies", "translated", "residue"):
            if local[key] != count(spec[key]):
                errors.append(f"{name}.{key}: rows={local[key]} summary={spec[key]}")
        totals.update(local)
    for key in ("bodies", "translated", "residue"):
        if totals[key] != count(summary[key]):
            errors.append(f"{key}: rows={totals[key]} summary={summary[key]}")
    for key in ("bodies", "embedded", "evaluable", "blocked"):
        actual = totals["embedded" if key == "bodies" else key]
        declared = count(summary["embedding"][key])
        if actual != declared:
            errors.append(f"embedding.{key}: stamped rows={actual} summary={declared}")
    return {"totals": dict(totals), "without_embedding_stamp": missing,
            "blocker_incidences": dict(sorted(blocked.items())), "errors": errors}


def inventory(repo, rev, scope):
    root = f"crates/uorust/{scope}"
    files = git(repo, "ls-tree", "--name-only", "-z", f"{rev}:{root}").decode().split("\0")
    blobs = {}
    def read(name):
        obj = f"{rev}:{root}/{name}"
        blobs[name] = git(repo, "rev-parse", obj).decode().strip()
        return tomllib.loads(git(repo, "show", obj).decode("utf-8"))
    summary = read("frontier.toml")
    modules = {}
    for name in sorted(n for n in files if n.endswith(".toml") and n != "frontier.toml"):
        doc = read(name)
        if "fn" in doc or name[:-5] in summary["module"]:
            modules[name[:-5]] = doc.get("fn", [])
    return {"toolchain": summary["toolchain"], "instantiation": summary["instantiation"],
            "blobs": blobs, **measure(summary, modules)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--ref", required=True)
    args = parser.parse_args()
    try:
        rev = git(args.repo, "rev-parse", "--verify", "--end-of-options", args.ref + "^{commit}").decode().strip()
        scopes = {scope: inventory(args.repo, rev, scope) for scope in ("core", "std")}
        print(json.dumps({"commit": rev, "evidence": "committed register row reconciliation only", "scopes": scopes}, indent=2, sort_keys=True))
        return int(any(s["errors"] for s in scopes.values()))
    except (OSError, ValueError, KeyError, TypeError, subprocess.CalledProcessError) as exc:
        print(f"reconciliation failed: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
