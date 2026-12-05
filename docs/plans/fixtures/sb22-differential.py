"""Scratch-only SB-22 evidence collector; run inside the pinned SDK from repo root.

Usage: python3 docs/plans/fixtures/sb22-differential.py target/qual-sb22-differential
Requires an unused output directory under target/, pinned offline Cargo cache,
and exclusive access to the existing target build cache. Does not amend source,
register requirements, dispatch CI, or delete evidence. Review output before
acceptance: compiler guard shapes and verdict equivalence are not assumed.
"""
import difflib
import hashlib
import json
import os
from pathlib import Path
import stat
import subprocess
import sys

BASE = "2fd44db4d2e70bc3dc91886073b25a92877bfef1"
CANDIDATE = "59cbe77313f4200c568018f56ac77ba704f51924"
FIXTURE = """pub fn strict_stay(mut n: u8, x: bool) -> bool {
    while n < 10 { n += 1; } x
}
pub fn nonstrict_stay(mut n: u8, x: bool) -> bool {
    while n <= 10 { n += 1; } x
}
pub fn strict_exit(mut n: u8, x: bool) -> bool {
    loop { if n < 10 { break; } n -= 1; } x
}
pub fn nonstrict_exit(mut n: u8, x: bool) -> bool {
    loop { if n <= 10 { break; } n -= 1; } x
}
pub fn stuck(n: u8, mut x: bool) -> bool {
    while n > 0 { x = !x; } x
}
pub fn overflow(mut n: u8, mut x: u8) -> u8 {
    while n > 0 { n -= 1; x += 1; } x
}
pub fn scalar(mut n: u8) -> u8 { while n > 0 { n -= 1; } n }
pub fn threaded(mut n: u8, x: &mut u8) -> u8 {
    while n > 0 { n -= 1; *x = n; } *x
}
pub fn projected(mut n: u8, pair: (u8, bool)) -> bool {
    while n > pair.0 { n -= 1; } pair.1
}
"""
PROBE = r'''
//! Scratch-only SB-22 differential evidence probe.
use std::path::PathBuf;
use std::time::Instant;
use uorust::mir::{MirOptions, Trial};

#[test]
fn differential() {
    let fixture = PathBuf::from(std::env::var_os("SB22_FIXTURE").unwrap());
    let dumps = PathBuf::from(std::env::var_os("SB22_DUMPS").unwrap());
    let out = PathBuf::from(std::env::var_os("SB22_OUT").unwrap());
    let phase = std::env::var("SB22_PHASE").unwrap();
    let mut opts = uorust::Options {
        name: "sb22_differential".into(),
        last_modified: "2026-11-11T00:00:00Z".into(),
        advisories: None,
        mir: None,
        limits: None,
        embedding: None,
    };
    if phase == "dump" {
        uorust::mir::dump(&fixture, &dumps, &Default::default()).unwrap();
        return;
    }
    if phase == "prove" {
        let register = out.join("verdicts.toml");
        let summary = uorust::mir::prove(
            &fixture, &opts, &dumps, &register, &out.join("proof"), 1
        ).unwrap();
        println!("{summary:?}");
        opts.mir = Some(MirOptions {
            dumps,
            verdicts: uorust::mir::verdict::Verdicts::read(&register).unwrap(),
            trial: Trial::Off,
            learned: Default::default(),
        });
        let files = uorust::project_workspace(&fixture, &opts).unwrap();
        uorust::write(&out.join("admitted"), &files).unwrap();
        return;
    }
    opts.mir = Some(MirOptions {
        dumps,
        verdicts: Default::default(),
        trial: Trial::All,
        learned: Default::default(),
    });
    if phase == "project" {
        let files = uorust::project_workspace(&fixture, &opts).unwrap();
        uorust::write(&out.join("trial"), &files).unwrap();
        return;
    }
    assert_eq!(phase, "measure");
    std::hint::black_box(uorust::project_workspace(&fixture, &opts).unwrap());
    for sample in 0..5 {
        let start = Instant::now();
        std::hint::black_box(uorust::project_workspace(&fixture, &opts).unwrap());
        println!("projection_ns[{sample}]={}", start.elapsed().as_nanos());
    }
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    println!("{}", status.lines().find(|l| l.starts_with("VmHWM:")).unwrap());
}
'''


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def run(args, cwd, log, env):
    result = subprocess.run(args, cwd=cwd, env=env, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, check=False)
    log.write_bytes(result.stdout)
    log.with_suffix(log.suffix + ".exit").write_text(str(result.returncode) + "\n")
    if result.returncode:
        print(result.stdout.decode(errors="replace")[-12000:], file=sys.stderr)
        raise SystemExit(f"failed {args}: exit {result.returncode}; see {log}")
    return result.stdout.decode(errors="replace")


def verify_export(root, tree, sha, report, env, phase):
    """Verify the exported tracked bytes and executable modes against Git."""
    manifest = run(["git", "-c", f"safe.directory={root}", "ls-tree",
                    "-r", "-z", "--full-tree", sha], root,
                   report / (phase + "-tree.log"), env)
    count = 0
    for entry in manifest.split("\0"):
        if not entry:
            continue
        metadata, name = entry.split("\t", 1)
        mode, kind, expected = metadata.split()
        path = tree / name
        if kind != "blob":
            raise SystemExit(f"unsupported tracked object {kind}: {name}")
        if mode == "120000":
            if not path.is_symlink():
                raise SystemExit(f"missing tracked symlink: {name}")
            data = os.fsencode(os.readlink(path))
            actual = hashlib.sha1(b"blob " + str(len(data)).encode()
                                  + b"\0" + data).hexdigest()
        else:
            if path.is_symlink() or not path.is_file() or mode not in ("100644", "100755"):
                raise SystemExit(f"missing or unsupported tracked file: {name}")
            executable = bool(path.stat().st_mode & stat.S_IXUSR)
            if executable != (mode == "100755"):
                raise SystemExit(f"tracked mode mismatch: {name}")
            h = hashlib.sha1()
            h.update(b"blob " + str(path.stat().st_size).encode() + b"\0")
            with path.open("rb") as stream:
                for block in iter(lambda: stream.read(1024 * 1024), b""):
                    h.update(block)
            actual = h.hexdigest()
        if actual != expected:
            raise SystemExit(f"tracked blob mismatch: {name}: {actual} != {expected}")
        count += 1
    (report / (phase + "-verified.txt")).write_text(f"{sha}: {count} tracked blobs verified\n")


def main():
    root = Path.cwd().resolve()
    if len(sys.argv) not in (2, 3) or (len(sys.argv) == 3 and sys.argv[2] != "--paired"):
        raise SystemExit(__doc__ + "\nOptional --paired: same-revision unpacked control, not historical baseline.")
    paired = len(sys.argv) == 3
    out = (root / sys.argv[1]).resolve()
    if not out.is_relative_to(root / "target") or out == root / "target":
        raise SystemExit("output must be a new directory under target/")
    if os.environ.get("CARGO_NET_OFFLINE") != "true":
        raise SystemExit("set CARGO_NET_OFFLINE=true")
    out.mkdir(parents=True, exist_ok=False)
    (out / "comparison.json").write_text(json.dumps({
        "mode": "same-revision-packing-ablation" if paired else "historical",
        "historical_baseline": BASE,
        "candidate": CANDIDATE,
        "control_revision": CANDIDATE if paired else BASE,
        "historical_baseline_compared": not paired,
    }, indent=2) + "\n")
    env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"))
    run(["rustc", "-Vv"], root, out / "rustc.log", env)
    run(["cargo", "-V"], root, out / "cargo.log", env)
    for sha in (BASE, CANDIDATE):
        run(["git", "-c", f"safe.directory={root}", "cat-file", "-e",
             sha + "^{commit}"], root,
            out / (sha[:8] + ".identity.log"), env)
    fixture = out / "fixture"
    (fixture / "src").mkdir(parents=True)
    (fixture / "Cargo.toml").write_text(
        '[package]\nname = "sb22_differential"\nversion = "0.1.0"\n'
        'edition = "2021"\n[workspace]\n'
    )
    (fixture / "src/lib.rs").write_text(FIXTURE)
    run(["cargo", "generate-lockfile", "--offline"], fixture,
        out / "fixture-lock.log", env)
    (out / "fixture-digests.json").write_text(json.dumps({
        name: digest(fixture / name)
        for name in ("Cargo.toml", "Cargo.lock", "src/lib.rs")
    }, indent=2) + "\n")
    dumps = out / "shared-mir"
    control_label = "unpacked-control" if paired else "base"
    for label, sha in ((control_label, CANDIDATE if paired else BASE), ("candidate", CANDIDATE)):
        report = out / label
        report.mkdir()
        tree = out / (label + "-tree")
        # Read only from the original Git object store. All writes stay
        # beneath target/; the source .git may be owned by another UID.
        git = ["git", "-c", f"safe.directory={root}"]
        run(git + ["rev-parse", sha, sha + "^{tree}"], root,
            report / "revision.log", env)
        archive = report / "source.tar"
        run(git + ["archive", "--format=tar", f"--output={archive}", sha],
            root, report / "archive.log", env)
        (report / "archive.sha256").write_text(digest(archive) + "\n")
        tree.mkdir()
        run(["tar", "-xf", str(archive), "-C", str(tree)], root,
            report / "extract.log", env)
        verify_export(root, tree, sha, report, env, "before")
        lowered = tree / "crates/uorust/src/mir/lower.rs"
        original = None
        if paired and label == control_label:
            original = lowered.read_bytes()
            old = b"let packet_base = (params.len() > 1"
            new = b"let packet_base = (false && params.len() > 1"
            if original.count(old) != 1:
                raise SystemExit("packing eligibility anchor missing or ambiguous")
            patched = original.replace(old, new, 1)
            (report / "unpacked-control.patch").write_text("".join(difflib.unified_diff(
                original.decode().splitlines(keepends=True),
                patched.decode().splitlines(keepends=True),
                fromfile="a/crates/uorust/src/mir/lower.rs",
                tofile="b/crates/uorust/src/mir/lower.rs",
            )))
            (report / "control-source-digests.json").write_text(json.dumps({
                "original_sha256": hashlib.sha256(original).hexdigest(),
                "patched_sha256": hashlib.sha256(patched).hexdigest(),
            }, indent=2) + "\n")
            lowered.write_bytes(patched)
        probe = tree / "crates/uorust/tests/sb22_differential_probe.rs"
        if probe.exists():
            raise SystemExit("probe path already exists")
        probe.write_text(PROBE)
        (report / "input-digests.json").write_text(json.dumps({
            "sdk_lock": digest(tree / "prismpm.lock"),
            "probe": digest(probe),
        }, indent=2) + "\n")
        build = run([
            "cargo", "test", "-p", "uorust", "--test", "sb22_differential_probe",
            "--locked", "--offline", "--no-run", "--message-format=json"
        ], tree, report / "build.log", env)
        executables = []
        for line in build.splitlines():
            try:
                msg = json.loads(line)
            except json.JSONDecodeError:
                continue
            if (msg.get("reason") == "compiler-artifact"
                    and msg.get("target", {}).get("name") == "sb22_differential_probe"
                    and msg.get("executable")):
                executables.append(Path(msg["executable"]))
        if len(executables) != 1:
            raise SystemExit(f"ambiguous probe executable: {executables}")
        executable = executables[0]
        (report / "executable.sha256").write_text(digest(executable) + "\n")
        phase_env = dict(env, SB22_FIXTURE=str(fixture), SB22_DUMPS=str(dumps),
                         SB22_OUT=str(report))
        phases = (["dump"] if label == control_label else []) + ["project", "measure", "prove"]
        for phase in phases:
            run([str(executable), "--exact", "differential", "--nocapture"], tree,
                report / (phase + ".log"), dict(phase_env, SB22_PHASE=phase))
        # Evidence is deliberately retained; only remove our untracked probe.
        probe.unlink()
        if original is not None:
            if lowered.read_bytes() != patched:
                raise SystemExit("control source changed during execution")
            lowered.write_bytes(original)
        verify_export(root, tree, sha, report, env, "after")
    print(f"Raw evidence collected in {out}; compare trial/Behavior, candidate "
          "catalogues, verdicts, admitted frontier, and measure.log before disposition.")


if __name__ == "__main__":
    main()
