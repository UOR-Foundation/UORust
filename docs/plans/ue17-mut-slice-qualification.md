# UE-17 `&mut` slice: qualification obligations

Branch `wip/agent4-mut-slice`. The production change is the `Fun::shared` type check in `crates/uorust/src/mir/lower.rs`: it reads a `mut T` instance name's bound as `T`. The name text keeps `mut`, so mutable instance identity is preserved (`MutU8U8` against `U8U8`). The `std_instance` edit was removed, because no input reaches it (`stdlib::unify` strips `&` and `&mut` together) and no failing test could be written for it.

The job is `docs/plans/ue17-mut-slice-qualify.sh`. It runs only through the serialized pinned-SDK runner, on the merge of main-after-E1 (#94) into this branch.

## Obligations, each with its own STEP rc line in the receipt

| # | Obligation | Job step | Status |
|---|---|---|---|
| 1 | T1 (forwarder lowers) and T3 (rebound `&mut` stays residue) pass twice; all `mir::` tests pass | `tests-1`, `tests-2`, `mir-tests` | T1 has passed in the SDK (`a4-slicet`); **T3 has not been run yet** |
| 2 | T5: the translated forwarder agrees with the by-value impl on concrete inputs (`lexlean verify`, bridge or differential) | `tests-*` with `T5` set | **Not written.** The job refuses to start without it |
| 3 | Plant: reverting the `Fun::shared` fix fails T1 with `the instance's name read as a type: mut u8`; T3 still passes | `plant-t3-negative-control` (rc 0), `plant` (rc 101) | Shown at `974d3ebd`; to be repeated |
| 4 | Whole-core translation gain, with 0 regressions of previously translated bodies | `census-before`, `census-after` (the census's own regression refusal) | 5 modules measured: +819 and 0 regressions. **Whole core not measured yet** |
| 5 | UE-18 translator ratchet against the new main | `ratchet` | Pending |
| 6 | Certified-root identity: certified and hand-written are equal in κ | `certified-gate` (`kappa.txt`) | Pending |
| 7 | Full acceptance gate | `vv` | Pending |
| 8 | Disk: at least 6 GB free at start, 3 GB floor throughout | start check, then `guard` | Enforced by the script |

## MIR acquisition deviation (needs owner authorization)

LANES.md assigns core MIR dumps to CI (`core.yml`, fetched by `scripts/mir/fetch-mir.sh`). From this environment, CI's artifact storage host is refused by the agent proxy, including from inside the SDK. The census evidence therefore comes from a local dump in the pinned SDK, made with `scripts/mir/dump-lib.sh`'s flags against the hash-pinned rust-src (`ops/arith.rs` `596368a6…`, `internal_macros.rs` `5d093ee5…`). For the 5 measured modules, the fix-reverted census equals the committed register in all 9,010 rows.

The local-dump census counts are **development evidence only**. They are not canonical admission evidence until the owner authorizes this acquisition path, or the counts are reproduced from CI's own artifacts (for example by `core.yml` on the PR). The committed register is never written from the local dump; it lands only through its generator on main.
