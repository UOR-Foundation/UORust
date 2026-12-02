#!/usr/bin/env bash
# SDK qualification of wip/agent4-mut-slice (UE-17) on main after E1 (#94).
# Run only through the serialized pinned-SDK runner, on the merge M of the new main into this branch:
#   qualify.sh <worktree> <M> mutq "T5=<semantic-agreement test>; BASE=<new main sha>; $(sed 1,5d docs/plans/ue17-mut-slice-qualify.sh)"
# See docs/plans/ue17-mut-slice-qualification.md for the obligations and the MIR-acquisition deviation.
set -uo pipefail
guard(){ a=$(df -Pk . | awk 'NR==2{print $4}'); echo "avail_kb=$a"; [ "$a" -gt 3145728 ] || { echo DISK_GUARD_ABORT; git checkout -- crates/uorust/src/mir/lower.rs; exit 90; }; }
st(){ echo "STEP $1 rc=$2 $(date -u +%FT%TZ)"; }
O=target/mutq; rm -rf $O; mkdir -p $O; guard
# start floor: 6 GB free (job B low-water was ~0.5 GB under a 6.8 GB start; vv needs ~1 GB more)
[ "$(df -Pk . | awk 'NR==2{print $4}')" -ge 6291456 ] || { echo START_DISK_BELOW_6GB; exit 91; }
BASE=${BASE:?set BASE to main after E1 lands (a sha M contains)}
SHARED='ty(b.strip_prefix("mut ").unwrap_or(b), self.cx.types)?;'; T1=a_call_passing_a_mut_borrow_to_a_macros_impl_lowers_ue_17; T3=a_mut_parameter_rebound_to_another_borrow_stays_residue_ue_17
T5=${T5:?set T5 to the semantic-agreement test name; the job does not run without it}
channel=$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)
# 1. the slice's tests, twice, and every mir:: lib test
for i in 1 2; do cargo test -q --locked -p uorust -- "$T1" "$T3" "$T5" > $O/tests-$i.log 2>&1; st tests-$i $?; tail -3 $O/tests-$i.log; done
cargo test -q --locked -p uorust --lib -- mir:: > $O/mir-tests.log 2>&1; st mir-tests $?; tail -3 $O/mir-tests.log
# 2. the plant: the Fun::shared fix reverted fails T1 for the mut-T reason (T3 still passes: a negative control)
[ "$(grep -cF "$SHARED" crates/uorust/src/mir/lower.rs)" = 1 ] || { echo PLANT_SITE_NOT_UNIQUE; exit 92; }
sed -i "s/ty(b.strip_prefix(\"mut \").unwrap_or(b), self.cx.types)?;/ty(b, self.cx.types)?;/" crates/uorust/src/mir/lower.rs; st plant-applied $?
cargo test -q --locked -p uorust --lib -- "$T3" > $O/plant-t3.log 2>&1; st plant-t3-negative-control $?   # expect rc=0
cargo test -q --locked -p uorust --lib -- "$T1" > $O/plant.log 2>&1; st plant $?   # expect rc=101
grep -a "the instance's name read as a type: mut u8\|test result" $O/plant.log
cargo test -q --locked -p uorust -- "$T5" > $O/plant-t5.log 2>&1; st plant-t5 $?   # expect rc=101: the forwarder does not translate (mut u8)
grep -a "does not translate\|mut u8\|test result" $O/plant-t5.log
cargo build -q --locked -p uorust; cp target/debug/uorust $O/uorust-before; st build-before $?
git checkout -- crates/uorust/src/mir/lower.rs; st plant-reverted $?
cargo build -q --locked -p uorust; cp target/debug/uorust $O/uorust-after; st build-after $?
guard
# 3. whole-core census, before and after, on a local dump (CI's MIR artifacts are not
#    reachable through the agent proxy; dump-lib.sh's flags reproduced the committed
#    register exactly for 5 modules in job a4-slice)
scripts/mir/dump-core.sh target/core-mir > $O/dump.log 2>&1; st dump $?; du -sh target/core-mir
guard
for v in before after; do
  rm -rf $O/core-$v; cp -r crates/uorust/core $O/core-$v
  timeout 3600 $O/uorust-$v core --mir target/core-mir --library target/rust-src-$channel/library --register $O/core-$v > $O/census-$v.log 2>&1; st census-$v $?; tail -2 $O/census-$v.log
done
# the census refuses a committed-translated body that is now residue (core_regressions); its
# summary line gives the whole-core count. Rows lack embedding/bridge stamps: count evidence,
# not a register to commit (the register lands through core.yml on main).
rm -f $O/uorust-before $O/uorust-after
# 4. UE-18 ratchet against the new main (E1)
timeout 2400 just ratchet "$BASE" > $O/ratchet.log 2>&1; st ratchet $?; tail -5 $O/ratchet.log
guard
# 5. certified versus hand-written: equal kappa (certify agree)
timeout 5400 just certified-gate $O/certified-gate > $O/certified-gate.log 2>&1; st certified-gate $?; cat $O/certified-gate/kappa.txt 2>/dev/null | tail -8
rm -rf $O/certified-gate/core-* $O/certified-gate/self-*
guard
# 6. full gate
timeout 5400 just vv > $O/vv.log 2>&1; st vv $?; tail -5 $O/vv.log
rm -rf target/core-mir; du -sh $O; guard
git status --porcelain | head
