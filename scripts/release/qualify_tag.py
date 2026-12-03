#!/usr/bin/env python3
"""Refuse publishing a tag without successful native bootstrap on its exact SHA."""
import argparse
import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path
from urllib.parse import quote
from urllib.request import Request, urlopen

NATIVE = {"acceptance / ubuntu-24.04", "acceptance / ubuntu-24.04-arm"}
REPO = re.compile(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+\Z")
TAG = re.compile(r"v[0-9]+\.[0-9]+\.[0-9]+(?:[-+][A-Za-z0-9.+-]+)?\Z")
SHA = re.compile(r"[0-9a-f]{40}\Z")

class Refused(ValueError):
    pass

def select_receipt(data, get_jobs, repo, tag, sha):
    runs = data.get("workflow_runs") if isinstance(data, dict) else None
    if not isinstance(runs, list) or data.get("total_count") != len(runs):
        raise Refused("missing or paginated bootstrap run evidence")
    for run in runs:
        if not isinstance(run, dict):
            continue
        if (run.get("head_sha") != sha or
            run.get("path") != ".github/workflows/bootstrap.yml" or
            run.get("event") not in ("push", "workflow_dispatch") or
            run.get("head_branch") not in ("main", tag) or
            run.get("status") != "completed" or run.get("conclusion") != "success" or
            type(run.get("run_attempt")) is not int or run["run_attempt"] < 1 or
            not isinstance(run.get("repository"), dict) or
            run["repository"].get("full_name") != repo or
            type(run.get("id")) is not int or run["id"] < 1):
            continue
        try:
            jobs_data = get_jobs(run["id"], run["run_attempt"])
        except (ValueError, OSError):
            continue
        jobs = jobs_data.get("jobs") if isinstance(jobs_data, dict) else None
        if not isinstance(jobs, list) or jobs_data.get("total_count") != len(jobs):
            continue
        native = [j for j in jobs if isinstance(j, dict) and j.get("name") in NATIVE]
        if (len(native) == 2 and {j["name"] for j in native} == NATIVE and
            all(j.get("status") == "completed" and j.get("conclusion") == "success" and
                j.get("run_id") == run["id"] and j.get("head_sha") == sha for j in native)):
            return run["id"]
    raise Refused("no successful complete two-architecture bootstrap on exact tagged SHA")

def get_api(endpoint, token):
    req = Request("https://api.github.com/" + endpoint, headers={
        "Authorization": "Bearer " + token, "Accept": "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28"})
    with urlopen(req, timeout=20) as response:
        body = response.read(4_000_001)
    if len(body) > 4_000_000:
        raise Refused("receipt API response is oversized")
    obj = json.loads(body)
    if not isinstance(obj, dict):
        raise Refused("receipt API response is not an object")
    return obj

def require_main_ancestry(repo, sha, token):
    """Bind a release to a snapshot of the repository's main branch.

    A green tag bootstrap is not evidence that its source reached main.
    Read the branch (not a tag named main), then compare immutable commits.
    Missing or inconsistent provider evidence refuses publication.
    """
    root = "repos/" + repo
    ref = get_api(root + "/git/ref/heads/main", token)
    obj = ref.get("object") if isinstance(ref, dict) else None
    main = obj.get("sha") if isinstance(obj, dict) else None
    if (not isinstance(ref, dict) or ref.get("ref") != "refs/heads/main" or
        not isinstance(obj, dict) or obj.get("type") != "commit" or
        not isinstance(main, str) or not SHA.fullmatch(main)):
        raise Refused("missing or invalid main branch identity")
    if main == sha:
        return
    comparison = get_api(root + "/compare/" + sha + "..." + main + "?per_page=1", token)
    base = comparison.get("base_commit") if isinstance(comparison, dict) else None
    merge_base = comparison.get("merge_base_commit") if isinstance(comparison, dict) else None
    if (not isinstance(comparison, dict) or comparison.get("status") != "ahead" or
        type(comparison.get("behind_by")) is not int or comparison["behind_by"] != 0 or
        not isinstance(base, dict) or base.get("sha") != sha or
        not isinstance(merge_base, dict) or merge_base.get("sha") != sha):
        raise Refused("tagged commit is not established as an ancestor of main")

def require_current_tag(repo, tag, raw, head, token):
    """The provider must still hold the exact tag object checked out locally."""
    ref = get_api("repos/" + repo + "/git/ref/tags/" + quote(tag, safe=""), token)
    obj = ref.get("object") if isinstance(ref, dict) else None
    kind = "commit" if raw == head else "tag"
    if (not isinstance(ref, dict) or ref.get("ref") != "refs/tags/" + tag or
        not isinstance(obj, dict) or obj.get("type") != kind or obj.get("sha") != raw):
        raise Refused("remote release tag no longer matches the qualified tag object")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", required=True)
    parser.add_argument("--tag", required=True)
    parser.add_argument("--expected-tag-object",
                        help="Exact raw tag SHA captured by the qualification job")
    args = parser.parse_args()
    if not REPO.fullmatch(args.repo) or not TAG.fullmatch(args.tag):
        raise Refused("invalid tag or repository")
    head = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    raw = subprocess.check_output(["git", "rev-parse", "-q", "--verify",
                                   "refs/tags/" + args.tag], text=True).strip()
    if not SHA.fullmatch(raw):
        raise Refused("invalid local tag object identity")
    if args.expected_tag_object is not None and (
            not SHA.fullmatch(args.expected_tag_object) or raw != args.expected_tag_object):
        raise Refused("release tag object differs from initial qualification")
    tagged = subprocess.check_output(["git", "rev-parse", "-q", "--verify",
                                      raw + "^{commit}"], text=True).strip()
    version = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]["version"]
    if not SHA.fullmatch(head) or tagged != head or args.tag != "v" + version:
        raise Refused("tag, workspace version and checked-out source do not agree")
    token = os.environ.get("GH_TOKEN")
    if not token:
        raise Refused("missing actions:read credential")
    require_main_ancestry(args.repo, head, token)
    root = "repos/" + args.repo
    runs = get_api(root + "/actions/workflows/bootstrap.yml/runs?head_sha=" + head + "&per_page=100", token)
    receipt = select_receipt(runs, lambda run, attempt: get_api(root + "/actions/runs/" + str(run) +
                             "/attempts/" + str(attempt) + "/jobs?per_page=100", token), args.repo, args.tag, head)
    require_current_tag(args.repo, args.tag, raw, head, token)
    print("tag accepted at " + head + " by complete native bootstrap run #" + str(receipt))

if __name__ == "__main__":
    try:
        main()
    except (Refused, OSError, ValueError, subprocess.CalledProcessError, json.JSONDecodeError) as exc:
        print("release refused: " + str(exc), file=sys.stderr)
        sys.exit(1)
