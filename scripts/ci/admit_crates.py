"""Admit each crate shard's artifact into the merge, or refuse it (CI-03).

A crates shard builds a crate from crates.io, so its runner runs code nobody
here wrote, and its artifact is evidence only for the crate the run's plan
gave it. The merge used to download every artifact into one directory
(`merge-multiple`), where a shard could write another crate's register or
attempt seconds. Each artifact is now downloaded into its own directory, and
this admits from the artifact named for a planned crate only that crate's
register files and its own attempt, by an exact inventory, and copies only
those bytes into the merge's directory:

    python3 -I scripts/ci/admit_crates.py admit PLAN ARTIFACTS OUT RECEIPT JOBS
    python3 -I scripts/ci/admit_crates.py verdict RECEIPT PLAN

PLAN is the run's planned crates (the list job's JSON, each with `name` and
`version`). ARTIFACTS is one `download-artifact` of every `crate-register-*`
artifact: each in its own directory beside the plan's sentinel
`crate-register--plan`, or, when no shard uploaded, the sentinel's own file
alone (download-artifact puts a lone match at the top of its path); any
other layout refuses every crate. JOBS is every page of the jobs API's
listing of the latest execution of each job (`gh api --paginate --slurp`),
with its totals, job IDs, run, head and attempts.

Each planned crate is reconciled with its shard job `lift <name>@<version>`:

- **admitted:** its artifact holds exactly its inventory, with a register
  exactly when its lift succeeded, since the producer copies the register
  whenever the lift exits zero;
- **refused:** its artifact does not; or its upload step succeeded but no
  artifact arrived; or it has no completed shard job in the attempt;
- **absent:** its upload step did not succeed and no artifact arrived.

OUT receives `<name>/<file>.toml` and `<name>@<version>` for each admitted
crate, the layout `ledger.py record-crates` and the merge read. RECEIPT
records each crate's status, reason and shard conclusion, the SHA-256 of
every admitted file and of the crate's whole manifest, beside the run that
made it; each manifest digest is also printed for the run's summary, which
outlives the receipt artifact, and the admitted bytes themselves land in
git. `verdict` exits 1 with the modeled refusal CI_ARTIFACT_REFUSED when any
crate was refused, so the job ends red after the admitted crates land.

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
# A crates.io name starts with a letter, which keeps `crate-register--plan`,
# the plan's sentinel, from ever naming a crate.
NAME = re.compile(r"[A-Za-z][A-Za-z0-9_-]{0,63}")
SENTINEL, SENTINEL_FILE = "crate-register--plan", "plan-sentinel.json"
MAX_JOBS, MAX_PAGES = 4096, 64
# The shard steps whose conclusions are the producer's own evidence: the
# lift (its typed outcome) and the upload (whether an artifact was made).
LIFT_STEP = "Fetch, dump, translate and embed the crate through the locked SDK"
UPLOAD_STEP = "Keep the crate's register and its seconds"
STATUSES = {"admitted", "refused", "absent"}
HEX = re.compile(r"[0-9a-f]{64}")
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


def layout(artifacts, crates):
    """The downloaded artifacts by name. The plan's sentinel always matches
    the merge's download, so either it is a directory beside every shard's
    artifact, or, when no shard uploaded, its own file is all there is; any
    other layout cannot say which artifact is which crate's. Either way the
    sentinel must hold exactly this plan."""
    present = dict(entries(artifacts)) if os.path.isdir(artifacts) else {}
    if SENTINEL in present and stat.S_ISDIR(present[SENTINEL].st_mode):
        del present[SENTINEL]
        sentinel = os.path.join(artifacts, SENTINEL, SENTINEL_FILE)
    elif set(present) == {SENTINEL_FILE} and stat.S_ISREG(present[SENTINEL_FILE].st_mode):
        present, sentinel = {}, os.path.join(artifacts, SENTINEL_FILE)
    else:
        raise Refused("the download is neither the sentinel beside the artifacts nor the sentinel alone")
    try:
        held = json.loads(read(sentinel, 1 << 22))
    except ValueError:
        raise Refused("the sentinel is not the plan") from None
    if [(c.get("name"), c.get("version")) for c in held if isinstance(c, dict)] != crates or len(held) != len(crates):
        raise Refused("the sentinel is not this plan")
    return present


def shard_jobs(path):
    """Each job of the run, by name, from the jobs API's paginated listing
    of the latest execution of each job (`--paginate --slurp`: every page
    whole). Every page must state the same total and the pages must hold
    exactly that many distinct jobs, all of this run and this head; a job
    whose latest execution is an earlier attempt is carried forward, and
    marked so."""
    with open(path, encoding="utf-8") as handle:
        pages = json.load(handle)
    if not isinstance(pages, list) or not pages or len(pages) > MAX_PAGES:
        raise Refused("the jobs inventory is not a list of pages")
    totals = {page.get("total_count") if isinstance(page, dict) else None for page in pages}
    if len(totals) != 1 or not isinstance(next(iter(totals)), int):
        raise Refused(f"the pages disagree on the total: {sorted(map(str, totals))}")
    listed = [job for page in pages for job in (page.get("jobs") if isinstance(page.get("jobs"), list) else [None])]
    if len(listed) != next(iter(totals)) or len(listed) > MAX_JOBS:
        raise Refused(f"{len(listed)} jobs listed, {next(iter(totals))} counted")
    run, sha, attempt = os.environ.get("GITHUB_RUN_ID"), os.environ.get("GITHUB_SHA"), os.environ.get("GITHUB_RUN_ATTEMPT")
    jobs, ids = {}, set()
    for job in listed:
        if not isinstance(job, dict) or not isinstance(job.get("name"), str) or not isinstance(job.get("id"), int) \
                or not isinstance(job.get("run_attempt"), int):
            raise Refused("a job record is malformed")
        if job["id"] in ids or job["name"] in jobs:
            raise Refused(f"job {job['id']} ({job['name']!r}) is listed twice")
        ids.add(job["id"])
        if (run is not None and str(job.get("run_id")) != run) or (sha is not None and job.get("head_sha") != sha):
            raise Refused(f"job {job['id']} is not of this run and head")
        if attempt is not None and job["run_attempt"] > int(attempt):
            raise Refused(f"job {job['id']} is of a later attempt than this one")
        steps = job.get("steps") or []
        if not isinstance(steps, list) or any(not isinstance(st, dict) for st in steps):
            raise Refused(f"{job['name']}: its steps are malformed")
        step = {st.get("name"): st.get("conclusion") for st in steps}
        jobs[job["name"]] = {"status": job.get("status"), "conclusion": job.get("conclusion"),
                             "lift": step.get(LIFT_STEP), "upload": step.get(UPLOAD_STEP),
                             "attempt": job["run_attempt"],
                             "carried": attempt is not None and job["run_attempt"] != int(attempt)}
    return jobs


def digest(files):
    """SHA-256 over FILES' canonical listing, sorted by path."""
    listing = "".join(f"{f['sha256']} {f['bytes']} {f['path']}\n" for f in sorted(files, key=lambda f: f["path"]))
    return hashlib.sha256(listing.encode()).hexdigest()


def admit(plan_path, artifacts, out, receipt_path, jobs_path):
    crates = plan(plan_path)
    planned = {f"crate-register-{name}" for name, _ in crates}
    rows = []
    # Without a layout or the jobs' conclusions nothing can be said of any
    # crate: each is refused, none admitted, none taken for one that did not
    # build.
    try:
        present = layout(artifacts, crates)
        jobs = shard_jobs(jobs_path)
    except (Refused, OSError, ValueError) as why:
        present, jobs = None, None
        everything = f"{why.__class__.__name__}: {why}" if not isinstance(why, Refused) else str(why)
    for entry in sorted(set(present or {}) - planned):
        rows.append({"artifact": entry, "status": "refused", "reason": "an artifact for no planned crate"})
    os.makedirs(out, exist_ok=True)
    for name, version in crates:
        artifact = f"crate-register-{name}"
        row = {"name": name, "version": version, "artifact": artifact}
        job = None if jobs is None else jobs.get(f"lift {name}@{version}")
        if present is None:
            row.update(status="refused", reason=everything)
        elif job is None:
            row.update(status="refused", reason=f"no shard job lift {name}@{version} in this run")
        elif job["status"] != "completed":
            row.update(status="refused", reason=f"its shard job is {job['status']}, not completed")
        elif artifact not in present:
            # Absence needs the producer's own word: its upload step did not
            # succeed. A shard uploads whatever its build did (`if:
            # always()`), so a successful upload with no artifact is lost
            # evidence, and so is an upload step with no record at all.
            if job["upload"] == "success":
                row.update(status="refused", reason="its upload step succeeded but no artifact reached the merge")
            elif job["upload"] in ("failure", "cancelled", "skipped"):
                row.update(status="absent", shard=job["conclusion"], lift=job["lift"], upload=job["upload"],
                           attempt=job["attempt"], carried=job["carried"])
            else:
                row.update(status="refused", reason=f"no evidence of its upload step ({job['upload']!r})")
        elif job["upload"] != "success":
            # Its latest execution did not upload it: an earlier attempt's
            # artifact, not this evidence.
            row.update(status="refused", reason=f"an artifact its shard's latest upload step did not make (upload {job['upload']!r})")
        elif not stat.S_ISDIR(present[artifact].st_mode):
            row.update(status="refused", reason="the artifact is not a directory")
        else:
            try:
                files = inspect(os.path.join(artifacts, artifact), name, version)
                if job["lift"] != "success" and any(path.startswith(f"{name}/") for path, _ in files):
                    raise Refused(f"a register its lift did not produce (lift {job['lift']!r})")
                # The producer copies the register whenever the lift exits
                # zero, so a successful lift without one lost its output.
                if job["lift"] == "success" and not any(path.startswith(f"{name}/") for path, _ in files):
                    raise Refused("a successful lift without its register")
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
                register = [f for f in listed if f["path"].startswith(f"{name}/")]
                # The full manifest is the custody record; the register-only
                # digest is what two runs of one crate can agree on, since the
                # attempt's seconds differ between runs of the same output.
                row.update(status="admitted", files=listed, manifest=digest(listed),
                           kind="register-bearing" if register else "attempt-only",
                           register=digest(register) if register else None,
                           shard=job["conclusion"], lift=job["lift"], upload=job["upload"],
                           attempt=job["attempt"], carried=job["carried"])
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


RUN_KEYS = (("repository", "GITHUB_REPOSITORY"), ("workflow", "GITHUB_WORKFLOW_REF"), ("sha", "GITHUB_SHA"),
            ("run_id", "GITHUB_RUN_ID"), ("run_attempt", "GITHUB_RUN_ATTEMPT"))


def validate(receipt, crates):
    """Refused unless RECEIPT is exactly this run's admission of exactly the
    planned CRATES: what `admit` writes, re-derived rather than trusted."""
    if not isinstance(receipt, dict) or receipt.get("schema") != SCHEMA or set(receipt) != {"schema", "run", "crates"}:
        raise Refused(f"not exactly a {SCHEMA}")
    run = receipt["run"]
    if not isinstance(run, dict) or set(run) != {k for k, _ in RUN_KEYS}:
        raise Refused("its run identity is malformed")
    for key, var in RUN_KEYS:
        if os.environ.get(var) is not None and run[key] != os.environ[var]:
            raise Refused(f"its run {key} is not this run's")
    rows = receipt["crates"]
    if not isinstance(rows, list) or not rows:
        raise Refused("it records no crate")
    planned = {name: version for name, version in crates}
    seen = set()
    for row in rows:
        if not isinstance(row, dict) or row.get("status") not in STATUSES:
            raise Refused(f"a row's status is {row.get('status') if isinstance(row, dict) else row!r}")
        if "name" not in row:
            if row["status"] != "refused" or set(row) != {"artifact", "status", "reason"}:
                raise Refused("an unplanned artifact's row is not a refusal")
            continue
        name, version = row["name"], row.get("version")
        if planned.get(name) != version or name in seen:
            raise Refused(f"{name!r}@{version!r}: not a planned crate, or recorded twice")
        seen.add(name)
        if row.get("artifact") != f"crate-register-{name}":
            raise Refused(f"{name}: the artifact name is not its own")
        base = {"name", "version", "artifact", "status"}
        if row["status"] == "refused":
            if set(row) != base | {"reason"} or not isinstance(row["reason"], str):
                raise Refused(f"{name}: a refused row is malformed")
        elif row["status"] == "absent":
            if set(row) != base | {"shard", "lift", "upload", "attempt", "carried"} or row["upload"] not in ("failure", "cancelled", "skipped"):
                raise Refused(f"{name}: an absent row has no evidence its upload did not succeed")
        else:
            if set(row) != base | {"files", "manifest", "kind", "register", "shard", "lift", "upload", "attempt", "carried"} \
                    or not isinstance(row["files"], list):
                raise Refused(f"{name}: an admitted row is malformed")
            if row["upload"] != "success":
                raise Refused(f"{name}: admitted without its upload step's success")
            paths = set()
            for f in row["files"]:
                if not isinstance(f, dict) or set(f) != {"path", "bytes", "sha256"} or not isinstance(f["path"], str) \
                        or not isinstance(f["bytes"], int) or isinstance(f["bytes"], bool) or f["bytes"] < 0 \
                        or not isinstance(f["sha256"], str) or not HEX.fullmatch(f["sha256"]):
                    raise Refused(f"{name}: a file record is malformed")
                path = f["path"]
                if path in paths or not (path == f"{name}@{version}" or (path.startswith(f"{name}/") and FILE.fullmatch(path[len(name) + 1:]))):
                    raise Refused(f"{name}: {path!r} is repeated or not its own")
                paths.add(path)
            register = [f for f in row["files"] if f["path"] != f"{name}@{version}"]
            if f"{name}@{version}" not in paths:
                raise Refused(f"{name}: an admitted row without its attempt")
            if register and f"{name}/frontier.toml" not in paths:
                raise Refused(f"{name}: a register without frontier.toml")
            if register and row["lift"] != "success":
                raise Refused(f"{name}: a register without its lift's success")
            if not register and row["lift"] == "success":
                raise Refused(f"{name}: a successful lift without its register")
            if row["manifest"] != digest(row["files"]) or row["register"] != (digest(register) if register else None) \
                    or row["kind"] != ("register-bearing" if register else "attempt-only"):
                raise Refused(f"{name}: its digests or kind are not its files'")
    missing = sorted(set(planned) - seen)
    if missing:
        raise Refused(f"no row for {missing}")


def classify(receipt_path, plan_path):
    """Only a valid receipt can yield a typed partial refusal."""
    crates = plan(plan_path)
    with open(receipt_path, encoding="utf-8") as handle:
        receipt = json.load(handle)
    validate(receipt, crates)
    return "REFUSED" if any(row["status"] == "refused" for row in receipt["crates"]) else "CLEAR"


def verdict(receipt_path, plan_path):
    try:
        crates = plan(plan_path)
        with open(receipt_path, encoding="utf-8") as handle:
            receipt = json.load(handle)
        validate(receipt, crates)
        refused = [row for row in receipt["crates"] if row["status"] == "refused"]
    # No receipt, or not exactly this run's: nothing it would have refused can
    # be said admitted.
    except (OSError, ValueError, Refused, SystemExit) as error:
        refused = [{"artifact": receipt_path, "reason": f"no valid admission receipt ({error.__class__.__name__}: {error})"}]
    if refused:
        row = refusal()
        print(json.dumps({"code": row["code"], "kind": row["kind"], "message": row["message"],
                          "refused": [{"artifact": quote(r["artifact"]), "reason": quote(r["reason"])} for r in refused]}))
        return 1
    return 0


if __name__ == "__main__":
    command = sys.argv[1] if len(sys.argv) > 1 else ""
    if command == "admit" and len(sys.argv) == 7:
        admit(*sys.argv[2:])
    elif command == "classify" and len(sys.argv) == 4:
        print(classify(sys.argv[2], sys.argv[3]))
    elif command == "verdict" and len(sys.argv) == 4:
        sys.exit(verdict(sys.argv[2], sys.argv[3]))
    else:
        raise SystemExit(__doc__)
