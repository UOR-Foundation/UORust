# accel-1 finite implementation inventory

Latest: checkpoint 3 (2026-12-04), below. Main base f4332bf0.
Mutually exclusive categories; each #11 row (target IDs of docs/plans/reconcile-11.md)
appears exactly once.

## #11 (115 rows)

Checkpoint 3 (2026-12-04). Staging integration/accel-1 at this commit (code head
260301b1); main base f4332bf0.

| Category | Count | Rows |
|---|---:|---|
| Fully accepted | 0 | none |
| Integrated, pending qualification | 35 | SB-02 03 04 05 08 09 10 11 14 15 16 18(a) 19 20 21 23 24 27 28 32 33 35 37 41 56 57 58 63 68 78 79 87 88 SC-03 SC-14 |
| Demonstrably equivalent or superseded | 4 | SB-01 06 07 (staging-equivalent); SB-40 (retired, D-1204-6) |
| Implemented but not integrated | 16 | SB-25 80 (lane/sb25-lift c00cb990 + SB-80 2ed95eae; Types::float now lifts; measurement running); SB-36 (un-decides lifted `mir::int::helper`); SB-38 39 42 55 59 (views-held stack; SOURCE +10 irreducible, UE-17 break: packet A2/A5); SC-04 05 06 09 10 11 15 16 (lane/resid2 + lane/resid-lift 6e42a3cd; 6 irreducible functions: 3 Fs effects, 2 ptr-identity, `lower_paired`) |
| Actively implementing | 0 | none |
| Externally blocked | 22 | direct: SB-29 83 84 85 93 95 SC-01 02 12; via an external row: SB-34 48 51 53 54 (SB-29), SB-98 SC-07 SC-13 (SB-84/SB-95), SB-90 91 92 97 SC-08 (SB-83/84/85/95) |
| Not implemented, owner decision | 16 | SB-12 13 17 22 30 31 43 46 47 52 62 89 94; SB-26 (needs uninventoried #11 29de5756, packet A6); SB-44 45 (trait-dictionary scoping and SB-18 expectation, packet A3) |
| Not implemented, prerequisite not built | 22 | SB-49 50 60 61 64 65 66 67 69 70 71 72 73 74 75 76 77 81 82 86 96 99 |

(a) partial: generic lifting part missing.

Prerequisite detail for the 22 rows (lane LOWER3 source analysis):
- On held SB-42 `mir/source.rs`: SB-50, 67, 70, 71, 72, 75, 77, 81, 96.
- On the dictionary prerequisite (SB-44/45): SB-49, 82.
- On owner SB-12: SB-60.
- On SB-57 identity plus LINK dispatch: SB-99.
- On generated `lift-verdicts.toml` and on SB-42: SB-61.
- Owner-dependent chains recorded in the packet: SB-64 to 66, 69, 73, 74, 76, 86.

### Transitions since checkpoint 2 (a0423cb8)

- Implemented -> Integrated: SB-41 (e64a5944).
- Integrated, deviation resolved:
  - SB-19 residue removed by a lifting rewrite (5c88aa6a); no exception.
  - SB-05 Unicode-preserving lifting rewrite (260301b1, D-1204-14); the
    ASCII rewrite is not admitted.
- Prerequisite -> Implemented: SB-55, SB-59 (views-held), SB-80 (lane/lower3).
- Active -> Owner decision: SB-26 (needs 29de5756).
- Prerequisite -> Owner decision: SB-44, SB-45 (A3).
- Prerequisite -> Externally blocked: SB-90, 91, 92, 97, SC-08 (A4).
- Counts:

  | Category | Checkpoint 2 | Checkpoint 3 |
  |---|---:|---|
  | Integrated | 34 | 35 |
  | Implemented, not integrated | 14 | 16 |
  | Active | 1 | 0 |
  | Externally blocked | 17 | 22 |
  | Owner decision | 13 | 16 |
  | Prerequisite not built | 32 | 22 |
  | Accepted | 0 | 0 |

## Frontier (host measurements, translator scope = uorust::mir/lift/lex)

| Register | lifted | residue | unlifted (VR-01) | uncertified (UE-18, raw) | non-lifted translator |
|---|---:|---:|---:|---:|---:|
| main f4332bf0 committed | 353 | 899 | 1184 | 491 | 491 |
| checkpoint 2 (021aa012 + SB-41) | 483 | 984 | 1460 | 520 | 493 |
| **checkpoint 3 staging 260301b1** | **511** | **974** | **1450** | **521** | **487** |

- Raw uncertified counts lifted functions that are not yet certified;
  certification happens at the final hosted export (Q4). Both raw counts
  include the UE-18-A inventory (17 raw, 14 non-lifted).
- Projected UE-18 after Q4: 487 - 14 = 473, against the actual baseline 491
  (counterfactual 495). The D-1204-10 exception is not needed.
- VR-01 against main: +266 unlifted (Q5, open; it was +276 at checkpoint 2).
  No function lifted at main is unlifted at 260301b1 [V: vr01check].

## Other finite items

| Item | Category |
|---|---|
| #45 reconcile-45, UE-42 admit hold, D45-3 sized stack | Integrated, pending qualification |
| #45 ownership reading (UT-02, lane/e45b aa1e352b) | Implemented but not integrated (owner packet) |
| C47 provider delivery + writer migration (70bbe8c5) | Integrated, pending qualification |
| Ratchet exception mechanism, SB-02 reductions + inventory | Integrated, pending qualification |
| SB-05 Unicode-preserving lifting rewrite | Integrated, pending qualification (260301b1) |
| Native Windows workflow (ci/windows-native-85) | Implemented; PR at freeze (D-1204-7) |
| Translator crash fix (lane I); Pages / Bootstrap CI / README | Integrated, pending qualification |
