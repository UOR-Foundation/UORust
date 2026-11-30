"""Admit each crate shard's artifact into the merge, or refuse it (CI-03).

A crates shard builds a crate from crates.io, so its runner runs code nobody
here wrote, and its artifact is evidence only for the crate the run's plan
gave it. The merge used to download every artifact into one directory
(`merge-multiple`), where a shard could write another crate's register or
attempt seconds. Each artifact is now downloaded into its own directory, and
this admits from the artifact named for a planned crate only that crate's
register files and its own attempt, by an exact inventory, and copies only
those bytes into the merge's directory:

    python3 -I scripts/ci/admit_crates.py admit PLAN ARTIFACTS OUT RECEIPT
    python3 -I scripts/ci/admit_crates.py verdict RECEIPT

PLAN is the run's planned crates (the list job's JSON, each with `name` and
`version`). ARTIFACTS holds one directory per downloaded artifact, named as
it was uploaded. OUT receives `<name>/<file>.toml` and `<name>@<version>` for
each admitted crate, the layout `ledger.py record-crates` and the merge read.
RECEIPT records, for every planned crate, whether its artifact was admitted,
refused (and why) or absent, the SHA-256 of every admitted file and of the
crate's whole manifest, beside the run that made it; each manifest digest is
also printed for the run's summary, which outlives the receipt artifact, and
the admitted bytes themselves land in git. `verdict` exits 1 with the modeled refusal
CI_ARTIFACT_REFUSED when any artifact was refused, so the job ends red after
the admitted crates land; an absent artifact (a shard that failed before it
uploaded) is not a refusal, as a crate that did not build never was.

This is containment, not cryptographic attestation: a shard that runs a
hostile build can still write any register for its own crate, and nothing in
one run's artifacts tells two of its jobs apart. What it removes is the reach
of one shard into the registers and plan of any other crate.
"""

import contextlib
import hashlib
import json
import os
import re
import shutil
import stat
import sys
import tomllib

SCHEMA = "uor/crate-admission-receipt/1"
NAME = re.compile(r"[A-Za-z0-9_-]{1,64}")
VERSION = re.compile(r"[0-9A-Za-z.+-]{1,64}")
# The module files `uorust crate` writes: a module's name, which starts as
# `dump_module` (crates/uorust/src/registry.rs) requires, lowercase or `_`,
# then identifier characters and the `#` that numbers a repeated path
# (`core#1.toml`), as every register on main holds.
FILE = re.compile(r"[a-z_][\w#]{0,127}\.toml")
SECONDS = re.compile(rb"[0-9]{1,5}\n?")
# An attempt is the shard's own runner time, which its job's timeout bounds
# (crates.yml `shard`, 90 minutes); none takes no time, as its checkout counts.
MAX_SECONDS = 90 * 60
MAX_FILE = 16 * 1024 * 1024
MAX_ARTIFACT = 64 * 1024 * 1024
MAX_FILES = 4096
DIAGNOSTICS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../model/ci-artifact-diagnostics.toml")


class Refused(Exception):
    pass


def plan(path):
    """The planned crates, each (name, version), refusing a plan that is not
    a list of distinct, well-formed crates."""
    with open(path, encoding="utf-8") as handle:
        crates = json.load(handle)
    if not isinstance(crates, list):
        raise SystemExit("admit: the plan is not a list")
    out = []
    for crate in crates:
        name, version = crate.get("name"), crate.get("version")
        if not (isinstance(name, str) and NAME.fullmatch(name) and isinstance(version, str) and VERSION.fullmatch(version)):
            raise SystemExit(f"admit: malformed planned crate {crate!r}")
        out.append((name, version))
    if len({name for name, _ in out}) != len(out):
        raise SystemExit("admit: the plan names a crate twice")
    return out


def entries(directory):
    """The names in DIRECTORY with their lstat, links not followed."""
    return sorted((name, os.lstat(os.path.join(directory, name))) for name in os.listdir(directory))


def read(path, limit):
    """PATH's bytes, at most LIMIT of them, refusing a link (at open, so a link
    swapped in after the listing is refused too) or anything but a regular
    file; non-blocking, so a FIFO can never stall the merge."""
    try:
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    except OSError as error:
        raise Refused(f"{path}: cannot be opened as a file ({error.strerror})") from None
    try:
        if not stat.S_ISREG(os.fstat(fd).st_mode):
            raise Refused(f"{path}: not a regular file")
        data = b""
        while True:
            chunk = os.read(fd, min(1 << 20, limit + 1 - len(data)))
            if not chunk:
                return data
            data += chunk
            if len(data) > limit:
                raise Refused(f"{path}: over {limit} bytes")
    finally:
        os.close(fd)


def inspect(root, name, version):
    """The admitted files of the artifact at ROOT for NAME@VERSION, as
    (relative path, bytes), or Refused naming the first thing out of place."""
    spec = f"{name}@{version}"
    files, total = [], 0
    for entry, info in entries(root):
        path = os.path.join(root, entry)
        if entry == spec:
            if not stat.S_ISREG(info.st_mode):
                raise Refused(f"{spec}: the attempt is not a regular file")
            data = read(path, 16)
            if not SECONDS.fullmatch(data) or not 0 < int(data) <= MAX_SECONDS:
                raise Refused(f"{spec}: the attempt does not hold whole seconds in 1..{MAX_SECONDS}")
            files.append((spec, data))
        elif entry == name:
            if not stat.S_ISDIR(info.st_mode):
                raise Refused(f"{name}: the register is not a directory")
            for leaf, leaf_info in entries(path):
                if not stat.S_ISREG(leaf_info.st_mode):
                    raise Refused(f"{name}/{leaf}: not a regular file")
                if not FILE.fullmatch(leaf):
                    raise Refused(f"{name}/{leaf}: not a register file name")
                if len(files) >= MAX_FILES:
                    raise Refused(f"{name}: over {MAX_FILES} files")
                data = read(os.path.join(path, leaf), min(MAX_FILE, MAX_ARTIFACT - total))
                total += len(data)
                files.append((f"{name}/{leaf}", data))
        else:
            raise Refused(f"{entry}: not {spec}'s register or attempt")
    held = {path for path, _ in files}
    if spec not in held:
        raise Refused(f"{spec}: no attempt")
    if any(path.startswith(f"{name}/") for path in held):
        frontier = dict(files).get(f"{name}/frontier.toml")
        if frontier is None:
            raise Refused(f"{name}: a register without frontier.toml")
        first = frontier.split(b"\n", 1)[0].decode("utf-8", "replace")
        if f"`uorust crate {spec}`" not in first:
            raise Refused(f"{name}/frontier.toml: not written by `uorust crate {spec}`")
        for path, data in files:
            if path.endswith(".toml"):
                try:
                    tomllib.loads(data.decode("utf-8"))
                except (UnicodeDecodeError, tomllib.TOMLDecodeError, RecursionError) as error:
                    raise Refused(f"{path}: not TOML ({error.__class__.__name__})") from None
    return files


def admit(plan_path, artifacts, out, receipt_path):
    crates = plan(plan_path)
    planned = {f"crate-register-{name}" for name, _ in crates}
    present = {entry: info for entry, info in entries(artifacts)} if os.path.isdir(artifacts) else {}
    rows = []
    for entry in sorted(set(present) - planned):
        rows.append({"artifact": entry, "status": "refused", "reason": "an artifact for no planned crate"})
    os.makedirs(out, exist_ok=True)
    for name, version in crates:
        artifact = f"crate-register-{name}"
        row = {"name": name, "version": version, "artifact": artifact}
        if artifact not in present:
            row["status"] = "absent"
        elif not stat.S_ISDIR(present[artifact].st_mode):
            row.update(status="refused", reason="the artifact is not a directory")
        else:
            try:
                files = inspect(os.path.join(artifacts, artifact), name, version)
                for path, data in files:
                    target = os.path.join(out, path)
                    os.makedirs(os.path.dirname(target), exist_ok=True)
                    with open(target, "xb") as handle:
                        handle.write(data)
            # Anything one artifact makes go wrong refuses that artifact
            # alone: its own data can raise more than Refused (a recursion,
            # an exhausted memory, a vanished file), and no crate's admission
            # may depend on another's.
            except Exception as why:
                row.update(status="refused", reason=str(why) if isinstance(why, Refused) else f"{why.__class__.__name__}: {why}")
                shutil.rmtree(os.path.join(out, name), ignore_errors=True)
                with contextlib.suppress(FileNotFoundError):
                    os.remove(os.path.join(out, f"{name}@{version}"))
            else:
                listed = [{"path": path, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()} for path, data in files]
                manifest = "".join(f"{f['sha256']} {f['bytes']} {f['path']}\n" for f in listed)
                row.update(status="admitted", files=listed, manifest=hashlib.sha256(manifest.encode()).hexdigest())
        rows.append(row)
    receipt = {
        "schema": SCHEMA,
        "run": {key: os.environ.get(var) for key, var in (
            ("repository", "GITHUB_REPOSITORY"), ("workflow", "GITHUB_WORKFLOW_REF"), ("sha", "GITHUB_SHA"),
            ("run_id", "GITHUB_RUN_ID"), ("run_attempt", "GITHUB_RUN_ATTEMPT"))},
        "crates": rows,
    }
    with open(receipt_path, "w", encoding="utf-8") as handle:
        json.dump(receipt, handle, indent=1, sort_keys=True)
        handle.write("\n")
    counts = {status: sum(row["status"] == status for row in rows) for status in ("admitted", "refused", "absent")}
    print(f"admit: {counts['admitted']} admitted, {counts['refused']} refused, {counts['absent']} absent")
    for row in rows:
        if row["status"] == "refused":
            print(f"admit: refused {quote(row['artifact'])}: {quote(row['reason'])}")
        elif row["status"] == "admitted":
            print(f"admit: admitted {row['name']}@{row['version']}: {len(row['files'])} files, manifest {row['manifest']}")


def quote(text):
    """TEXT on one printable ASCII line: a name from an artifact can hold a
    newline, and a line it started with `::` would be a workflow command."""
    return text.encode("unicode_escape").decode("ascii").replace("::", ":\\:")


def refusal():
    with open(DIAGNOSTICS, "rb") as handle:
        rows = tomllib.load(handle)["refusal"]
    return next(row for row in rows if row["code"] == "CI_ARTIFACT_REFUSED")


def verdict(receipt_path):
    try:
        with open(receipt_path, encoding="utf-8") as handle:
            receipt = json.load(handle)
        if receipt.get("schema") != SCHEMA:
            raise ValueError(f"not a {SCHEMA}")
        refused = [row for row in receipt["crates"] if row["status"] == "refused"]
    # No receipt, or not this one: admission did not finish, so nothing it
    # would have refused can be said admitted.
    except (OSError, ValueError, KeyError, TypeError) as error:
        refused = [{"artifact": receipt_path, "reason": f"no admission receipt ({error.__class__.__name__})"}]
    if refused:
        row = refusal()
        print(json.dumps({"code": row["code"], "kind": row["kind"], "message": row["message"],
                          "refused": [{"artifact": r["artifact"], "reason": r["reason"]} for r in refused]}))
        return 1
    return 0


if __name__ == "__main__":
    command = sys.argv[1] if len(sys.argv) > 1 else ""
    # The planned names, one per line, only once the whole plan is well formed:
    # the merge's shell loop reads them, so a malformed name never reaches it.
    if command == "names" and len(sys.argv) == 3:
        print("\n".join(name for name, _ in plan(sys.argv[2])))
    elif command == "admit" and len(sys.argv) == 6:
        admit(*sys.argv[2:])
    elif command == "verdict" and len(sys.argv) == 3:
        sys.exit(verdict(sys.argv[2]))
    else:
        raise SystemExit(__doc__)
