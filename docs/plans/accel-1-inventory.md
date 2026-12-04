# accel-1 finite implementation inventory (snapshot 2026-12-04, staging 782d5adb)

Mutually exclusive categories (owner correction 2026-12-04). Each requirement appears in
exactly one category. #11 row identities are the target IDs of docs/plans/reconcile-11.md.

## #11 (115 rows)

| Category | Count | Rows |
|---|---:|---|
| Fully accepted | 0 | none (no row has passed consolidated qualification) |
| Integrated, pending qualification | 28 | SB-02 03 04 05 10 11 14 15 16 18(a) 19(b) 20 21 24 27 28 32 33 35 37 56 58 78 79 87 88(c) SC-03(c) SC-14 |
| Demonstrably equivalent or superseded | 4 | SB-01 06 07 (staging-equivalent); SB-40 (retired, D-1204-6) |
| Implemented but not integrated | 16 | SB-08 09 (lane/prove2); SB-36 41 (lane/lower-held*); SB-38 (lane/reg-held, waits SB-23); SB-57 63 68 SC-04 (lane/link-held, HOLD-A); SC-05 06 09 10 11 15 16 (lane/resid-held) |
| Actively implementing | 5 | SB-23 SB-42 (VIEWS, SOURCE foundation); SB-46 (PROVE2); SB-25 SB-26 (LOWER2) |
| Externally blocked | 17 | direct: SB-29 83 84 85 93 95 SC-01 02 12; via an external row: SB-34 48 51 53 54 (SB-29), SB-98 SC-07 SC-13 (SB-84/SB-95) |
| Not implemented | 45 | owner decision: SB-12 13 17 22 30 31 47 52 62 89 94 (11); internal prerequisite not yet built: SB-39 43 44 45 49 50 55 59 60 61 64 65 66 67 69 70 71 72 73 74 75 76 77 80 81 82 86 90 91 92 96 97 99 SC-08 (34) |

(a) partial: generic lifting part missing, unassigned. (b) adds one residue translator
function (UE-18 +1), owner item open. (c) local merge fadc1e5c, pending the D-1204-9
combined measurement before push.

Critical path: SB-23 -> SB-38 -> SOURCE foundation (UE-64 = SB-42) -> SB-43 (needs SB-12,
owner) -> SB-47 (owner: UE-17 cli assertion) -> SB-64 -> SB-73/74/76; SB-46 (PROVE2) ->
SB-73. The 34 prerequisite-chained rows fan out once SB-42 and the LINK rows land.

## Other finite items

| Item | Category |
|---|---|
| #45 reconcile-45 | Integrated, pending qualification |
| #45 UE-42 admit hold | Integrated, pending qualification |
| #45 ownership reading (UT-02, lane/e45b aa1e352b) | Implemented but not integrated (owner: VR-01 exception, ID) |
| #45 D45-3 sized stack (2 effect rows, inventory VR-01-D45-3) | Integrated, pending qualification (f264b18f) |
| C47 provider delivery + writer migration (70bbe8c5) | Integrated, pending qualification |
| Ratchet exception mechanism (hold-a c1a8fa40 via HOLD-B) | Integrated, pending qualification (f264b18f) |
| SB-02 reductions + 4 inventory entries (VR-01-SB-02) | Integrated, pending qualification (f264b18f) |
| SB-05 lifting rewrite (lane/hold-b-sb05-held b4096507) | Implemented but not integrated (owner: ASCII-only names) |
| Native Windows workflow (ci/windows-native-85) | Implemented; PR at freeze (D-1204-7) |
| Translator crash fix (lane I) | Integrated, pending qualification |
| Pages / Bootstrap CI / README corrections | Integrated, pending qualification |
