"""Deliver an automated producer's outputs as one bot pull request (C4, CI-04).

A producer's writers run without credentials and leave their outputs in the
checkout of the commit they ran on. `manifest` commits them, deterministically,
as one commit on that base, and writes a git bundle of it beside a manifest of
every changed path. A separate delivery job, which runs only the code of the
trusted checkout and holds the short-lived delivery credential, then `verify`s
the bundle against the manifest, the policy (model/delivery.toml) and its own
identity, and `deliver`s it: it pushes the commit to `delivery/<producer>` and
opens or updates that branch's one pull request. It never merges: the pull
request is accepted as any other is, by the exact-head `just vv` and the
review the repository requires.

    deliver.py manifest PRODUCER OUT_DIR
    deliver.py verify POLICY MANIFEST BUNDLE --base SHA --producer ID --repository OWNER/NAME --run RUN_ID
    deliver.py plan MANIFEST STATE
    deliver.py deliver POLICY MANIFEST BUNDLE --base SHA --producer ID --repository OWNER/NAME --run RUN_ID
    deliver.py fixed-point PRODUCER

`verify` refuses, with the modeled DELIVERY_REFUSED
(model/ci-delivery-diagnostics.toml): a manifest that is not exactly this
schema; a producer, base, repository or run that is not the delivery job's
own; a bundle that is not exactly one commit, child of that base, whose tree
and every changed path, status, mode and blob are the manifest's; and a path
outside the producer's `writes`, under `forbidden`, unsafe, a link, a
submodule or executable. `plan` decides from the remote's state alone: nothing
to deliver; superseded, when main is no longer the base (the newer run
delivers); a duplicate of the open pull request's exact commit; an update of
it; a new one; or refused, when the branch has more than one open pull request.
`deliver` pushes with a lease on the branch tip it observed, so of two
deliveries racing, one fails with DELIVERY_RACED and nothing of it lands.
`fixed-point` exits 0 when main's head merged this producer's own delivery,
so the merge it causes does not start its writers again.
"""

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import tomllib

SCHEMA = "uor/delivery-manifest/1"
DIAGNOSTICS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../model/ci-delivery-diagnostics.toml")
MANIFEST_KEYS = {"schema", "producer", "base", "commit", "tree", "key", "source", "changes"}
SOURCE_KEYS = {"repository", "workflow", "run_id", "run_attempt"}
CHANGE_KEYS = {"status", "path", "mode", "blob"}
SHA = re.compile(r"[0-9a-f]{40}")
PRODUCER = re.compile(r"[a-z][a-z0-9-]{0,63}")
NAME = "github-actions[bot]"
EMAIL = "41898282+github-actions[bot]@users.noreply.github.com"
REFUSED, RACED = 4, 5


class Refused(Exception):
    pass


def git(*args, cwd=".", env=None, check=True):
    result = subprocess.run(["git", *args], cwd=cwd, capture_output=True, env=env)
    if check and result.returncode != 0:
        raise Refused(f"git {' '.join(args[:2])} failed: {result.stderr.decode(errors='replace').strip()}")
    return result.stdout.decode()


def canonical(document):
    return json.dumps(document, sort_keys=True, separators=(",", ":"), ensure_ascii=True)


def delivery_key(producer, base, tree):
    """The delivery's identity: the same outputs of the same producer on the
    same base are the same delivery, whichever run computed them."""
    return hashlib.sha256(f"{producer}\n{base}\n{tree}\n".encode()).hexdigest()


def load_policy(path):
    with open(path, "rb") as handle:
        policy = tomllib.load(handle)
    if policy.get("schema") != "uor/delivery-policy/1":
        raise Refused(f"{path}: not a uor/delivery-policy/1")
    producers = {}
    for row in policy["producer"]:
        if row["id"] in producers or not PRODUCER.fullmatch(row["id"]):
            raise Refused(f"{path}: producer {row['id']!r} is malformed or repeated")
        producers[row["id"]] = row
    return policy["forbidden"], producers


def covered(path, prefixes):
    return any(path == p or (p.endswith("/") and path.startswith(p)) for p in prefixes)


def changes(base, commit, cwd="."):
    """Every path COMMIT changes from BASE, as the manifest records them."""
    out = git("diff-tree", "-r", "-z", "--no-renames", "--no-commit-id", base, commit, cwd=cwd)
    fields = out.split("\0")
    rows = []
    for i in range(0, len(fields) - 1, 2):
        meta, path = fields[i], fields[i + 1]
        _old_mode, new_mode, _old_blob, new_blob, status = meta.lstrip(":").split(" ")
        rows.append({"status": status, "path": path, "mode": new_mode, "blob": new_blob})
    return sorted(rows, key=lambda r: r["path"])


# ------------------------------------------------------------------ compute
def manifest(producer, out_dir):
    """Commit the checkout's changes as one deterministic commit on HEAD and
    write the bundle and manifest. Nothing is filtered here: a producer that
    wrote outside its paths is refused by `verify`, visibly, not trimmed."""
    if not PRODUCER.fullmatch(producer):
        raise Refused(f"producer {producer!r} is malformed")
    base = git("rev-parse", "HEAD").strip()
    os.makedirs(out_dir, exist_ok=True)
    git("add", "-A")
    tree = git("write-tree").strip()
    base_tree = git("rev-parse", f"{base}^{{tree}}").strip()
    document = {
        "schema": SCHEMA, "producer": producer, "base": base, "tree": tree,
        "source": {"repository": os.environ.get("GITHUB_REPOSITORY", ""), "workflow": os.environ.get("GITHUB_WORKFLOW_REF", ""),
                   "run_id": os.environ.get("GITHUB_RUN_ID", ""), "run_attempt": os.environ.get("GITHUB_RUN_ATTEMPT", "")},
        "key": delivery_key(producer, base, tree),
    }
    if tree == base_tree:
        document.update(commit=None, changes=[])
    else:
        # The base's own date and the bot's identity make the commit a
        # function of the base and the outputs alone.
        date = git("log", "-1", "--format=%cI", base).strip()
        env = {**os.environ, "GIT_AUTHOR_NAME": NAME, "GIT_AUTHOR_EMAIL": EMAIL, "GIT_COMMITTER_NAME": NAME,
               "GIT_COMMITTER_EMAIL": EMAIL, "GIT_AUTHOR_DATE": date, "GIT_COMMITTER_DATE": date}
        message = f"Deliver {producer}'s outputs on {base}\n\nDelivered-by: {producer}\nDelivered-from: {base} {document['key']}\n"
        commit = git("commit-tree", tree, "-p", base, "-m", message, env=env).strip()
        git("update-ref", f"refs/delivery/{producer}", commit)
        git("bundle", "create", os.path.join(out_dir, "delivery.bundle"), f"refs/delivery/{producer}", f"^{base}")
        document.update(commit=commit, changes=changes(base, commit))
    with open(os.path.join(out_dir, "manifest.json"), "w", encoding="utf-8") as handle:
        handle.write(canonical(document) + "\n")
    print(f"deliver: {producer} on {base}: {len(document['changes'])} changed paths, key {document['key']}")


# ------------------------------------------------------------------ verify
def read_manifest(path):
    with open(path, "rb") as handle:
        raw = handle.read(1 << 22)
    try:
        document = json.loads(raw)
    except ValueError:
        raise Refused("the manifest is not JSON") from None
    if not isinstance(document, dict) or set(document) != MANIFEST_KEYS or document.get("schema") != SCHEMA:
        raise Refused(f"the manifest is not exactly a {SCHEMA}")
    if raw.decode("ascii", "replace").rstrip("\n") != canonical(document):
        raise Refused("the manifest is not in canonical form")
    if not isinstance(document["source"], dict) or set(document["source"]) != SOURCE_KEYS:
        raise Refused("the manifest's source is malformed")
    if not isinstance(document["changes"], list) or any(not isinstance(c, dict) or set(c) != CHANGE_KEYS for c in document["changes"]):
        raise Refused("the manifest's changes are malformed")
    return document


def verify(policy_path, manifest_path, bundle_path, base, producer, repository, run):
    forbidden, producers = load_policy(policy_path)
    document = read_manifest(manifest_path)
    for field, want in (("producer", producer), ("base", base)):
        if document[field] != want:
            raise Refused(f"the manifest's {field} {document[field]!r} is not this delivery's {want!r}")
    if document["source"]["repository"] != repository or document["source"]["run_id"] != run:
        raise Refused("the manifest was not computed by this repository's run")
    if not SHA.fullmatch(base) or git("rev-parse", "HEAD").strip() != base:
        raise Refused(f"the delivery job's checkout is not the base {base}")
    if document["key"] != delivery_key(producer, base, document["tree"]):
        raise Refused("the manifest's key is not its producer, base and tree")
    if producer not in producers:
        raise Refused(f"{producer} is not a producer in {policy_path}")
    writes = producers[producer]["writes"]
    if document["commit"] is None:
        if document["changes"] or document["tree"] != git("rev-parse", f"{base}^{{tree}}").strip():
            raise Refused("an empty delivery that changes something")
        return document
    if not writes:
        raise Refused(f"{producer} delivers nothing yet: {producers[producer].get('reason', 'no writes')}")
    heads = git("bundle", "list-heads", bundle_path).split("\n")
    heads = [h for h in heads if h]
    if heads != [f"{document['commit']} refs/delivery/{producer}"]:
        raise Refused("the bundle does not hold exactly the manifest's commit")
    git("bundle", "verify", bundle_path)
    git("fetch", "-q", bundle_path, f"refs/delivery/{producer}:refs/delivery/candidate")
    commit = git("rev-parse", "refs/delivery/candidate").strip()
    if commit != document["commit"]:
        raise Refused("the bundle's commit is not the manifest's")
    parents = git("rev-list", "--parents", "-n", "1", commit).split()
    if parents != [commit, base]:
        raise Refused("the delivery is not exactly one commit on the base")
    if git("rev-parse", f"{commit}^{{tree}}").strip() != document["tree"]:
        raise Refused("the commit's tree is not the manifest's")
    if changes(base, commit) != document["changes"]:
        raise Refused("the commit's changes are not the manifest's")
    for change in document["changes"]:
        path = change["path"]
        parts = path.split("/")
        if not path or path.startswith("/") or any(p in ("", ".", "..") for p in parts) or not path.isascii() or any(ord(c) < 32 for c in path):
            raise Refused(f"{path!r}: not a plain repository path")
        if covered(path, forbidden):
            raise Refused(f"{path}: a forbidden path")
        if not covered(path, writes):
            raise Refused(f"{path}: outside {producer}'s writes")
        if change["status"] != "D" and change["mode"] != "100644":
            raise Refused(f"{path}: mode {change['mode']}, not a plain file")
    return document


# ------------------------------------------------------------------ plan
def plan(document, state):
    """What to do, from the remote's STATE: {"main": sha, "tip": sha or None,
    "pulls": [{"number", "head", "body"}]} for `delivery/<producer>`."""
    if document["commit"] is None:
        return {"action": "unchanged"}
    if state["main"] != document["base"]:
        return {"action": "superseded", "main": state["main"]}
    pulls = state["pulls"]
    if len(pulls) > 1:
        return {"action": "refused", "reason": f"delivery/{document['producer']} has {len(pulls)} open pull requests"}
    if pulls and pulls[0]["head"] == document["commit"] and f"Delivery-key: {document['key']}" in pulls[0]["body"]:
        return {"action": "duplicate", "number": pulls[0]["number"]}
    return {"action": "update" if pulls else "open", "number": pulls[0]["number"] if pulls else None, "lease": state["tip"]}


# ------------------------------------------------------------------ deliver
def remote_state(remote, auth, producer, repository):
    def ls(ref):
        out = git("-c", f"http.extraheader={auth}", "ls-remote", remote, ref)
        return out.split("\t", 1)[0] if out else None
    main = ls("refs/heads/main")
    if main is None:
        raise Refused(f"{remote} has no main")
    listed = subprocess.run(["gh", "pr", "list", "--repo", repository, "--head", f"delivery/{producer}", "--state", "open",
                             "--json", "number,headRefOid,body"], capture_output=True, text=True)
    if listed.returncode != 0:
        raise Refused(f"gh pr list failed: {listed.stderr.strip()}")
    pulls = [{"number": p["number"], "head": p["headRefOid"], "body": p["body"]} for p in json.loads(listed.stdout)]
    return {"main": main, "tip": ls(f"refs/heads/delivery/{producer}"), "pulls": pulls}


def body(document):
    paths = "\n".join(f"- `{c['status']}` `{c['path']}`" for c in document["changes"][:200])
    more = len(document["changes"]) - 200
    return (f"{document['producer']}'s outputs computed on `{document['base']}` by run {document['source']['run_id']}.\n\n"
            f"This pull request was opened by the delivery adapter (scripts/ci/deliver.py). It merges only as any other "
            f"does: exact-head acceptance and the repository's required review.\n\n{paths}"
            + (f"\n- … {more} more" if more > 0 else "") +
            f"\n\nDelivery-key: {document['key']}\nDelivered-commit: {document['commit']}\n")


def deliver(args):
    document = verify(args.policy, args.manifest, args.bundle, args.base, args.producer, args.repository, args.run)
    token = os.environ.get("GH_TOKEN")
    if not token:
        raise Refused("GH_TOKEN, the delivery credential, is not set")
    import base64
    auth = "AUTHORIZATION: basic " + base64.b64encode(f"x-access-token:{token}".encode()).decode()
    remote = f"https://github.com/{args.repository}.git"
    decision = plan(document, remote_state(remote, auth, args.producer, args.repository) if document["commit"] else {})
    action = decision["action"]
    if action == "refused":
        raise Refused(decision["reason"])
    if action in ("open", "update"):
        branch = f"refs/heads/delivery/{args.producer}"
        lease = f"--force-with-lease={branch}:{decision['lease'] or ''}"
        pushed = subprocess.run(["git", "-c", f"http.extraheader={auth}", "push", "--porcelain", lease, remote,
                                 f"{document['commit']}:{branch}"], capture_output=True, text=True)
        if pushed.returncode != 0:
            if "stale info" in pushed.stdout + pushed.stderr or "[rejected]" in pushed.stdout:
                return emit("DELIVERY_RACED", f"delivery/{args.producer} moved while delivering", RACED)
            raise Refused(f"the push of delivery/{args.producer} failed: {pushed.stdout.strip()} {pushed.stderr.strip()}")
        title = f"Deliver {args.producer}'s outputs on {document['base'][:12]}"
        command = (["gh", "pr", "create", "--repo", args.repository, "--base", "main", "--head", f"delivery/{args.producer}"]
                   if action == "open" else ["gh", "pr", "edit", str(decision["number"]), "--repo", args.repository])
        done = subprocess.run([*command, "--title", title, "--body", body(document)], capture_output=True, text=True)
        if done.returncode != 0:
            raise Refused(f"gh {command[2]} failed: {done.stderr.strip()}")
        if action == "open":
            decision["number"] = done.stdout.strip().rsplit("/", 1)[-1]
    print(f"deliver: {args.producer}: {action}" + (f" #{decision['number']}" if decision.get("number") else ""))
    return 0


def fixed_point(producer):
    """Exit 0 when main's head merged this producer's own delivery: its
    outputs are already those its writers would deliver from these inputs."""
    parents = git("rev-list", "--parents", "-n", "1", "HEAD").split()[1:]
    for commit in parents[1:] or ["HEAD"]:
        trailers = git("log", "-1", "--format=%(trailers:key=Delivered-by,valueonly)", commit).split()
        if trailers == [producer]:
            print(f"deliver: HEAD is {producer}'s own delivery; its writers do not run again")
            return 0
    return 1


def emit(code, detail, status):
    with open(DIAGNOSTICS, "rb") as handle:
        row = next(r for r in tomllib.load(handle)["refusal"] if r["code"] == code)
    print(json.dumps({"code": code, "kind": row["kind"], "message": row["message"],
                      "detail": detail.encode("unicode_escape").decode("ascii")}))
    return status


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = parser.add_subparsers(dest="command", required=True)
    m = sub.add_parser("manifest")
    m.add_argument("producer")
    m.add_argument("out")
    p = sub.add_parser("plan")
    p.add_argument("manifest")
    p.add_argument("state")
    f = sub.add_parser("fixed-point")
    f.add_argument("producer")
    for name in ("verify", "deliver"):
        v = sub.add_parser(name)
        v.add_argument("policy")
        v.add_argument("manifest")
        v.add_argument("bundle")
        for flag in ("--base", "--producer", "--repository", "--run"):
            v.add_argument(flag, required=True)
    args = parser.parse_args(argv)
    try:
        if args.command == "manifest":
            manifest(args.producer, args.out)
        elif args.command == "verify":
            verify(args.policy, args.manifest, args.bundle, args.base, args.producer, args.repository, args.run)
            print("deliver: admitted")
        elif args.command == "plan":
            with open(args.state, encoding="utf-8") as handle:
                state = json.load(handle)
            print(canonical(plan(read_manifest(args.manifest), state)))
        elif args.command == "deliver":
            return deliver(args)
        elif args.command == "fixed-point":
            return fixed_point(args.producer)
    except Refused as why:
        return emit("DELIVERY_REFUSED", str(why), REFUSED)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
