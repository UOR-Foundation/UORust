#!/usr/bin/env python3
"""Qualification-only transparent, bounded LexLean observer."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import time


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def append_event(root, event):
    with (root / "trace.jsonl").open("a", encoding="utf-8") as stream:
        stream.write(json.dumps(event, sort_keys=True) + "\n")
        stream.flush()


def main():
    real = Path(os.environ["UORUST_QUAL_REAL_LEXLEAN"]).resolve(strict=True)
    args = sys.argv[1:]
    if args not in (["check", "src/Behavior.lex.tex", "--diagnostic-format", "json"],
                    ["verify", "src/Behavior.lex.tex", "--diagnostic-format", "json"]):
        os.execv(str(real), [str(real), *args])
    root = Path(os.environ["UORUST_QUAL_TRACE"]).resolve(strict=True)
    trial = Path.cwd()
    run = Path(tempfile.mkdtemp(prefix="call-", dir=root))
    start = time.time()
    budget = min(int(os.environ["UORUST_QUAL_PER_CALL_SECONDS"]),
                 int(float(os.environ["UORUST_QUAL_DEADLINE"]) - start))
    if not 1 <= budget <= 1200:
        append_event(root, {"event": "budget-exhausted", "call": run.name, "phase": args[0]})
        return 124
    inputs = {}
    for base, dirs, files in os.walk(trial):
        dirs[:] = sorted(d for d in dirs if d not in {".lexlean", ".git", "target"})
        for name in sorted(files):
            path = Path(base) / name
            if name == "uorust-proof-result.json":
                continue
            if not path.is_file() or path.is_symlink():
                raise RuntimeError(f"unexpected trial input: {path}")
            inputs[str(path.relative_to(trial))] = digest(path)
    for name in ("src/Behavior.lex.tex", "mir-candidates.toml"):
        source = trial / name
        if source.is_file():
            shutil.copyfile(source, run / source.name)
    meta = {"event": "start", "call": run.name, "phase": args[0], "utc_epoch": start,
            "budget_seconds": budget, "argv": args, "cwd": str(trial),
            "real_sha256": digest(real), "input_sha256": inputs}
    (run / "inputs.json").write_text(json.dumps(meta, sort_keys=True) + "\n")
    append_event(root, {k: v for k, v in meta.items() if k != "input_sha256"})
    child = None
    def interrupted(signum, frame):
        raise InterruptedError(f"signal {signum}")
    signal.signal(signal.SIGTERM, interrupted)
    signal.signal(signal.SIGINT, interrupted)
    reason = None
    with (run / "stdout.json").open("wb") as out, (run / "stderr.log").open("wb") as err:
        try:
            child = subprocess.Popen([str(real), *args], stdout=out, stderr=err,
                                     start_new_session=True)
            code = child.wait(timeout=budget)
        except (subprocess.TimeoutExpired, InterruptedError) as exc:
            reason = type(exc).__name__
            code = 124
            if child is not None:
                try:
                    os.killpg(child.pid, signal.SIGTERM)
                except ProcessLookupError:
                    pass
                try:
                    child.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    try:
                        os.killpg(child.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    child.wait()
                # A leader may exit while descendants remain in its group.
                try:
                    os.killpg(child.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
    end = {"event": "end", "call": run.name, "phase": args[0], "utc_epoch": time.time(),
           "elapsed_seconds": time.time() - start, "exit_code": code, "interrupted": reason,
           "stdout_sha256": digest(run / "stdout.json"), "stderr_sha256": digest(run / "stderr.log")}
    (run / "result.json").write_text(json.dumps(end, sort_keys=True) + "\n")
    append_event(root, end)
    if reason is not None or code < 0 or code in (124, 137, 143):
        # An incomplete process must never supply JSON that could be
        # interpreted as a semantic refusal or a successful proof.
        print("qualification: verifier interrupted; no complete receipt", file=sys.stderr)
        return 124
    with (run / "stdout.json").open("rb") as out:
        shutil.copyfileobj(out, sys.stdout.buffer)
    with (run / "stderr.log").open("rb") as err:
        shutil.copyfileobj(err, sys.stderr.buffer)
    return code


if __name__ == "__main__":
    sys.exit(main())
