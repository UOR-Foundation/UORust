# UE-17 `&mut` slice: qualification obligations

Branch `wip/agent4-mut-slice`. The production change is the `Fun::shared` type check in `crates/uorust/src/mir/lower.rs`: it reads a `mut T` instance name's bound as `T`. The name text keeps `mut`, so mutable instance identity is preserved (`MutU8U8` against `U8U8`). The `std_instance` edit was removed, because no input reaches it (`stdlib::unify` strips `&` and `&mut` together) and no failing test could be written for it.

The job is `docs/plans/ue17-mut-slice-qualify.sh`. It runs only through the serialized pinned-SDK runner, on the merge of main-after-E1 (#94) into this branch.

## Obligations, each with its own STEP rc line in the receipt

| # | Obligation | Job step | Status |
|---|---|---|---|
| 1 | T1 (forwarder lowers) and T3 (rebound `&mut` stays residue) each pass twice, run by exact path with `--exact`, with `test result: ok. 1 passed` required; all `mir::` tests pass | `t1-*`, `t3-*`, `mir-tests` | T1 passed in the SDK (`a4-slicet`, at `974d3ebd`); **T3 has never been run** |
| 2 | T5, `a_translated_mut_forwarder_agrees_with_the_by_value_impl_ue_17` (`crates/uorust/tests/engine.rs`, run as `--test engine -- --exact`). The census of `tests/fixtures/core-mut-borrow` must translate the `AddAssign<&u8> for u8` forwarder, with result `TupleUnitNat`. In the bridge project `uorust embed` writes for those dumps, `lexlean verify` must prove by `reflexivity{}`, at 0+0, 1+2, 255+0 and 200+55: (a) the forwarder equals the translated by-value `AddAssign for u8`; (b) the forwarder equals the independently written result `(record TupleUnitNat {item0 := (), item1 := s})` for s = 0, 3, 255, 255. Control: the identical project plus one false theorem (`t5Refuted`, 1+2 as 4+0) must pass `lexlean lock` and fail `lexlean verify` with `success: false`, and every error diagnostic must be code `LLV7002` with "Lean rejected", attributed to `t5Refuted` by name or by its lines of `src/BridgePart900000.lex.tex` | `t5-*`; `plant-t5` (rc 101, `test result: FAILED. 0 passed; 1 failed`, and the strings `the forwarder does not translate` and `mut u8` required) | **Written, never run.** Host cargo cannot build offline, and SDK jobs are held. SDK-confirmed-only: the module header and the `record`, `reflexivity{}` and `LLV7002` forms. `LLV7002` is the code `uorust prove` records for Lean's proof refusals in the committed `lift-verdicts.toml` and `frontier.toml` (for example "LLV7002: Lean rejected `Uorust.Behavior` (error): omega could not prove the goal"); the code for a failed `reflexivity` is assumed to be the same, not observed |
| 3 | Plant: reverting the `Fun::shared` fix makes T1 fail with `the instance's name read as a type: mut u8` and T5 fail with `the forwarder does not translate` / `mut u8`; T3 still passes. A `trap` restores `lower.rs` on every exit path, and the job requires a clean tree at the end | `plant-t3-negative-control` (rc 0), `plant-t1` (rc 101), `plant-t5` (rc 101) | T1 plant shown at `974d3ebd`; T3 and T5 plant never run |
| 4 | Whole-core translation gain, with census rc 0 (its own regression refusal), a parsed `core: N of M bodies translated` count, and 0 κ translated in the committed register or before the fix that are not translated after it (checked by script) | `census-before`, `census-after`, `census-regressions` | **Advisory only:** these counts come from a local dump (see below). 5 modules measured: +819, 0 regressions. Whole core not measured |
| 5 | UE-18 translator ratchet against the new main | `ratchet` | Pending |
| 6 | Certified-root identity: certified and hand-written are equal in κ | `certified-gate` (`kappa.txt`) | Pending |
| 7 | Full acceptance gate | `vv` | Pending |
| 8 | Disk: at least 6 GB free at start, 3 GB floor throughout | start check, then `guard` | Enforced by the script |

## MIR provenance: canonical evidence comes from CI-produced MIR

**Canonical admission evidence** for the translation count comes from MIR that CI produced: core's shards in `.github/workflows/core.yml`. Each shard translates its module (`uorust core --only "$MODULE"`) over the `core-mir-all` artifact CI dumped, and the `merge` job lands the register through `scripts/ci/land-register.sh`. The census-before/after table here is not that evidence.

`core.yml` runs on a push to `main` that touches `crates/uorust/src/**`, on its nightly schedule, and on `workflow_dispatch`. It does not run on pull requests. Two routes produce the canonical count:
- the first `core.yml` run after this change merges, which regenerates `crates/uorust/core` and its `frontier.toml` from CI's MIR;
- before merge, an owner-dispatched `core.yml` (`workflow_dispatch`) on the PR's ref. Dispatching is the owner's action.

The same CI artifacts are what `scripts/mir/fetch-mir.sh`, `just core-gate` and `certified.yml` read.

**Locally generated counts stay advisory.** From this environment, CI's artifact storage host is refused by the agent proxy, including inside the SDK. The census in this job therefore reads a local dump made in the pinned SDK with `scripts/mir/dump-lib.sh`'s flags against the hash-pinned rust-src (`ops/arith.rs` `596368a6…`, `internal_macros.rs` `5d093ee5…`). For the 5 measured modules, the fix-reverted census equals the committed register in all 9,010 rows. That is consistent with CI's MIR, but it does not establish equivalence or provenance. The counts are advisory unless the owner authorizes this path, or CI-produced MIR reproduces them. The committed register is never written from a local dump.
