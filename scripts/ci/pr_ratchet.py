"""CI-07: the revisions certified.yml's pull-request ratchet compares, bound
before anything is built.

A pull_request run checks out GitHub's prospective merge commit
(refs/pull/N/merge, the event's github.sha). The ratchet measures that tree
against the event's base, the commit the merge would land on, not against
HEAD~1 or the moving main ref, and not against the head's own fork point: a
change that passes against its fork point can still grow the translator once
it is merged onto a newer main.

`bind` refuses, with a modeled code from model/ci-ratchet-diagnostics.toml,
unless the checkout is exactly that merge: HEAD is the event's merge commit,
its first parent the event's base and its second the event's head (the
parents GitHub gives a test merge), each named by a full commit id present in
this history, with no tracked file changed. It refuses a base and merge that
select different SDK images or Rust toolchains, whose generated registers
are not comparable evidence, and either revision without a readable register
and manifest. The one-time PR102 SDK transition requires the exact approved
base and images, same-repository event and seed ancestry, and fresh baseline
hash equality before the ordinary frontier comparison. It never relaxes a
Rust toolchain mismatch or any measure. It prints the bound identities as JSON
for the step summary.

`evidence` is the part the Justfile's strict ratchet runs on its base before
it builds anything: a full commit id with a readable register and manifest.

`frontier` (VR-01) is the workspace frontier of #65's Verdant ratchet, as
UORust adapts it, on the same pair: after `just ratchet <base> strict` has
generated both lift registers from their sources (target/ratchet/base.toml
from the base's worktree, target/ratchet/head.toml from the merge), it binds
the three commits again, exactly as `bind` does, and compares the registers'
[lift] counts. The merge may not have fewer lifted functions, more residue
functions or more unlifted (residue, foreign and effect) functions than the
base; each measure is refused on its own, so an improvement in one never
pays for a worse other, and every worse measure is named. A register that
is absent, not TOML, without integer counts, empty, or whose counts do not
sum or match its rows is refused, never passed. A function the base lifts
that the merge still has is refused when the merge does not lift it, however
the counts move. The only functions left out of the counts are those the
merge's exception inventory (model/ratchet-exceptions.toml,
scripts/ci/ratchet_exceptions.py) lists for VR-01 by exact crate path under
an owner decision, left out on both sides; an inventory that is not one is
refused as evidence, and one whose entry is absent from the merge's register,
lifted there or by the base, outside its decision's table, or dropped from
the base's inventory while its function is still unlifted, is refused. It
neither builds nor regenerates anything.

    python3 -I scripts/ci/pr_ratchet.py bind --base SHA --head SHA --merge SHA
    python3 -I scripts/ci/pr_ratchet.py evidence SHA
    python3 -I scripts/ci/pr_ratchet.py frontier --base SHA --head SHA --merge SHA
"""

import argparse
import hashlib
import importlib.util
import json
import os
import re
import subprocess
import sys
import tomllib

SCHEMA = "uor/ci-ratchet-binding/1"
REGISTER = "frontier.toml"
MANIFEST = "crates/certified/manifest.toml"
LOCK = "prismpm.lock"
TOOLCHAIN = "rust-toolchain.toml"
COMMIT = re.compile(r"[0-9a-f]{40}")
# The image shape scripts/ci/sdk.sh accepts: a registry path pinned by digest.
IMAGE = re.compile(r"[a-z0-9.-]+(:[0-9]{1,5})?/[a-z0-9./_-]+@sha256:[0-9a-f]{64}")
DIAGNOSTICS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../model/ci-ratchet-diagnostics.toml")
# The exception inventory's reader, shared with `just ratchet`'s UE-18 step.
_EXCEPTIONS = importlib.util.spec_from_file_location(
    "ratchet_exceptions", os.path.join(os.path.dirname(os.path.abspath(__file__)), "ratchet_exceptions.py"))
rx = importlib.util.module_from_spec(_EXCEPTIONS)
_EXCEPTIONS.loader.exec_module(rx)
BINDING = "CI_RATCHET_BINDING_REFUSED"
BOUNDARY = "CI_RATCHET_BOUNDARY_REFUSED"
EVIDENCE = "CI_RATCHET_EVIDENCE_REFUSED"
FRONTIER = "CI_RATCHET_FRONTIER_REFUSED"
FRONTIER_EVIDENCE = "CI_RATCHET_FRONTIER_EVIDENCE_REFUSED"
FRONTIER_SCHEMA = "uor/ci-ratchet-frontier/1"
# What the Justfile's strict ratchet writes: each side's register, generated
# from that side's source.
GENERATED = {"base": "target/ratchet/base.toml", "merge": "target/ratchet/head.toml"}
TABLES = ("lifted", "residue", "foreign", "effect")
COUNTS = ("functions",) + TABLES


class Refused(Exception):
    def __init__(self, code, reason):
        super().__init__(reason)
        self.code, self.reason = code, reason


def git(repo, *args):
    """git's stdout as bytes, or None when it exits non-zero."""
    run = subprocess.run(["git", *args], cwd=repo, capture_output=True)
    return run.stdout if run.returncode == 0 else None


def commit(repo, label, value):
    """VALUE when it is a full commit id this history holds, else refused: a
    ref name, an abbreviation or a relative revision could name another
    commit than the event's."""
    if not isinstance(value, str) or not COMMIT.fullmatch(value):
        raise Refused(BINDING, f"the {label} revision {value!r} is not a full 40-hex commit id")
    found = git(repo, "rev-parse", "--verify", "--quiet", f"{value}^{{commit}}")
    if found is None or found.decode().strip() != value:
        raise Refused(BINDING, f"the {label} commit {value} is not in this checkout's history")
    return value


def show(repo, rev, path):
    """PATH's bytes at REV, or None when REV holds no such file."""
    return git(repo, "show", f"{rev}:{path}")


def evidence(repo, rev, label):
    """The SHA-256 of REV's register and manifest, refused when either is
    absent or is not TOML."""
    out = {}
    for path in (REGISTER, MANIFEST):
        data = show(repo, rev, path)
        if data is None:
            raise Refused(EVIDENCE, f"the {label} {rev} has no {path}")
        try:
            tomllib.loads(data.decode("utf-8"))
        except (UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
            raise Refused(EVIDENCE, f"the {label} {rev}'s {path} is not readable TOML ({error.__class__.__name__})") from None
        out[path] = hashlib.sha256(data).hexdigest()
    return out


def image(repo, rev, label):
    data = show(repo, rev, LOCK)
    try:
        value = json.loads(data)["sdk_image"]
    except (TypeError, ValueError, KeyError):
        raise Refused(BOUNDARY, f"the {label} {rev} selects no SDK image in {LOCK}") from None
    if not isinstance(value, str) or not IMAGE.fullmatch(value):
        raise Refused(BOUNDARY, f"the {label} {rev}'s {LOCK} does not select an immutable SDK image")
    return value


def toolchain(repo, rev, label):
    data = show(repo, rev, TOOLCHAIN)
    if data is None:
        raise Refused(BOUNDARY, f"the {label} {rev} has no {TOOLCHAIN}")
    return data


# Exact, expiring-by-identity owner exception: PR 102 only (#84, 7489971677).
# Both SDKs measured the identical frozen base and produced identical frontier
# bytes (run 47876253665, artifacts 16085549974 and 16087315610).
# The ordinary strict ratchet MUST still generate both sides under the new SDK.
TRANSITION_102 = {
    "repository": "UOR-Foundation/UORust",
    "number": 102,
    "head_ref": "wip/chatgpt-accel1-sb22-preflight",
    "base": "f4332bf073b45ec8c9fda44ca98deff353cdb37f",
    "seed": "acea4f191d4dcb7f588734f2a4c5d14fcb72dffa",
    "old_image": "ghcr.io/afflom/prismpm-sdk-patched@sha256:c1bfe8d5d3b3473a2c2ca6fdd417158a3e9f5fff3b24dcbf587fe21d6fd9b635",
    "new_image": "ghcr.io/uor-foundation/prismpm-sdk-patched@sha256:19e03e93b7d67247b16c274b297980c598ee9c0f1b519d60fcee71addc07e45f",
    "old_lock": "afd870ad28f323212ff11d1aa12b567ba584de7428be7aae567b6b0e7121d19f",
    "new_lock": "226402d72c46bb81784c58603a47a44c03fb972c2a071dd21ea9e48fd8b4f66c",
    "baseline": "d87602f951dfee4d79ffab5027dd6ff4c2b4a87f8c3ddd1cdc7ef5e89bc0ebd2",
    "run": 47876253665,
}


def transition_102(repo, base, head, merge, images):
    """Return a scoped measurement bridge, never a general mismatch waiver.

    Require the actual same-repository pull_request event, exact frozen base,
    reviewed seed ancestry, both exact lock bytes and both image identities.
    An unavailable or malformed event is not authority. The final frontier
    check separately requires the fresh base register's exact measured hash.
    """
    rule = TRANSITION_102
    if (base != rule["base"] or tuple(images) != (rule["old_image"], rule["new_image"])
            or os.environ.get("GITHUB_ACTIONS") != "true"
            or os.environ.get("GITHUB_EVENT_NAME") != "pull_request"
            or os.environ.get("GITHUB_REPOSITORY") != rule["repository"]
            or os.environ.get("GITHUB_SHA") != merge):
        return None
    try:
        with open(os.environ["GITHUB_EVENT_PATH"], "rb") as handle:
            event = json.load(handle)
        pr = event["pull_request"]
        if (event["number"] != rule["number"] or pr["number"] != rule["number"]
                or event["repository"]["full_name"] != rule["repository"]
                or pr["base"]["repo"]["full_name"] != rule["repository"]
                or pr["head"]["repo"]["full_name"] != rule["repository"]
                or pr["base"]["ref"] != "main" or pr["head"]["ref"] != rule["head_ref"]
                or pr["base"]["sha"] != base or pr["head"]["sha"] != head):
            return None
    except (OSError, ValueError, KeyError, TypeError):
        return None
    if git(repo, "merge-base", "--is-ancestor", rule["seed"], head) is None:
        return None
    for rev, path, expected in (
        (base, LOCK, rule["old_lock"]),
        (head, LOCK, rule["new_lock"]),
        (merge, LOCK, rule["new_lock"]),
        (head, "crates/uorust/assets/prismpm.lock", rule["new_lock"]),
        (merge, "crates/uorust/assets/prismpm.lock", rule["new_lock"]),
    ):
        data = show(repo, rev, path)
        if data is None or hashlib.sha256(data).hexdigest() != expected:
            return None
    return {"run": rule["run"], "base_register_sha256": rule["baseline"],
            "old_image": images[0], "new_image": images[1],
            "exception": "PR102 exact SDK transition"}


def boundary(repo, base, merge, head=None):
    """The SDK image and toolchain digest both revisions share, refused when
    they differ: the base's register would be generated by another compiler
    than the merge's, and the two counts would not measure the same thing."""
    images = image(repo, base, "base"), image(repo, merge, "merge")
    chains = toolchain(repo, base, "base"), toolchain(repo, merge, "merge")
    if chains[0] != chains[1]:
        raise Refused(BOUNDARY, f"the base and the merge pin different Rust toolchains in {TOOLCHAIN}; land the toolchain change on main first")
    bridge = None
    if images[0] != images[1]:
        bridge = transition_102(repo, base, head, merge, images) if head else None
        if bridge is None:
            raise Refused(BOUNDARY, f"the base selects SDK image {images[0]} and the merge {images[1]}; land the SDK change on main first")
    return images[1], hashlib.sha256(chains[0]).hexdigest(), bridge


def bind(repo, base, head, merge):
    """The bound identities of a pull request's merge, or refused."""
    base, head, merge = (commit(repo, label, value) for label, value in (("base", base), ("head", head), ("merge", merge)))
    actual = git(repo, "rev-parse", "--verify", "HEAD")
    actual = actual.decode().strip() if actual else None
    if actual != merge:
        raise Refused(BINDING, f"the checkout is {actual}, not the event's merge commit {merge}")
    parents = git(repo, "rev-list", "--parents", "-n", "1", merge).decode().split()[1:]
    if len(parents) != 2:
        raise Refused(BINDING, f"the merge commit {merge} has {len(parents)} parents, not the base and the head")
    if parents[0] != base:
        raise Refused(BINDING, f"the merge commit's first parent is {parents[0]}, not the event's base {base}")
    if parents[1] != head:
        raise Refused(BINDING, f"the merge commit's second parent is {parents[1]}, not the event's head {head}")
    changed = git(repo, "status", "--porcelain", "--untracked-files=no")
    if changed is None or changed.strip():
        raise Refused(BINDING, "the checkout's tracked files differ from the merge commit")
    sdk, chain, bridge = boundary(repo, base, merge, head)
    record = {
        "schema": SCHEMA,
        "base": base,
        "head": head,
        "merge": merge,
        "tree": git(repo, "rev-parse", f"{merge}^{{tree}}").decode().strip(),
        "sdk_image": sdk,
        "toolchain_sha256": chain,
        "base_evidence": evidence(repo, base, "base"),
        "merge_evidence": evidence(repo, merge, "merge"),
    }
    if bridge is not None:
        record["sdk_transition"] = bridge
    return record


def totals(data, label):
    """The [lift] counts of a generated register's bytes, refused unless
    they are integers that count some function, sum to the functions and
    match the rows of each table."""
    try:
        doc = tomllib.loads(data.decode("utf-8"))
    except (UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
        raise Refused(FRONTIER_EVIDENCE, f"{label} is not readable TOML ({error.__class__.__name__})") from None
    lift = doc.get("lift")
    if not isinstance(lift, dict):
        raise Refused(FRONTIER_EVIDENCE, f"{label} has no [lift] table")
    counts = {}
    for key in COUNTS:
        value = lift.get(key)
        if type(value) is not int or value < 0:
            raise Refused(FRONTIER_EVIDENCE, f"{label} states no integer count {key} in [lift]")
        counts[key] = value
    if counts["functions"] == 0:
        raise Refused(FRONTIER_EVIDENCE, f"{label} counts no function: an empty register measures nothing")
    if sum(counts[table] for table in TABLES) != counts["functions"]:
        raise Refused(FRONTIER_EVIDENCE, f"{label}'s [lift] tables do not sum to its {counts['functions']} functions")
    for table in TABLES:
        rows = doc.get(table, [])
        if not isinstance(rows, list) or len(rows) != counts[table]:
            held = len(rows) if isinstance(rows, list) else "no array"
            raise Refused(FRONTIER_EVIDENCE, f"{label} states {table} = {counts[table]} and its rows hold {held}")
    return counts, rx.rows(doc)


def read(repo, path, label):
    """The SHA-256, the counts and the rows by function of the register the
    strict ratchet generated for LABEL at PATH."""
    try:
        with open(os.path.join(repo, path), "rb") as handle:
            data = handle.read()
    except OSError:
        raise Refused(FRONTIER_EVIDENCE, f"the {label} has no generated register at {path}; the strict ratchet writes it") from None
    counts, rows = totals(data, f"the {label}'s {path}")
    return hashlib.sha256(data).hexdigest(), counts, rows


def inventory(repo, rev, label):
    """The exception inventory REV holds (empty when it holds none),
    refused as evidence when it is not one."""
    data = show(repo, rev, rx.PATH)
    if data is None:
        return rx.Inventory()
    try:
        return rx.parse(data.decode("utf-8"), f"the {label}'s {rx.PATH}")
    except UnicodeDecodeError:
        raise Refused(FRONTIER_EVIDENCE, f"the {label}'s {rx.PATH} is not UTF-8") from None
    except rx.Refused as refused:
        raise Refused(FRONTIER_EVIDENCE, str(refused)) from None


def excepted(repo, binding, base_rows, merge_rows):
    """The functions the merge's inventory lists for VR-01, held to both
    registers, or refused."""
    merge_inventory = inventory(repo, binding["merge"], "merge")
    base_inventory = inventory(repo, binding["base"], "base")
    sides = {"head": merge_rows, "base": base_rows}
    problems, _ = rx.held(rx.VR_01, merge_rows, base_rows, merge_inventory, base_inventory,
                          lambda side, function: sides[side][function][0] == "lifted")
    if problems:
        raise Refused(FRONTIER, f"the merge {binding['merge']}'s VR-01 exceptions are refused: " + "; ".join(problems))
    return sorted(merge_inventory.listed(rx.VR_01))


def counted(counts, rows, listed):
    """COUNTS without the unlifted rows of the LISTED functions."""
    out = dict(counts)
    for function in listed:
        table = rows.get(function, (None,))[0]
        if table in TABLES[1:]:
            out[table] -= 1
            out["functions"] -= 1
    return out


def lost(base_rows, merge_rows):
    """Each function the base lifts that the merge has and does not lift."""
    return [f"{function} is lifted in the base and {merge_rows[function][0]} in the merge"
            for function, (table, _) in sorted(base_rows.items())
            if table == "lifted" and function in merge_rows and merge_rows[function][0] != "lifted"]


def unlifted(counts):
    return counts["residue"] + counts["foreign"] + counts["effect"]


def compare(base, merge):
    """Each measure on which MERGE is worse than BASE, judged on its own."""
    worse = []
    if merge["lifted"] < base["lifted"]:
        worse.append(f"lifted functions fell from {base['lifted']} to {merge['lifted']}")
    if merge["residue"] > base["residue"]:
        worse.append(f"residue functions grew from {base['residue']} to {merge['residue']}")
    if unlifted(merge) > unlifted(base):
        worse.append(f"unlifted functions grew from {unlifted(base)} to {unlifted(merge)}")
    return worse


def frontier(repo, base, head, merge):
    """The workspace frontier of the bound merge against the bound base, from
    the registers the strict ratchet generated, or refused."""
    binding = bind(repo, base, head, merge)
    base_sha, base_counts, base_rows = read(repo, GENERATED["base"], "base")
    bridge = binding.get("sdk_transition")
    if bridge is not None and base_sha != bridge["base_register_sha256"]:
        raise Refused(BOUNDARY, "PR102 SDK transition: fresh strict baseline differs from the independently measured baseline")
    merge_sha, merge_counts, merge_rows = read(repo, GENERATED["merge"], "merge")
    listed = excepted(repo, binding, base_rows, merge_rows)
    worse = compare(counted(base_counts, base_rows, listed), counted(merge_counts, merge_rows, listed))
    if worse and listed:
        worse.append(f"{len(listed)} listed VR-01 exceptions left out of both counts")
    worse += lost(base_rows, merge_rows)
    if worse:
        raise Refused(FRONTIER, f"the merge {binding['merge']} against the base {binding['base']}: " + "; ".join(worse))
    record = {
        "schema": FRONTIER_SCHEMA,
        "base": binding["base"],
        "head": binding["head"],
        "merge": binding["merge"],
        "tree": binding["tree"],
        "base_register_sha256": base_sha,
        "merge_register_sha256": merge_sha,
        "base_totals": base_counts,
        "merge_totals": merge_counts,
        "exceptions": listed,
    }
    if bridge is not None:
        record["sdk_transition"] = bridge
    return record


def refusal(code):
    with open(DIAGNOSTICS, "rb") as handle:
        rows = tomllib.load(handle)["refusal"]
    return next(row for row in rows if row["code"] == code)


def main(argv, repo="."):
    parser = argparse.ArgumentParser(prog="pr_ratchet.py")
    commands = parser.add_subparsers(dest="command", required=True)
    bound = commands.add_parser("bind")
    for name in ("base", "head", "merge"):
        bound.add_argument(f"--{name}", required=True)
    based = commands.add_parser("evidence")
    based.add_argument("base")
    measured = commands.add_parser("frontier")
    for name in ("base", "head", "merge"):
        measured.add_argument(f"--{name}", required=True)
    args = parser.parse_args(argv)
    try:
        if args.command == "bind":
            print(json.dumps(bind(repo, args.base, args.head, args.merge), indent=1, sort_keys=True))
        elif args.command == "frontier":
            print(json.dumps(frontier(repo, args.base, args.head, args.merge), indent=1, sort_keys=True))
        else:
            record = evidence(repo, commit(repo, "base", args.base), "base")
            print(f"pr_ratchet: the base {args.base} holds its register and manifest ({record[REGISTER][:12]}, {record[MANIFEST][:12]})")
    except Refused as refused:
        row = refusal(refused.code)
        print(json.dumps({"code": row["code"], "kind": row["kind"], "message": row["message"], "reason": refused.reason}), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
