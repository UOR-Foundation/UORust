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
    deliver.py plan POLICY MANIFEST STATE
    deliver.py deliver POLICY MANIFEST BUNDLE --base SHA --producer ID --repository OWNER/NAME --run RUN_ID --author LOGIN
    deliver.py fixed-point PRODUCER

`verify` refuses, with the modeled DELIVERY_REFUSED
(model/ci-delivery-diagnostics.toml), anything the delivery job cannot rebuild
from what it trusts. It requires:

- a manifest that is exactly this schema, in canonical form, naming the job's
  own producer and base (the job's checkout);
- a bundle that holds exactly one commit, the one the job itself builds from
  the manifest's tree on that base: the bot's identity, the base's date and
  the producer's trailers, so neither the message nor the author can be
  chosen by the writers;
- that commit's every changed path, status, mode and blob equal to the
  manifest's;
- every path plain ASCII from a small alphabet, with no component starting
  with `.`, within the producer's `writes` and outside `forbidden`, and
  never a link, submodule or executable.

The run and repository the manifest names are checked against the job's own,
but they are the manifest's claim, not authentication. The binding that
matters is the delivery job's base and producer, and its download of the
artifact from its own run.

`plan` decides from the remote's state alone:

- nothing to deliver;
- superseded, when main has moved under the producer's inputs or the
  delivered paths (the next run delivers on the new main);
- a duplicate of the open pull request's exact commit and key;
- an update of that pull request, or a new one;
- refused, when the branch has a commit the adapter did not make, or a
  same-repository pull request on it that the delivery App did not open.

Pull requests from forks that share the branch name are not this delivery's
and are ignored.

`deliver` pushes with a lease on the branch tip it read before listing pull
requests, so of two racing deliveries one fails with DELIVERY_RACED and
nothing of it lands. The credential travels only in the environment of the
git and gh processes, never in an argument or a message.

`fixed-point` exits 0 only when main's head is the merge of this producer's
own delivery directly onto the base it was computed on, so the merge does not
start its writers again. Anything else between them runs the writers.
"""

import argparse
import base64
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib

SCHEMA = "uor/delivery-manifest/1"
DIAGNOSTICS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../model/ci-delivery-diagnostics.toml")
MANIFEST_KEYS = {"schema", "producer", "base", "commit", "tree", "key", "source", "changes"}
SOURCE_KEYS = {"repository", "workflow", "run_id", "run_attempt"}
CHANGE_KEYS = {"status", "path", "mode", "blob"}
SHA = re.compile(r"[0-9a-f]{40}")
PRODUCER = re.compile(r"[a-z][a-z0-9-]{0,63}")
# What a delivered path may hold: the producers write ASCII names of this
# alphabet only (a register's `core#1.toml` included), and a backtick, `@`,
# `<` or space could change how the pull request reads to its reviewer.
PATH = re.compile(r"[A-Za-z0-9_#+-][A-Za-z0-9_#+.-]*(/[A-Za-z0-9_#+-][A-Za-z0-9_#+.-]*)*")
MAX_PATH, MAX_CHANGES = 512, 20000
NAME = "github-actions[bot]"
EMAIL = "41898282+github-actions[bot]@users.noreply.github.com"
REFUSED, RACED = 4, 5


class Refused(Exception):
    pass


def git(*args, cwd=".", env=None, check=True):
    result = subprocess.run(["git", *args], cwd=cwd, capture_output=True, env=env)
    if check and result.returncode != 0:
        # Only the subcommand is named: an argument can hold a credential.
        raise Refused(f"git {args[0]} failed (exit {result.returncode})")
    return result.stdout.decode()


def canonical(document):
    return json.dumps(document, sort_keys=True, separators=(",", ":"), ensure_ascii=True)


def delivery_key(producer, base, tree):
    """The delivery's identity: the same outputs of the same producer on the
    same base are the same delivery, whichever run computed them."""
    return hashlib.sha256(f"{producer}\n{base}\n{tree}\n".encode()).hexdigest()


def build_commit(producer, base, tree, key, cwd="."):
    """The one commit a delivery may be: a function of the producer, the base
    and the outputs' tree alone, built the same way by the writers' job and
    by the delivery job, which compares the two."""
    date = git("log", "-1", "--format=%cI", base, cwd=cwd).strip()
    env = {"PATH": os.environ.get("PATH", ""), "HOME": os.environ.get("HOME", "/"), "GIT_CONFIG_NOSYSTEM": "1",
           "GIT_CONFIG_GLOBAL": os.devnull, "GIT_AUTHOR_NAME": NAME, "GIT_AUTHOR_EMAIL": EMAIL,
           "GIT_COMMITTER_NAME": NAME, "GIT_COMMITTER_EMAIL": EMAIL, "GIT_AUTHOR_DATE": date, "GIT_COMMITTER_DATE": date}
    message = f"Deliver {producer}'s outputs on {base}\n\nDelivered-by: {producer}\nDelivered-from: {base} {key}\n"
    return git("commit-tree", tree, "-p", base, "-m", message, cwd=cwd, env=env).strip()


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
    """PATH is one of PREFIXES, under one ending in `/`, or matched by one
    ending in `/**` (a workflow's trigger path)."""
    for p in prefixes:
        if p.endswith("/**"):
            p = p[:-2]
        if path == p or (p.endswith("/") and path.startswith(p)):
            return True
    return False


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
    """Commit the checkout's changes as the one deterministic commit on HEAD
    and write the bundle and manifest. Nothing is filtered here: a producer
    that wrote outside its paths is refused by `verify`, visibly, not
    trimmed."""
    if not PRODUCER.fullmatch(producer):
        raise Refused(f"producer {producer!r} is malformed")
    base = git("rev-parse", "HEAD").strip()
    os.makedirs(out_dir, exist_ok=True)
    git("add", "-A")
    tree = git("write-tree").strip()
    key = delivery_key(producer, base, tree)
    document = {
        "schema": SCHEMA, "producer": producer, "base": base, "tree": tree, "key": key,
        "source": {"repository": os.environ.get("GITHUB_REPOSITORY", ""), "workflow": os.environ.get("GITHUB_WORKFLOW_REF", ""),
                   "run_id": os.environ.get("GITHUB_RUN_ID", ""), "run_attempt": os.environ.get("GITHUB_RUN_ATTEMPT", "")},
    }
    if tree == git("rev-parse", f"{base}^{{tree}}").strip():
        document.update(commit=None, changes=[])
    else:
        commit = build_commit(producer, base, tree, key)
        git("update-ref", f"refs/delivery/{producer}", commit)
        git("bundle", "create", os.path.join(out_dir, "delivery.bundle"), f"refs/delivery/{producer}", f"^{base}")
        document.update(commit=commit, changes=changes(base, commit))
    with open(os.path.join(out_dir, "manifest.json"), "w", encoding="utf-8") as handle:
        handle.write(canonical(document) + "\n")
    print(f"deliver: {producer} on {base}: {len(document['changes'])} changed paths, key {document['key']}")


# ------------------------------------------------------------------ verify
def read_manifest(path):
    with open(path, "rb") as handle:
        raw = handle.read(1 << 24)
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
    if len(document["changes"]) > MAX_CHANGES:
        raise Refused(f"over {MAX_CHANGES} changed paths")
    return document


def admissible(path, writes, forbidden, producer):
    shown = path.encode("unicode_escape").decode("ascii")
    if any(part.startswith(".") for part in path.split("/")):
        raise Refused(f"{shown!r}: a component starting with `.`")
    if len(path) > MAX_PATH or not PATH.fullmatch(path):
        raise Refused(f"{shown!r}: not a plain repository path")
    if covered(path, forbidden):
        raise Refused(f"{path}: a forbidden path")
    if not covered(path, writes):
        raise Refused(f"{path}: outside {producer}'s writes")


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
    if not isinstance(document["tree"], str) or not SHA.fullmatch(document["tree"]) or document["key"] != delivery_key(producer, base, document["tree"]):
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
    if not document["changes"]:
        raise Refused("a delivery commit that changes nothing")
    for change in document["changes"]:
        admissible(change["path"], writes, forbidden, producer)
    heads = [h for h in git("bundle", "list-heads", bundle_path).split("\n") if h]
    if heads != [f"{document['commit']} refs/delivery/{producer}"]:
        raise Refused("the bundle does not hold exactly the manifest's commit")
    git("bundle", "verify", bundle_path)
    git("fetch", "-q", bundle_path, f"+refs/delivery/{producer}:refs/delivery/candidate")
    commit = git("rev-parse", "refs/delivery/candidate").strip()
    if commit != document["commit"]:
        raise Refused("the bundle's commit is not the manifest's")
    if build_commit(producer, base, document["tree"], document["key"]) != commit:
        raise Refused("the commit is not the one the delivery job builds from the manifest's tree on the base")
    if changes(base, commit) != document["changes"]:
        raise Refused("the commit's changes are not the manifest's")
    for change in document["changes"]:
        if change["status"] != "D" and change["mode"] != "100644":
            raise Refused(f"{change['path']}: mode {change['mode']}, not a plain file")
    return document


# ------------------------------------------------------------------ plan
def plan(document, state, producer_row=None):
    """What to do, from the remote's STATE: {"main": sha, "moved": [paths
    changed from the base to main] or None when main is not a descendant,
    "tip": sha or None, "tip_is_delivery": bool, "pulls": [{"number",
    "head", "body", "cross", "author"}]} for `delivery/<producer>`, and
    "author", the delivery App's login."""
    if document["commit"] is None:
        return {"action": "unchanged"}
    if state["main"] != document["base"]:
        inputs = (producer_row or {}).get("inputs") or []
        delivered = [c["path"] for c in document["changes"]]
        moved = state["moved"]
        if moved is None or not inputs or any(covered(p, inputs) or p in delivered for p in moved):
            return {"action": "superseded", "main": state["main"]}
    if state["tip"] is not None and not state["tip_is_delivery"]:
        return {"action": "refused", "reason": f"delivery/{document['producer']} holds a commit the adapter did not make"}
    pulls = [p for p in state["pulls"] if not p["cross"]]
    strangers = [p["number"] for p in pulls if p["author"] != state["author"]]
    if strangers:
        return {"action": "refused", "reason": f"delivery/{document['producer']} has pull requests the delivery App did not open: {strangers}"}
    if len(pulls) > 1:
        return {"action": "refused", "reason": f"delivery/{document['producer']} has {len(pulls)} open pull requests"}
    if pulls and pulls[0]["head"] == document["commit"] and f"Delivery-key: {document['key']}" in pulls[0]["body"]:
        return {"action": "duplicate", "number": pulls[0]["number"]}
    return {"action": "update" if pulls else "open", "number": pulls[0]["number"] if pulls else None, "lease": state["tip"]}


# ------------------------------------------------------------------ deliver
def credential_env(token):
    """git and gh, with the credential in their environment only: never in
    argv (/proc/*/cmdline) or in a message."""
    header = "AUTHORIZATION: basic " + base64.b64encode(f"x-access-token:{token}".encode()).decode()
    return {**os.environ, "GH_TOKEN": token, "GIT_CONFIG_COUNT": "1",
            "GIT_CONFIG_KEY_0": "http.extraheader", "GIT_CONFIG_VALUE_0": header}


def remote_state(remote, env, producer, repository, base, author):
    def ls(ref):
        for line in git("ls-remote", remote, ref, env=env).splitlines():
            sha, name = line.split("\t", 1)
            if name == ref:
                return sha
        return None
    branch = f"refs/heads/delivery/{producer}"
    # The tip before the pull requests: a delivery that lands in between then
    # moves the tip from under this one's lease, and its push fails.
    tip = ls(branch)
    main = ls("refs/heads/main")
    if main is None:
        raise Refused("the remote has no main")
    moved, tip_is_delivery = None, False
    refs = ["+refs/heads/main:refs/delivery/main"] + ([f"+{branch}:refs/delivery/tip"] if tip else [])
    git("fetch", "-q", remote, *refs, env=env)
    # The main whose changes decide supersession is the main that was read.
    if git("rev-parse", "refs/delivery/main").strip() != main:
        raise Refused("main changed while it was read; the next run delivers on it")
    # What main changed since the base, when it still descends from it; a
    # main that no longer does is a superseded base whatever it changed.
    if subprocess.run(["git", "merge-base", "--is-ancestor", base, "refs/delivery/main"], capture_output=True).returncode == 0:
        moved = [p for p in git("diff", "--name-only", "-z", base, "refs/delivery/main").split("\0") if p]
    if tip:
        trailers = git("log", "-1", "--format=%(trailers:key=Delivered-by,valueonly)", "refs/delivery/tip").split()
        tip_is_delivery = trailers == [producer]
    listed = subprocess.run(["gh", "pr", "list", "--repo", repository, "--head", f"delivery/{producer}", "--state", "open",
                             "--json", "number,headRefOid,body,isCrossRepository,author"], capture_output=True, text=True, env=env)
    if listed.returncode != 0:
        raise Refused(f"gh pr list failed (exit {listed.returncode})")
    pulls = [{"number": p["number"], "head": p["headRefOid"], "body": p["body"], "cross": p["isCrossRepository"],
              "author": (p.get("author") or {}).get("login")} for p in json.loads(listed.stdout)]
    return {"main": main, "moved": moved, "tip": tip, "tip_is_delivery": tip_is_delivery, "pulls": pulls, "author": author}


def body(document):
    paths = "\n".join(f"{c['status']} {c['path']}" for c in document["changes"][:200])
    more = len(document["changes"]) - 200
    return (f"{document['producer']}'s outputs computed on {document['base']} by run {document['source']['run_id']}.\n\n"
            f"Opened by the delivery adapter (scripts/ci/deliver.py). It merges only as any other pull request "
            f"does: exact-head acceptance and the repository's required review.\n\n```text\n{paths}\n"
            + (f"... {more} more\n" if more > 0 else "") +
            f"```\n\nDelivery-key: {document['key']}\nDelivered-commit: {document['commit']}\n")


def deliver(args):
    _, producers = load_policy(args.policy)
    document = verify(args.policy, args.manifest, args.bundle, args.base, args.producer, args.repository, args.run)
    token = os.environ.get("GH_TOKEN")
    if not token:
        raise Refused("GH_TOKEN, the delivery credential, is not set")
    env = credential_env(token)
    remote = f"https://github.com/{args.repository}.git"
    state = remote_state(remote, env, args.producer, args.repository, args.base, args.author) if document["commit"] else {}
    decision = plan(document, state, producers.get(args.producer))
    action = decision["action"]
    if action == "refused":
        raise Refused(decision["reason"])
    if action in ("open", "update"):
        branch = f"refs/heads/delivery/{args.producer}"
        pushed = subprocess.run(["git", "push", "--porcelain", f"--force-with-lease={branch}:{decision['lease'] or ''}", remote,
                                 f"{document['commit']}:{branch}"], capture_output=True, text=True, env=env)
        if pushed.returncode != 0:
            if "stale info" in pushed.stdout or "\t[rejected]" in pushed.stdout:
                return emit("DELIVERY_RACED", f"delivery/{args.producer} moved while delivering", RACED)
            raise Refused(f"the push of delivery/{args.producer} failed (exit {pushed.returncode})")
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False) as handle:
            handle.write(body(document))
        try:
            if action == "open":
                command = ["gh", "pr", "create", "--repo", args.repository, "--base", "main", "--head", f"delivery/{args.producer}",
                           "--title", f"Deliver {args.producer}'s outputs on {document['base'][:12]}"]
            else:
                command = ["gh", "pr", "edit", str(decision["number"]), "--repo", args.repository]
            done = subprocess.run([*command, "--body-file", handle.name], capture_output=True, text=True, env=env)
        finally:
            os.unlink(handle.name)
        if done.returncode != 0:
            raise Refused(f"gh pr {command[2]} failed (exit {done.returncode})")
        if action == "open":
            decision["number"] = done.stdout.strip().rsplit("/", 1)[-1]
    print(f"deliver: {args.producer}: {action}" + (f" #{decision['number']}" if decision.get("number") else ""))
    return 0


def fixed_point(producer):
    """Exit 0 when main's head merged this producer's own delivery straight
    onto the base it was computed from: its outputs are then already those
    its writers would deliver from these inputs. Anything that landed in
    between has inputs of its own, and the writers run."""
    parents = git("rev-list", "--parents", "-n", "1", "HEAD").split()[1:]
    if len(parents) != 2:
        return 1
    first, delivered = parents
    trailers = git("log", "-1", "--format=%(trailers:key=Delivered-by,valueonly)", delivered).split()
    delivered_parents = git("rev-list", "--parents", "-n", "1", delivered).split()[1:]
    if trailers == [producer] and delivered_parents == [first]:
        print(f"deliver: HEAD merged {producer}'s own delivery onto its base; its writers do not run again")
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
    p.add_argument("policy")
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
        if name == "deliver":
            v.add_argument("--author", required=True)
    args = parser.parse_args(argv)
    try:
        if args.command == "manifest":
            manifest(args.producer, args.out)
        elif args.command == "verify":
            verify(args.policy, args.manifest, args.bundle, args.base, args.producer, args.repository, args.run)
            print("deliver: admitted")
        elif args.command == "plan":
            _, producers = load_policy(args.policy)
            document = read_manifest(args.manifest)
            with open(args.state, encoding="utf-8") as handle:
                state = json.load(handle)
            print(canonical(plan(document, state, producers.get(document["producer"]))))
        elif args.command == "deliver":
            return deliver(args)
        elif args.command == "fixed-point":
            return fixed_point(args.producer)
    except Refused as why:
        return emit("DELIVERY_REFUSED", str(why), REFUSED)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
