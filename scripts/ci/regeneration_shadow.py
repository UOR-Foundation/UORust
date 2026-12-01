"""Shadow observation of generate's regeneration decision (CI-05, #28).

Every writer still runs. Before them, `observe` binds what the writers read:

- the checkout's commit and tree;
- the brand authority: the locked commit, the files' digests and the lock,
  checked against the website's main by exact ref;
- the committed outputs, as the index's mode and blob for every path under
  the written pathspecs;
- the SDK image and the runner's platform;
- the recipe: the Justfile, the workflow, the scripts and the locks the
  writers run through.

It then fetches the latest prior completed generate run's receipt, checked
against that run's own API metadata, and records what the CI Guard
regeneration kernel (`decide`, below) would have chosen: SHADOW_ELIGIBLE (an
exact verified fixed point that could have been skipped) or FULL. After the
writers, `record` classifies what they actually did (VERIFIED_NOOP, CHANGED,
FAILED, or UNRESOLVED when main moved or could not be read), writes this run's receipt for the next run, and flags a false
eligible prediction: a skip that would have lost a change.

    python3 -I scripts/ci/regeneration_shadow.py observe OUT WRITTEN...
    python3 -I scripts/ci/regeneration_shadow.py record OBSERVATION OUT BASE WRITER_OUTCOME WRITTEN...

The prediction never suppresses anything: no step reads it. A shadow skip
prediction is not a saving, and until #47 lets the writers' outputs land,
every run changes something and every prediction is FULL.

The kernel below is the handoff's offline policy, unchanged.
- Source: `uorust-ci-adapters/integration/regeneration/regeneration.py` in
  `docs/ci-guard-handoff/uorust-ci-adapters.zip`, branch
  `handoff/ci-guard-28-20261129` at `d90abac0`; archive sha256
  `e25d4024…cbd3e`.
- Its tests are ported to test_regeneration_shadow.py.
"""
from dataclasses import asdict, dataclass
import hashlib
import json
import os
import re
import subprocess
import sys


# ------------------------------------------------------------ the kernel
def hexid(value, size):
    return type(value) is str and re.fullmatch(f'[0-9a-f]{{{size}}}', value) is not None


@dataclass(frozen=True)
class Identity:
    repository: str
    ref: str
    head: str
    tree: str
    authority_head: str
    authority_files: str
    authority_lock: str
    output_manifest: str
    sdk_platform: str
    recipe: str

    def valid(self):
        return (self.repository == 'UOR-Foundation/UORust'
                and self.ref == 'refs/heads/main'
                and all(hexid(getattr(self, f), 40) for f in ('head', 'tree', 'authority_head'))
                and all(hexid(getattr(self, f), 64) for f in ('authority_files', 'authority_lock', 'output_manifest', 'sdk_platform', 'recipe')))


@dataclass(frozen=True)
class Receipt:
    identity: Identity
    run_id: int
    attempt: int
    outcome: str
    completed_writers: tuple
    dispatch_pending: bool


WRITERS = ('fmt', 'self-model-write', 'fixtures', 'prove-fixture', 'prove', 'register', 'model-write')


@dataclass(frozen=True)
class Observation:
    identity: Identity
    event: str
    checkout_clean: bool
    authority_verified: bool
    authority_accepted: bool
    actual_main_before: str
    actual_main_after: str
    latest_run_id: int
    latest_attempt: int
    latest_conclusion: str
    producer_authenticated: bool
    receipt_verified: bool
    output_verified: bool
    no_pending_delivery: bool


def decide(obs, receipt):
    """Return SHADOW_ELIGIBLE or FULL with a reason. Never grants merge acceptance."""
    if not isinstance(obs, Observation) or not isinstance(obs.identity, Identity) or not obs.identity.valid():
        return 'FULL', 'invalid observation identity'
    if obs.event != 'schedule':
        return 'FULL', 'manual, push, or other event'
    if obs.checkout_clean is not True or obs.authority_verified is not True or obs.authority_accepted is not True:
        return 'FULL', 'unverified checkout or authority'
    if obs.actual_main_before != obs.identity.head or obs.actual_main_after != obs.identity.head:
        return 'FULL', 'main moved or unresolved'
    if obs.latest_conclusion != 'success' or type(obs.latest_run_id) is not int or obs.latest_run_id <= 0 or type(obs.latest_attempt) is not int or obs.latest_attempt <= 0:
        return 'FULL', 'latest prior attempt not successfully completed'
    if not isinstance(receipt, Receipt) or not isinstance(receipt.identity, Identity) or not receipt.identity.valid():
        return 'FULL', 'no valid receipt'
    if obs.producer_authenticated is not True or obs.receipt_verified is not True or obs.output_verified is not True:
        return 'FULL', 'untrusted producer, receipt or output'
    if type(receipt.run_id) is not int or type(receipt.attempt) is not int or (receipt.run_id, receipt.attempt) != (obs.latest_run_id, obs.latest_attempt):
        return 'FULL', 'receipt is not latest prior attempt'
    if receipt.identity != obs.identity:
        return 'FULL', 'input or output identity differs'
    if receipt.completed_writers != WRITERS or receipt.outcome != 'VERIFIED_NOOP':
        return 'FULL', 'no exact-head full fixed-point evidence'
    if receipt.dispatch_pending is not False or obs.no_pending_delivery is not True:
        return 'FULL', 'delivery or continuation unresolved'
    return 'SHADOW_ELIGIBLE', 'exact-head verified fixed point; no pending work'


# ------------------------------------------------------------ the adapter
SCHEMA = "uor/regeneration-shadow/1"
WORKFLOW = ".github/workflows/generate.yml"
ARTIFACT = "regeneration-shadow"
AUTHORITY_LOCK = "brand/foundation.lock"
AUTHORITY_DIR = "brand/foundation"
# What the writers run through: a change to any of these can change what
# they write, so each is part of the recipe identity.
RECIPE = ("Justfile", WORKFLOW, "scripts/ci/generate-loop.sh", "scripts/ci/push.sh", "scripts/ci/sdk.sh",
          "scripts/experience/authority.py", "scripts/experience/experience.py", "prismpm.lock", "rust-toolchain.toml")


def run(*args, check=True):
    result = subprocess.run(args, capture_output=True, text=True)
    if check and result.returncode != 0:
        raise RuntimeError(f"{args[0]} {args[1] if len(args) > 1 else ''} failed (exit {result.returncode})")
    return result.stdout


def sha256(data):
    return hashlib.sha256(data if isinstance(data, bytes) else data.encode()).hexdigest()


def remote_head(url, ref="refs/heads/main"):
    """The exact ref's commit, or None: `ls-remote` matches by tail."""
    for line in run("git", "ls-remote", url, ref, check=False).splitlines():
        sha, name = line.split("\t", 1)
        if name == ref and hexid(sha, 40):
            return sha
    return None


def identity(written):
    """What the writers read and the outputs as committed, from the
    checkout, before any writer runs."""
    with open(AUTHORITY_LOCK, "rb") as handle:
        lock_bytes = handle.read()
    lock = json.loads(lock_bytes)
    files = json.dumps(sorted((f["path"], f["sha256"]) for f in lock["files"]), separators=(",", ":"))
    index = run("git", "ls-files", "-s", "-z", "--", *written)
    recipe = "".join(f"{path}\0{sha256(open(path, 'rb').read()) if os.path.isfile(path) else 'absent'}\n" for path in RECIPE)
    with open("prismpm.lock", encoding="utf-8") as handle:
        image = re.search(r'"sdk_image":"([^"]+)"', handle.read()).group(1)
    platform = f"{image}\n{os.environ.get('RUNNER_OS', '')}\n{os.environ.get('RUNNER_ARCH', os.uname().machine)}"
    return Identity(
        repository=os.environ.get("GITHUB_REPOSITORY", ""), ref=os.environ.get("GITHUB_REF", ""),
        head=run("git", "rev-parse", "HEAD").strip(), tree=run("git", "rev-parse", "HEAD^{tree}").strip(),
        authority_head=lock["source"]["commit"], authority_files=sha256(files), authority_lock=sha256(lock_bytes),
        output_manifest=sha256(index), sdk_platform=sha256(platform), recipe=sha256(recipe))


def authority_checked(lock):
    """The committed authority files are the lock's, and the website's main
    is still the locked commit, so its files are the locked files."""
    for f in lock["files"]:
        path = os.path.join(AUTHORITY_DIR, f["path"])
        if not os.path.isfile(path) or sha256(open(path, "rb").read()) != f["sha256"]:
            return False
    return remote_head(f"https://github.com/{lock['source']['repository']}.git") == lock["source"]["commit"]


def prior_run(repository, current_id):
    """The latest completed generate run on main before this one, from the
    provider's own listing, or None."""
    listed = json.loads(run("gh", "api", f"repos/{repository}/actions/workflows/generate.yml/runs?branch=main&status=completed&per_page=20"))
    for r in listed.get("workflow_runs", []):
        if str(r.get("id")) != str(current_id):
            return r
    return None


def receipt_from(path):
    """A Receipt from a prior run's receipt file, or None when it is not
    exactly one."""
    try:
        with open(path, encoding="utf-8") as handle:
            document = json.load(handle)
        if document.get("schema") != SCHEMA or set(document["receipt"]) != {"identity", "run_id", "attempt", "outcome", "completed_writers", "dispatch_pending"}:
            return None
        r = document["receipt"]
        return Receipt(Identity(**r["identity"]), r["run_id"], r["attempt"], r["outcome"], tuple(r["completed_writers"]), r["dispatch_pending"])
    except (OSError, ValueError, TypeError, KeyError):
        return None


def observe(out, written):
    repository = os.environ.get("GITHUB_REPOSITORY", "")
    # Main is read before the inputs are bound and again after the prior
    # receipt is fetched: two reads, so a move between them is seen.
    main_before = remote_head(f"https://github.com/{repository}.git")
    current = identity(written)
    with open(AUTHORITY_LOCK, encoding="utf-8") as handle:
        lock = json.load(handle)
    verified = authority_checked(lock)
    prior = prior_run(repository, os.environ.get("GITHUB_RUN_ID"))
    receipt, authenticated = None, False
    if prior is not None:
        target = os.path.join(out, "prior")
        fetched = subprocess.run(["gh", "run", "download", str(prior["id"]), "--repo", repository, "--name", ARTIFACT, "--dir", target],
                                 capture_output=True, text=True)
        if fetched.returncode == 0:
            receipt = receipt_from(os.path.join(target, "receipt.json"))
        # The producer is the provider's word about the run the receipt came
        # from, never the receipt's own: this workflow, on main, its head,
        # its run and attempt.
        authenticated = (receipt is not None and prior.get("path") == WORKFLOW and prior.get("head_branch") == "main"
                         and (prior.get("repository") or {}).get("full_name") == repository
                         and receipt.run_id == prior.get("id") and receipt.attempt == prior.get("run_attempt")
                         and receipt.identity.head == prior.get("head_sha"))
    main_after = remote_head(f"https://github.com/{repository}.git")
    observation = Observation(
        identity=current, event=os.environ.get("GITHUB_EVENT_NAME", ""),
        checkout_clean=run("git", "status", "--porcelain").strip() == "",
        authority_verified=verified, authority_accepted=verified,
        actual_main_before=main_before or "", actual_main_after=main_after or "",
        latest_run_id=prior["id"] if prior else 0, latest_attempt=prior.get("run_attempt", 0) if prior else 0,
        latest_conclusion=(prior or {}).get("conclusion") or "",
        producer_authenticated=authenticated, receipt_verified=receipt is not None,
        output_verified=receipt is not None and hexid(receipt.identity.output_manifest, 64),
        no_pending_delivery=receipt is not None and receipt.dispatch_pending is False)
    prediction, reason = decide(observation, receipt)
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "observation.json"), "w", encoding="utf-8") as handle:
        json.dump({"schema": SCHEMA, "observation": asdict(observation), "prior_receipt": asdict(receipt) if receipt else None,
                   "prediction": prediction, "reason": reason}, handle, indent=1, sort_keys=True)
    # What the prior receipt established, whatever the prediction: a push
    # is FULL by event before the receipt is weighed, so the receipt's own
    # evidence is printed to be observable on every run.
    evidence = (f"prior run {int(prior['id'])} attempt {int(prior.get('run_attempt') or 0)}: receipt "
                f"{'verified' if receipt is not None else 'not verified'}, producer "
                f"{'authenticated' if authenticated else 'not authenticated'}") if prior else "no prior run"
    print(f"shadow: {prediction}: {reason}; {evidence} (every writer still runs)")


def record(observation_path, out, base, writer_outcome, written):
    """What the writers did on this run, beside what the shadow predicted,
    and this run's receipt for the next one. Reads the main ref again: a
    main that moved meanwhile is a run the prediction could not have
    covered."""
    with open(observation_path, encoding="utf-8") as handle:
        document = json.load(handle)
    head = run("git", "rev-parse", "HEAD").strip()
    dirty = run("git", "status", "--porcelain", "--", *written).strip() != ""
    main_after = remote_head(f"https://github.com/{os.environ.get('GITHUB_REPOSITORY', '')}.git") or ""
    observed = document["observation"]["identity"]
    moved = main_after != observed["head"]
    if head != base or dirty:
        outcome = "CHANGED"
    elif writer_outcome != "success":
        outcome = "FAILED"
    elif moved:
        # The writers left nothing, but main moved or could not be read:
        # no fixed point of the observed head is established.
        outcome = "UNRESOLVED"
    else:
        outcome = "VERIFIED_NOOP"
    receipt = {"identity": observed, "run_id": int(os.environ.get("GITHUB_RUN_ID", "0") or 0),
               "attempt": int(os.environ.get("GITHUB_RUN_ATTEMPT", "0") or 0), "outcome": outcome,
               # Only a successful writer step completed all seven writers;
               # a change before a failure is not a completion.
               "completed_writers": list(WRITERS) if writer_outcome == "success" else [],
               "dispatch_pending": outcome != "VERIFIED_NOOP"}
    # Conservative: any eligible prediction on a run that is not a verified
    # noop, an unresolved one included, counts against suppression.
    false_eligible = document["prediction"] == "SHADOW_ELIGIBLE" and outcome != "VERIFIED_NOOP"
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "receipt.json"), "w", encoding="utf-8") as handle:
        json.dump({"schema": SCHEMA, "receipt": receipt, "prediction": document["prediction"], "reason": document["reason"],
                   "actual": outcome, "false_eligible": false_eligible, "main_moved": moved}, handle, indent=1, sort_keys=True)
    print(f"shadow: predicted {document['prediction']}, writers {outcome}" + (", main moved" if moved else ""))
    if false_eligible:
        # A skip here would have lost a change: the evidence that blocks
        # any suppression, said loudly but without failing the writers.
        print(f"::warning::regeneration shadow: a SHADOW_ELIGIBLE prediction would have skipped a {outcome} run")
    return 0


if __name__ == "__main__":
    command = sys.argv[1] if len(sys.argv) > 1 else ""
    if command == "observe" and len(sys.argv) >= 4:
        observe(sys.argv[2], sys.argv[3:])
    elif command == "record" and len(sys.argv) >= 7:
        sys.exit(record(sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5], sys.argv[6:]))
    else:
        raise SystemExit(__doc__)
