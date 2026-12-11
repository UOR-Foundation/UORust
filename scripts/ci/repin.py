#!/usr/bin/env python3
"""Monitor the protected template re-pin proposal without modifying or merging it.

A green exact-head Bootstrap run is evidence for normal PR review, not
admission authority. Patch row removal must be reviewed in the proposal
with actual upstream release identity; an issue title is not authority.
"""
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
BRANCH = "automation/template-contract-update"


def _load_rows():
    """scripts/ci/upstream_rows.py, loaded by path (this script runs under -I)."""
    import importlib.util
    spec = importlib.util.spec_from_file_location(
        "upstream_rows", pathlib.Path(__file__).resolve().parent / "upstream_rows.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


ROWS = _load_rows()


def run(*args, check=True):
    return subprocess.run(args, check=check, capture_output=True, text=True).stdout.strip()


def gh_json(*args):
    return json.loads(run("gh", *args) or "null")


def resolved_rows(text, image, titles):
    """The ids of the [[patch]] rows whose re-pin issue names `image`."""
    ids = re.findall(r'^\[\[patch\]\]\nid = "([^"]+)"', text, re.M)
    return [i for i in ids if f"Re-pin {i} to {image}" in titles]


def drop_rows(text, ids):
    """upstream.toml without the [[patch]] blocks of `ids`."""
    for patch_id in ids:
        text = ROWS.without_patch(text, patch_id)
    return text


def main():
    prs = gh_json("pr", "list", "--head", BRANCH, "--state", "open",
                  "--json", "number,headRefOid,url")
    if not prs:
        print("repin: no open re-pin pull request")
        return
    pr = prs[0]
    run("git", "fetch", "-q", "origin", f"+refs/heads/{BRANCH}:refs/remotes/origin/{BRANCH}")
    lock = json.loads(run("git", "show", f"origin/{BRANCH}:prismpm.lock"))
    image = lock["sdk_image"]
    titles = {i["title"] for i in gh_json("issue", "list", "--state", "all", "--limit", "1000",
                                          "--json", "title")}
    table = run("git", "show", f"origin/{BRANCH}:upstream.toml")
    ids = resolved_rows(table + "\n", image, titles)
    if ids:
        print(f"repin: candidate rows {', '.join(ids)} require reviewed upstream custody in {pr['url']}")
    head = run("git", "rev-parse", f"origin/{BRANCH}")
    runs = gh_json("run", "list", "--workflow", "bootstrap.yml", "--branch", BRANCH,
                   "--commit", head, "--json", "status,conclusion,url", "--limit", "1")
    if not runs:
        # Re-pin changes alter execution policy as well as SDK inputs. A monitor
        # cannot authorize a native gate or bypass the normal admission route.
        print(f"repin: no bootstrap evidence on {head[:12]}; review admission for {pr['url']}")
        return
    verdict = runs[0]
    if verdict["status"] != "completed":
        print(f"repin: bootstrap on {head[:12]} is {verdict['status']}: {verdict['url']}")
        return
    if verdict["conclusion"] != "success":
        print(f"repin: bootstrap on {head[:12]} {verdict['conclusion']}; not merged: {verdict['url']}")
        return
    print(f"repin: bootstrap green at {head}; normal protected review required: {pr['url']}")


if __name__ == "__main__":
    sys.exit(main())
