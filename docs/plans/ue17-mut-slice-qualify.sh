#!/usr/bin/env bash
# SDK qualification of wip/agent4-mut-slice (UE-17) on main after E1 (#94). Every step enforces its expected result.
# Run only through the serialized pinned-SDK runner, on the merge M of the new main into this branch:
#   qualify.sh <worktree> <M> mutq "T5=a_translated_mut_forwarder_agrees_with_the_by_value_impl_ue_17; BASE=<new main sha>; $(sed 1,5d docs/plans/ue17-mut-slice-qualify.sh)"
# See docs/plans/ue17-mut-slice-qualification.md for the obligations and the MIR provenance rule.
set -uo pipefail
LOWER=crates/uorust/src/mir/lower.rs
# Restore only our own planted edit, never a pre-existing worktree edit.
plant_armed=0
restore_plant(){
  if [ "$plant_armed" = 1 ]; then
    git checkout -- "$LOWER" || { echo "QUALIFY_FAIL: could not restore planted source" >&2; return 1; }
    plant_armed=0
  fi
}
trap 'rc=$?; restore_plant || rc=1; exit "$rc"' EXIT
st(){ echo "STEP $1 rc=$2 $(date -u +%FT%TZ)"; }
fail(){ echo "QUALIFY_FAIL: $*"; exit 1; }
guard(){ a=$(df -Pk . | awk 'NR==2{print $4}'); echo "avail_kb=$a"; [ "$a" -gt 3145728 ] || { echo DISK_GUARD_ABORT; exit 90; }; }
# expect STEP WANT_RC GOT_RC
expect(){ st "$1" "$3"; [ "$3" = "$2" ] || fail "$1: rc $3, expected $2"; }
# A named test ran and passed: exactly one test filtered, `test result: ok. 1 passed`.
passed(){ grep -aqE '^test result: ok\. 1 passed; 0 failed' "$2" || fail "$1: the test did not run and pass once ($(grep -a 'test result' "$2" | tr '\n' ' '))"; }
# A named test ran and failed: `test result: FAILED. 0 passed; 1 failed`.
failed(){ grep -aqE '^test result: FAILED\. 0 passed; 1 failed' "$2" || fail "$1: the test did not run and fail once ($(grep -a 'test result' "$2" | tr '\n' ' '))"; }
need(){ grep -aqF -- "$2" "$3" || fail "$1: no \`$2\` in $3"; }
status=$(git status --porcelain) || fail "cannot inspect tree at start"
[ -z "$status" ] || fail "the tree is not clean at the start"
# start floor: 6 GB free (job a4-slice's low-water was ~0.5 GB under a 6.8 GB start; vv needs ~1 GB more)
[ "$(df -Pk . | awk 'NR==2{print $4}')" -ge 6291456 ] || { echo START_DISK_BELOW_6GB; exit 91; }

BASE=${BASE:?set BASE to main after E1 lands (a sha M contains)}
T5=${T5:?set T5 to the semantic-agreement test name; the job does not run without it}
[ "$T5" = a_translated_mut_forwarder_agrees_with_the_by_value_impl_ue_17 ] || fail "T5 is $T5"
O=target/mutq; rm -rf "$O" && mkdir -p "$O" || fail "cannot prepare qualification scratch"; guard
T1=mir::lower::tests::a_call_passing_a_mut_borrow_to_a_macros_impl_lowers_ue_17
T3=mir::lower::tests::a_mut_parameter_rebound_to_another_borrow_stays_residue_ue_17
SHARED='ty(b.strip_prefix("mut ").unwrap_or(b), self.cx.types)?;'
channel=$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)
lib(){ cargo test -q --locked -p uorust --lib -- --exact "$1"; }
t5(){ cargo test -q --locked -p uorust --test engine -- --exact "$T5"; }
# 1. the slice's tests, each by its exact path, twice; then every mir:: lib test
for i in 1 2; do
  lib "$T1" > $O/t1-$i.log 2>&1; expect t1-$i 0 $?; passed t1-$i $O/t1-$i.log
  lib "$T3" > $O/t3-$i.log 2>&1; expect t3-$i 0 $?; passed t3-$i $O/t3-$i.log
  t5 > $O/t5-$i.log 2>&1; expect t5-$i 0 $?; passed t5-$i $O/t5-$i.log
done
cargo test -q --locked -p uorust --lib -- mir:: > $O/mir-tests.log 2>&1; expect mir-tests 0 $?
grep -aqE '^test result: ok\. [1-9][0-9]* passed; 0 failed' $O/mir-tests.log || fail "mir-tests: no passing run"
# 2. the plant: the Fun::shared fix reverted
[ "$(grep -cF "$SHARED" "$LOWER")" = 1 ] || fail "PLANT_SITE_NOT_UNIQUE"
plant_armed=1
sed -i "s/ty(b.strip_prefix(\"mut \").unwrap_or(b), self.cx.types)?;/ty(b, self.cx.types)?;/" "$LOWER"; expect plant-applied 0 $?
[ "$(grep -cF "$SHARED" "$LOWER")" = 0 ] || fail "the plant did not apply"
lib "$T3" > $O/plant-t3.log 2>&1; expect plant-t3-negative-control 0 $?; passed plant-t3 $O/plant-t3.log
lib "$T1" > $O/plant-t1.log 2>&1; expect plant-t1 101 $?; failed plant-t1 $O/plant-t1.log
need plant-t1 "the instance's name read as a type: mut u8" $O/plant-t1.log
t5 > $O/plant-t5.log 2>&1; expect plant-t5 101 $?; failed plant-t5 $O/plant-t5.log
need plant-t5 "the forwarder does not translate" $O/plant-t5.log
need plant-t5 "mut u8" $O/plant-t5.log
cargo build -q --locked -p uorust > $O/build-before.log 2>&1; expect build-before 0 $?; cp target/debug/uorust $O/uorust-before
restore_plant; expect plant-reverted 0 $?
[ "$(grep -cF "$SHARED" "$LOWER")" = 1 ] || fail "the fix is not restored"
cargo build -q --locked -p uorust > $O/build-after.log 2>&1; expect build-after 0 $?; cp target/debug/uorust $O/uorust-after
guard
# 3. whole-core census, before and after. ADVISORY: a local dump (CI's MIR artifacts are not reachable
#    through the agent proxy). Canonical counts come from CI-produced MIR (core.yml); see the plan.
scripts/mir/dump-core.sh target/core-mir > $O/dump.log 2>&1; expect dump 0 $?; du -sh target/core-mir
guard
for v in before after; do
  rm -rf $O/core-$v; cp -r crates/uorust/core $O/core-$v
  timeout 3600 $O/uorust-$v core --mir target/core-mir --library target/rust-src-$channel/library --register $O/core-$v > $O/census-$v.log 2>&1
  expect census-$v 0 $?   # rc 0 also means its own regression refusal (core_regressions) passed
  line=$(grep -aE '^core: [0-9]+ of [0-9]+ bodies translated in [0-9]+ modules' $O/census-$v.log | tail -1)
  [ -n "$line" ] || fail "census-$v: no whole-core count"
  echo "COUNT $v: $line"
done
rm -f $O/uorust-before $O/uorust-after
# No κ translated in the committed register, or before the fix, is anything but translated after it.
python3 -I - crates/uorust/core $O/core-before $O/core-after <<'PY' || fail "census: regressions"
import os, re, sys
def translated(d):
    out = set()
    for n in os.listdir(d):
        if not n.endswith(".toml") or n in ("frontier.toml", "retracted.toml"):
            continue
        for block in open(os.path.join(d, n), encoding="utf-8").read().split("[[fn]]")[1:]:
            k = re.search(r'^kappa = "([0-9a-f]{64})"', block, re.M)
            s = re.search(r'^status = "([a-z]+)"', block, re.M)
            if k and s and s.group(1) == "translated":
                out.add(k.group(1))
    return out
committed, before, after = (translated(d) for d in sys.argv[1:4])
lost = sorted((committed | before) - after)
print(f"TRANSLATED committed={len(committed)} before={len(before)} after={len(after)} gained={len(after - before)} lost={len(lost)}")
for k in lost[:20]:
    print("LOST", k)
sys.exit(1 if lost or not after else 0)
PY
st census-regressions 0
# 4. UE-18 ratchet against the new main (E1)
timeout 2400 just ratchet "$BASE" > $O/ratchet.log 2>&1; expect ratchet 0 $?; tail -5 $O/ratchet.log
guard
# 5. certified versus hand-written: `certify agree` refuses unequal κ; kappa.txt must be written
timeout 5400 just certified-gate $O/certified-gate > $O/certified-gate.log 2>&1; expect certified-gate 0 $?
[ -s $O/certified-gate/kappa.txt ] || fail "certified-gate: no kappa.txt"; tail -8 $O/certified-gate/kappa.txt
rm -rf $O/certified-gate/core-* $O/certified-gate/self-*
guard
# 6. full gate
timeout 5400 just vv > $O/vv.log 2>&1; expect vv 0 $?; tail -5 $O/vv.log
rm -rf target/core-mir; du -sh $O; guard
status=$(git status --porcelain) || fail "cannot inspect tree at end"
[ -z "$status" ] || { printf "%s\n" "$status" | head; fail "the tree is not clean at the end"; }
echo QUALIFY_OK
