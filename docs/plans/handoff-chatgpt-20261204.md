# Custody handoff: accel-1 staging (2026-12-04)

Single-writer custody of `integration/accel-1` passes from this Claude
session to the next executor (ChatGPT-first). As of this commit, the
Claude session writes nothing further to `integration/accel-1` or to
the `handoff/*` branches. Every running lane was stopped. **No
measurement or build is running** (all flock waiters, cargo and uorust
processes were terminated). The governance in force is unchanged:
AGENTS.md, VERIFICATION.md, the ledger (section 7, D-1204-1..31), the
ratchet exception inventory and the template-locked files.

## 1. Heads

| Ref | SHA | Content |
|---|---|---|
| main (base) | f4332bf0 | last admitted main |
| integration/accel-1 (staging) | this commit; code head 3134bb86 | all integrated work below |
| handoff/port-a2-sb43 | 55f8ba93 | SB-43 WIP (unverified) on 3134bb86 |
| handoff/port-b-sb22-sb30-31 | ef925402 | 675e4105 SB-22 (committed, gated by lane), then WIP for SB-30/31 (and maybe SB-47; unverified). Base d618155f |
| handoff/port-c-dict-sb44-45 | 866a4ddc | 99963ef7 dictionary prerequisite P-1, 0942bea2 SB-44, WIP SB-45 (unverified). Base 0c89f802 |
| handoff/sb25-sb80 | 2ed95eae | SB-25 (ec68bd7d) + SB-25 lift (c00cb990) + SB-80. HELD, see section 2 |
| handoff/e45b-ut02 | aa1e352b | #45 ownership reading UT-02 (D-1204-30), not integrated |
| ci/windows-native-85 | d8e21c77 | native Windows workflow; PR at freeze (D-1204-7) |
| wip/c47-writer-migration | 70bbe8c5 | integrated; later C47 commits merge incrementally |

"WIP (unverified, handoff)" commits have NOT passed their targeted gates.
Finish the row, then gate it, before integrating.

## 2. Unintegrated work and integration dependencies

| Work | State | What remains |
|---|---|---|
| SB-22 (675e4105) | lane-gated | Merge into staging. Owner condition D-1204-29: semantic equivalence, proof obligations unchanged |
| SB-30/31 (WIP on port-b) | unverified | Complete as one versioned digest transition (D-1204-25). SDK re-proof waits for qualification and is bundled with SB-08/09. Unattributed verifier failures must not produce function refusals |
| SB-47 | status unknown on port-b | Check the branch. Keep staging's exact-equality CLI assertion (D-1204-24) |
| P-1 + SB-44 (port-c) | lane-gated per commit | Merge. The SB-18 assertion flip is authorized (D-1204-26); the no-`Payload` assertion must stay |
| SB-45 (WIP on port-c) | fail-first seen; not run twice | Finish and gate |
| SB-43 (WIP on port-a2) | code ported; id/feature/gates missing | Finish. The sb_35 RcCellRef expectation is covered by D-1204-20 |
| SB-50, then SB-75 | not started | After SB-43 |
| SB-25 + SB-80 | measured | `Types::float` and `Format::from_core` lift, but lifted `mir::int::helper` goes to residue ("verifier has not decided yet"). Likely cause: SB-80 adds a constant to `mir/int.rs`. Measure SB-25 alone (c00cb990); move the SB-80 constant out of `int.rs` and remeasure. D-1204-31: no lifted regression may be integrated |
| UT-02 (e45b) | built | Prefer lifting rewrites. Then exact bounded exceptions for 2 foreign functions and 1 Fs effect after measurement (D-1204-30) |
| SB-36 | held | D-1204-31: only after the `mir::int::helper` proof is restored |
| SB-26 | not started | Needs #11 29de5756 first (prerequisite P-2, D-1204-28; about 1,100 lines of lift.rs threading; one lift.rs test expectation goes from residue to lifted with it) |

## 3. Inventory (115 rows; prerequisites P-1 and P-2 tracked separately)

| Category | Count | Rows |
|---|---:|---|
| Fully accepted | 0 | none |
| Integrated, pending qualification | 51 | SB-02 03 04 05 08 09 10 11 12 13 14 15 16 17 18 19 20 21 23 24 27 28 32 33 35 37 38 39 41 42 55 56 57 58 59 63 68 78 79 87 88 SC-03 04 05 06 09 10 11 14 15 16 |
| Equivalent or superseded | 4 | SB-01 06 07 40 |
| Implemented, not integrated | 5 | SB-22 44 (lane-gated); SB-25 80 (held: helper regression); SB-36 (held) |
| Partially implemented (WIP) | 4 | SB-30 31 43 45 |
| Externally blocked | 26 | SB-29 83 84 85 93 95 SC-01 02 12; SB-34 48 51 53 54 (SB-29); SB-98 SC-07 SC-13 (SB-84/95); SB-90 91 92 97 SC-08 (SB-83/84/85/95); SB-70 71 77 96 (via SB-53/54) |
| Owner-decided, not started | 5 | SB-26 (P-2), SB-46 (after SB-30/31), SB-47 (status unknown), SB-52, SB-62 |
| Owner decision still open | 2 | SB-89, SB-94 (not in packet 1204; check the ledger) |
| Prerequisite not built | 18 | SB-49 50 60 61 64 65 66 67 69 72 73 74 75 76 81 82 86 99 |

Totals: 51+4+5+4+26+5+2+18 = 115. The SB-52, 62, 89 and 94 entries are carried
over from checkpoint 3 and were not re-analysed. The decisions are
`docs/plans/accel-1-qualification-ledger.md` section 7 (D-1204-1..31, with
batch 4 notes) and `docs/plans/owner-decision-packet-1204.md` (A1-A6). Ratchet
exceptions: `model/ratchet-exceptions.toml` (UE-18-A 17, UE-18-SRC 10,
UE-18-RESID 6, VR-01-SB-02 4, VR-01-D45-3 2 of 3).

## 4. Remaining buildable work, by dependency impact

1. Finish SB-43, which unblocks SB-50, SB-75 and SB-60 (SB-60 also needs SB-61).
2. Finish SB-45, merge P-1/SB-44/45. This unblocks SB-49, SB-82, SB-67 (SB-67
   also needs `mir/codec.rs`; find which #11 commit introduces it) and then
   SB-72, SB-81.
3. Complete SB-30/31, which unblocks SB-46. Then check SB-47.
4. Merge SB-22.
5. Resolve the SB-25/80 helper regression (remeasure as in section 2).
6. Port P-2 (29de5756), then SB-26. This is the hardest semantic item.
7. Integrate UT-02 with bounded exceptions.
8. Chains SB-64..66, 69, 73, 74, 76, 86, 99: re-analyse once 1-3 land
   (`docs/plans/reconcile-11.md` lists each row's #11 commit).

Milestone: zero internally buildable rows and zero completed work awaiting
integration. Then freeze for consolidated qualification.

## 5. Commands and environment

The host is Linux x86_64 with the pinned toolchain (`rust-toolchain.toml`).
The measurement needs about 4 GB of RAM and about 15-40 minutes. Do not run
two measurements at once.

```sh
export CARGO_TARGET_DIR=/path/tgt CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
cargo build --locked -p uorust --bin uorust
B=$CARGO_TARGET_DIR/debug/uorust; M=/path/out
# Frontier measurement. Omit --register: the committed frontier.toml is
# stale and refuses re-decisions.
$B mir . --out $M/mir
$B project . --out $M/self --name uorust --last-modified 2026-11-11T00:00:00Z \
   --mir $M/mir --verdicts lift-verdicts.toml
python3 docs/plans/handoff-tools/count.py $M/self/frontier.toml HEAD [OLD_REGISTER]
python3 docs/plans/handoff-tools/vr01check.py . frontier.toml $M/self/frontier.toml
python3 scripts/ci/ratchet_exceptions.py ue-18 ...   # validate the inventory
```

- `count.py` prints table counts, translator scope (`uorust::mir`/`lift`/`lex`)
  rows, raw uncertified (against `crates/certified/manifest.toml` at REV)
  and non-lifted counts.
- UE-18 projection after Q4 = non-lifted translator count minus the
  inventoried non-lifted functions. It must stay at or below 491.
- No function lifted at main may be unlifted.

Checkpoint-3 measurement at 260301b1: lifted 511, residue 974, unlifted 1450,
UE-18 raw 521, non-lifted translator 487, projected 473. Batch 4 and Port A
are not yet measured. **The next executor must measure the staging head
before freezing.**

Targeted gate per change:
- compile;
- the row's tests (fail first, then pass twice);
- directly affected tests;
- `cargo clippy -p uorust --all-targets -- -D warnings`;
- `cargo fmt --check`;
- `cargo run -q --locked -p xtask -- check-model --write` when ids or
  features change.

Merging:
- union-resolve `model/ids.toml`, feature files and appended tests
  (`docs/plans/handoff-tools/append.py BASE OURS THEIRS FILE...`);
- `registry/library.rs` `CODE` must list every source file (the stdlink
  test);
- update test struct initializers for new fields.

Known pre-existing failures outside qualification:
- `no_lifted_kappa_turns_unlifted_ue_16` and
  `the_fixture_projects_to_the_committed_project_ue_01` (stale generated
  outputs, owed to the SDK generate);
- lexlean-dependent ue_17 tests.

Consolidated qualification (only after the milestone), as required by the
ledger:
1. Reconcile with main.
2. SDK generate: frontier.toml, lift-verdicts.toml, fixtures,
   crates/certified, spec, app/*.lex.tex, CONFORMANCE.md.
3. Re-prove SB-08/09/30/31 and Q-A2 (`walk::above` must lift again).
4. Full `just vv`.
5. Native Windows PR and dispatch on the frozen SHA.
6. Hosted certified export (Q4).
7. Reconcile the ratchets, including the VR-01 gap (+266 at checkpoint 3,
   not waived).
8. Independent adversarial review.
9. One admission PR into main under governance.
10. After the merge: CI, Pages and live-app verification (Q9).

## 6. Not transferable through GitHub

- This container's scratchpad: measured registers (`frontier-ck3.toml` and
  the lane registers) and binaries. All of them are regenerable with
  section 5; nothing unique is lost.
- The SDK (`lexlean`, the Lean toolchain) is not installed here; the next
  executor's environment must provide it for qualification.
- Owner approvals and the C47 credentials are held by the owner. Offline
  success does not establish live provider authority.
- GitHub merges into main and Pages/live-app acceptance need the owner's
  governed approval.
