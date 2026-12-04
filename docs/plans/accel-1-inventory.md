# accel-1 finite implementation inventory

Checkpoint 2 (2026-12-04). Staging integration/accel-1 at this commit; main base f4332bf0.
Mutually exclusive categories; each #11 row (target IDs of docs/plans/reconcile-11.md)
appears exactly once.

## #11 (115 rows)

| Category | Count | Rows |
|---|---:|---|
| Fully accepted | 0 | none |
| Integrated, pending qualification | 34 | SB-02 03 04 05 08 09 10 11 14 15 16 18(a) 19(b) 20 21 23 24 27 28 32 33 35 37 56 57 58 63 68 78 79 87 88 SC-03 SC-14 |
| Demonstrably equivalent or superseded | 4 | SB-01 06 07 (staging-equivalent); SB-40 (retired, D-1204-6) |
| Implemented but not integrated | 14 | SB-25 (lane/lower2-held); SB-36 SB-41 (lane/lower-held*; SB-36 un-decides lifted `mir::int::helper`); SB-38 39 42 (lane/views-held, UE-18 +12); SC-04 (lane/hold-a-sc04-held, VR-01 +1); SC-05 06 09 10 11 15 16 (lane/resid2, measurement pending) |
| Actively implementing | 1 | SB-26 (LOWER2) |
| Externally blocked | 17 | direct: SB-29 83 84 85 93 95 SC-01 02 12; via an external row: SB-34 48 51 53 54 (SB-29), SB-98 SC-07 SC-13 (SB-84/SB-95) |
| Not implemented, owner decision | 13 | SB-12 13 17 22 30 31 43 46 47 52 62 89 94 |
| Not implemented, prerequisite not built | 32 | SB-44 45(c) 49 50 55 59 60 61 64 65 66 67 69 70 71 72 73 74 75 76 77 80 81 82 86 90 91 92 96 97 99 SC-08 |

(a) partial: generic lifting part missing. (b) adds residue `check_aggregate_fields`; lane
SB19 attempting a lifting rewrite. (c) needs #11's pre-UE trait-dictionary source lift,
which has no reconcile row (owner scoping item).

### Transitions since checkpoint 1 (782d5adb)

- Implemented -> Integrated: SB-08, SB-09 (proof_batches rewritten to lift), SB-57, SB-63,
  SB-68 (UE-18-A inventory).
- Active -> Integrated: SB-23.
- Active -> Implemented: SB-25 (held), SB-42 (held).
- Not implemented -> Implemented: SB-39 (held).
- Active -> Owner decision: SB-46 (depends on SB-31 and SB-30).
- Prerequisite -> Owner decision: SB-43 (blocked by SB-12's RcCellRef hunk).
- Integrated count 28 -> 34; implemented-not-integrated 16 -> 14; active 5 -> 1.

## Frontier (host measurements, translator scope = uorust::mir/lift/lex)

| Register | uncertified (UE-18, raw) | non-lifted translator | workspace unlifted (VR-01) |
|---|---:|---:|---:|
| main f4332bf0 committed | 491 | 491 | 1184 |
| combined f2b48410 (staging c9e6f202 + SB-41 + SB-36) | 504 | 481 | 1441 |

Raw uncertified counts lifted functions not yet certified (certified at the final hosted
export, Q4). Projection after Q4, if every lifted translator function certifies: UE-18
equals the non-lifted translator count, 481 for the combined tree, against the actual
baseline 491 (and a counterfactual 495). VR-01 is count-based against main: +257 unlifted
(Q5, open).

## Other finite items

| Item | Category |
|---|---|
| #45 reconcile-45, UE-42 admit hold, D45-3 sized stack | Integrated, pending qualification |
| #45 ownership reading (UT-02, lane/e45b aa1e352b) | Implemented but not integrated (owner packet) |
| C47 provider delivery + writer migration (70bbe8c5) | Integrated, pending qualification |
| Ratchet exception mechanism, SB-02 reductions + inventory | Integrated, pending qualification |
| SB-05 Unicode-preserving lifting rewrite | Actively implementing (HOLD-B) |
| Native Windows workflow (ci/windows-native-85) | Implemented; PR at freeze (D-1204-7) |
| Translator crash fix (lane I); Pages / Bootstrap CI / README | Integrated, pending qualification |
