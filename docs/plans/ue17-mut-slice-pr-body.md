**Summary.** A body that passes a `&mut` to an impl written by a macro now translates, instead of stopping at a `mir::Ty: mut <T>` residue (UE-17). This is the largest translation blocker the core register records: 1,147 rows at `ebfb8d94`.

**Cause.** The MIR path already threads `&mut` parameters (`Val::Mut`, `lower::threaded`, `instance_called`). The residue came from the way instances are named, not from that machinery.

- When several impls written by one macro share a path, `CoreLink::instance` names the instance by the type of every parameter. It strips only `&` from each type (`crates/uorust/src/mir/link.rs:1039`), so a `&mut u8` parameter yields the name text `mut u8`.
- `Fun::shared` requires every name text to lift as a type: `ty(b)?`, formerly `lower.rs:6413`. `ty("mut u8")` is `Residue::Type("mut u8")`. As a result, every caller failed at the call, before the callee was lowered.

**Change** (`5cbd5247`, narrowed to `Fun::shared`):

- The type check reads `b.strip_prefix("mut ").unwrap_or(b)`, which is the type the borrow holds, as `ty` already reads `&mut u8`.
- The name text is kept, so a `&mut`-taking impl and a by-value impl at one path stay two definitions (`MutU8U8` against `U8U8`).
- No function is added or removed. `link.rs`, `mut_target`, `referent`, `threaded_result` and every certified root are untouched.

**Measured effect**

**Advisory, not canonical.** The core census was run with `--only ops num fmt hash net` (9,010 of 15,993 bodies), linked against every module of core's MIR as a CI shard is. The dumps were made locally in the pinned SDK with `scripts/mir/dump-lib.sh`'s flags, because CI's artifacts are unreachable from the agent's environment. The canonical count comes from CI-produced MIR: `core.yml`'s shards and merge, which run on the push to `main` after merge or on an owner `workflow_dispatch` of the PR's ref (`core.yml` does not run on pull requests).

| | Translated | ops | num | fmt | hash | net |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| committed register (`ebfb8d94`) | 7,173 | 2,211 | 4,652 | 177 | 13 | 120 |
| this head, fix reverted | 7,173 | 2,211 | 4,652 | 177 | 13 | 120 |
| this head | **7,992 (+819)** | 2,598 | 5,060 | 177 | 13 | 144 |

- **The fix-reverted census equals the committed register in every one of the 9,010 rows** (κ, status and cause). This is consistent with CI's MIR, but it does not establish equivalence or provenance.
- **No regressions.** 0 committed translated κ became residue, and the census's own regression refusal passed.
- **All 819 newly translated bodies were `mir::Ty: mut <T>` rows:**
  - all 795 compound-assign forwarders (`forward_ref_op_assign!`: int, `Wrapping`, `Saturating`, `bool`);
  - all 24 `Ipv4Addr`/`Ipv6Addr` bit ops.
- **177 further rows advance but stay residue.** They are `Formatter`, `Hasher` and `slice::Iter` pass-throughs, which now stop at their callee: for example `fmt::num::<impl …>::fmt`, or `<u32 as Hash>::hash` under the canonical binding `H = u32`.
- **No measured row still cites `mir::Ty: mut`.**
- **Not measured here:**
  - the whole-core count;
  - the 151 rows of the 1,147 that sit in other modules.

  Both come from the qualification receipt below.

**Receipts**

| Check | `main` `ebfb8d94` lowering (plant: fix reverted) | this head |
| --- | --- | --- |
| `mir::lower::tests::a_call_passing_a_mut_borrow_to_a_macros_impl_lowers_ue_17` (real core dumps in `tests/fixtures/core-mut-borrow`) | **fails**: `the instance's name read as a type: mut u8` | passes, twice |
| `mir::lower::tests::a_mut_parameter_rebound_to_another_borrow_stays_residue_ue_17` (negative control) | _to be recorded by the qualification job_ | _to be recorded by the qualification job_ |
| `a_translated_mut_forwarder_agrees_with_the_by_value_impl_ue_17` (T5, `tests/engine.rs`). `lexlean verify` proves by reduction, at 0+0, 1+2, 255+0 and 200+55, that the translated forwarder equals the translated by-value `AddAssign for u8`, and that it equals core's sum written independently as `(record TupleUnitNat {item0 := (), item1 := s})` for s = 0, 3, 255, 255. Control: the identical project plus one false theorem (1+2 as 4+0) passes `lexlean lock` and is refused only with `LLV7002` ("Lean rejected") on that theorem. The inputs stay within `u8`: core panics past 255, which the by-value translation carries as its overflow theorem | fails: the forwarder is residue (`mir::Ty: mut u8`) | _to be recorded by the qualification job_ |
| `cargo test -p uorust --lib mir::` | — | 79 passed |
| `cargo clippy -p uorust --all-targets -- -D warnings` | — | clean |
| 5-module core census | 7,173 | 7,992; 0 regressions |
| whole-core census, `just ratchet`, `just certified-gate` (equal κ), `just vv` | — | _pinned-SDK qualification pending after E1 (#94); receipt to be posted here_ |

**Not changed.**

- `CoreLink::instance`'s naming is unchanged, as are certified roots and the certified manifest.
- Generated registers (`crates/uorust/core`, `frontier.toml`, `CONFORMANCE.md`) are not changed; they come from their generators after merge.
- **`std_instance` is not changed.** `stdlib::instance` binds names by `unify`, which strips `&` and `&mut` together (`stdlib.rs:937-943`), so no std bound begins `mut `. The defensive edit to it was removed because no test can reach it.
- **MIR provenance.** The census counts come from a local pinned-SDK dump and are advisory. Canonical admission evidence comes from CI-produced MIR: `core.yml` after merge, or an owner-dispatched `core.yml` on this ref. See `docs/plans/ue17-mut-slice-qualification.md`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_0114De5pETYp53BP6DfohK7F
