# Census reconciliation, 2026-12-01 (E0 follow-up, read-only)

Scope: the committed registers on `main` at `ebfb8d94ffa3aff4d3ec25e93ca99a9d7570020c`. This is a reconciliation of committed rows by Python and git only. No SDK, no cargo build, no regeneration, and nothing replayed natively. Generated files were not edited. Unknown stays unknown.

The planning inputs were `origin/plan/uorust-completion-contract` at `a25b997839f551002269b4a32d2a85179748f4c3`. That commit holds `docs/plans/fixtures/reconcile-census.py` (added in `426925ba`) and `test_reconcile_census.py`.

## 1. Commands and outputs

The commands were run from this worktree, branched from `a25b9978`, with Python 3 `-I`.

| Command | Utility revision | Exit | Result |
|---|---|---:|---|
| `python3 -I docs/plans/fixtures/test_reconcile_census.py` (twice) | `a25b9978` (as retained) | 0, 0 | 13 tests OK, both runs |
| `python3 -I docs/plans/fixtures/reconcile-census.py --repo <UORust> --ref ebfb8d94…` (twice) | `a25b9978` | 1, 1 | Byte-identical output (sha256 `97ce5f8c…0476`) |
| test suite (twice) | this branch | 0, 0 | 17 tests OK, both runs |
| utility vs `ebfb8d94` (twice) | this branch | 0, 0 | Byte-identical output (sha256 `5dcf7683…f03b`); `errors: []` in both scopes |

The retained utility at `a25b9978` reported these errors against main.

- **core:** 32 errors of the form `duplicate kappa: <module>:<κ>` (25 in fmt, 4 in iter, 3 in slice). It also reported `embedding.bodies: stamped rows=15993 summary=15961`, `embedding.embedded: stamped rows=15993 summary=15961` and `embedding.evaluable: stamped rows=15983 summary=15951`.
- **std:** 7 errors of the form `duplicate kappa: io:<κ>`. It also reported `embedding.{bodies,embedded,evaluable}: stamped rows=4206 summary=4199`.

Both scopes reported `without_embedding_stamp: []`. The blocker incidences matched the summary's `[[construct]]` queue.

## 2. The 32 core and 7 std discrepancies: identities and class

**Direction.** The translation census counts register rows: 15,993 core and 4,206 std. The embedding counts distinct κ: 15,961 core and 4,199 std. No body is excluded from either side. Every row is stamped, and every κ is embedded. The difference is exactly the extra rows of κ that more than one row records:

- core: 16 κ groups and 32 extra rows;
- std: 2 κ groups and 7 extra rows.

This is the generator's documented semantics. In `crates/uorust/src/mir/core.rs::summarize_register`, translation counts are per row. The embedding census is "by κ: a body is one definition however many rows (a macro's impls of one text, a module another's shard also reaches) record it". Its test `the_embeddings_summary_counts_each_kappa_once` pins this. The bridge `[bridge]` and its `[[pending]]` queue are also counted by κ. The translation `[[cause]]` queue is counted by row.

**Class, from register fields.** Every duplicate group satisfies all of the following:

- all rows of the group are in one module (there are no cross-module, shard-overlap duplicates);
- the rows have the same `embedded` digest, `status`, `cause`, `blocked` value and bridge state;
- the paths differ only by rustc's `#N` disambiguator and are otherwise identical, including the `<impl at …>` span.

That makes them one source text expanded into several items, which matches the generator's "a macro's impls of one text" case. The item kind (const, anonymous `const _`, fn) is read from the path text only; the registers carry no item-kind field. Nothing is unattributed. The intrinsic, shim and excluded-const classes were checked for and are not present.

### core (module file blobs: fmt.toml `e144c353…`, iter.toml `113da497…`, slice.toml `b7166399…`)

| # | Module | κ | Rows | Extra | Status / bridge | Paths (prefix `core::`) |
|---|---|---|---:|---:|---|---|
| 1 | fmt | `cadb9a942c92ebafaab6a2f24f970f0fdc86abf829094ec4ade0e3515bf61b38` | 6 | 5 | translated; pending `signature: List` | `fmt::num::<impl at library/core/src/fmt/num.rs:12:9: 12:39>::fmt::DIG_TAB`, `…DIG_TAB#5`, `#9`, `#13`, `#17`, `#22` |
| 2 | fmt | `14e3706bf2b83414664695b9bec015005599d806b11e9aa8e227dee9262c98c2` | 6 | 5 | same as #1 | same `DIG_TAB` path with `#2`, `#6`, `#10`, `#14`, `#18`, `#21` |
| 3 | fmt | `9acda1542db8eab4dde9fbf94225cd97948796467559e7c7eb8f3b75c87ce84e` | 6 | 5 | same as #1 | `DIG_TAB` with `#3`, `#7`, `#11`, `#15`, `#19`, `#23` |
| 4 | fmt | `c7086a6ce309d5c1ec09e02a3a98d52f54575e1a31ac9f665da6e235f6ed1508` | 6 | 5 | same as #1 | `DIG_TAB` with `#4`, `#8`, `#12`, `#16`, `#20`, `#24` |
| 5 | fmt | `50775f9252f2816b3463ac5ebc84129aa4c152baaa7dcc334e566c3d78b841be` | 2 | 1 | translated; pending `closure: a callee left to a dictionary` | `fmt::num::imp::_`, `fmt::num::imp::_#8` |
| 6 | fmt | `8c7d5d03b06ad9c25e92e2e6bdbc0d7f6a3f1ec10432e3417bcc730fc2d7b03d` | 2 | 1 | same as #5 | `fmt::num::imp::_#4`, `_#10` |
| 7 | fmt | `cd41d55b513eba206e465e48802c2df24acf97533dcace9cb0a469ee962c527c` | 2 | 1 | same as #5 | `_#7`, `_#11` |
| 8 | fmt | `905a64ed6f6599381ae503c84b0bc2af5a2d40ed3b14a3c61e03ee798599dc67` | 2 | 1 | same as #5 | `_#2`, `_#5` |
| 9 | fmt | `fb96e360aa7a455910b2bc6150fba12d88acd34f2bf7f0c01f03a9d62a320154` | 2 | 1 | same as #5 | `_#3`, `_#9` |
| 10 | iter | `45c75e9adb99c3db89793ace5f72bfd2b5e97535428c407879c63c01744b83e9` | 2 | 1 | translated; pending `closure: a callee left to a dictionary` | `step_by::_`, `step_by::_#6` |
| 11 | iter | `36e6991d0f952e3089816ae55d9b72f7b55539e77152f91934c574157e3522ea` | 2 | 1 | same as #10 | `step_by::_#2`, `_#7` |
| 12 | iter | `e6012ddcf8b6858ff31b5ba0b4e579c1fcba5b69eea3e4926c575a3ba911a3a9` | 2 | 1 | same as #10 | `step_by::_#4`, `_#8` |
| 13 | iter | `9095b6e5f66928778195c5f6cc0cba5201064ea2344cb07193b3a37071988958` | 2 | 1 | same as #10 | `step_by::_#5`, `_#9` |
| 14 | slice | `d85fba5dc9cf4097ba88b6ae7a998f3364c381e4aba8aba20c5d57e35cfe2818` | 2 | 1 | translated; pending `signature: Unit` | `slice_index_fail::do_panic`, `…do_panic#3` |
| 15 | slice | `d6926e12df70880fb9a6498bda20a7a6299c2c623e907c6e9cf1b1fc2f4b5703` | 2 | 1 | same as #14 | `slice_index_fail::do_panic::compiletime`, `…compiletime#3` |
| 16 | slice | `43c3a6160dfcdfdec120aabe29f23f3beca8bf2a08e0392881195c3c37567001` | 2 | 1 | residue: `mir::Ty: mut fmt::Formatter<'_>`; no bridge | `slice_index_fail::do_panic::runtime`, `…runtime#3` |

The 32 extra rows break down as follows.

- **By path class:** 20 are `DIG_TAB` constants (4 distinct bodies over 24 rows). 9 are anonymous `const _` items (5 in `fmt::num::imp` and 4 in `step_by`). 3 are `do_panic` function items.
- **By status:** 31 are translated and 1 is residue.

So the distinct-κ translated count is 10,616 = `[bridge]` 381 bridged + 10,235 pending. The distinct-κ residue count is 5,345.

### std (io.toml blob `c5cbc3d6…`)

| # | Module | κ | Rows | Extra | Status / bridge | Paths |
|---|---|---|---:|---:|---|---|
| 1 | io | `2b60196b00f6845dd2643656c4eb9b0b6780214db125fb03494f06532267d404` | 7 | 6 | translated; pending `signature: List` | `std::repr_bitpacked::_`, `_#7`, `_#8`, `_#9`, `_#11`, `_#12`, `_#19` |
| 2 | io | `d960d58e68a9d2a3a5ea46b01e50567476ab9b2ff4b205c9639a0fa083561973` | 2 | 1 | same as #1 | `std::repr_bitpacked::_#6`, `_#16` |

All 7 std extra rows are anonymous `const _` items, and all are translated. So std has 75 distinct translated κ = `[bridge]` 7 bridged + 68 pending.

**Effect on E0.** The contract row "32 bodies separate from translation census require inventory reconciliation" is resolved. There are not 32 separate bodies: the denominators are one body set counted two ways, rows against κ. The "7-body denominator difference" for std is resolved the same way.

## 3. Utility defects and fix (this branch)

The retained utility at `a25b9978` departs from the generator it audits in three ways.

1. It treated rows that share a κ as an error (`duplicate kappa`). The generator defines such rows as one body.
2. It compared `[embedding] bodies`, `embedded` and `evaluable` with stamped-row counts. The generator writes `bodies` = every κ recorded (stamped or not), `embedded` = stamped κ, and `evaluable` = stamped κ whose blocker union is empty. The retained fixture encoded this mismatch: it declared `bodies=2` for 3 κ, one of them unstamped.
3. It read `retracted.toml` as a module if that file had `fn` rows. The generator skips that file by name (`crate::queue::RETRACTED`). On main the file has no `fn` key, so this case is latent.

The fix was made test-first.

- `0d7ffdb5`: new failing controls. They cover a duplicate κ reported but not an error, conflicting digests for one κ as an error, the blocker union per κ, an unstamped row of a stamped κ, and `retracted.toml` being ignored.
- The second commit corrects the fixture's `embedding.bodies` and fails against the old utility.
- The third commit fixes the utility. Translation stays per row. The embedding is counted per κ, with the blocker union taken per κ. It reports `kappas`, `duplicate_kappas` (with every row's module, path, status, cause and at) and `duplicate_extra_rows`. A κ with more than one embedding digest is an error.

After the fix, the suite has 17 tests and passes twice. The utility exits 0 on main.

## 4. Reconciled populations

All values come from `ebfb8d94`. Freshness is the last commit that touched each file at or before `ebfb8d94`.

| Population | Unit | Count | Remaining | Source (blob) | Last regenerated |
|---|---|---:|---|---|---|
| core MIR translation | rows | 10,647 / 15,993 | 5,346 residue rows | `crates/uorust/core/frontier.toml` `1ec4168a…` + module files | rows `6381b395` 2026-11-16T16:10Z; summary `8b147872` 15:27Z (consistent with rows: 0 errors) |
| core translation | distinct κ | 10,616 / 15,961 | 5,345 | derived from the same rows | same |
| core embedding | κ | 15,961 / 15,961 embedded | 0 unstamped | `[embedding]` | same |
| core evaluator | κ | 15,951 / 15,961 evaluable | 10 blocked (5 constructs, overlapping: 14 incidences) | `[embedding]`, `[[construct]]` | same |
| core bridge | κ (translated only) | 381 proved / 10,616 | 10,235 pending | `[bridge]`, `[[pending]]` | same |
| core differential | κ | not recorded (no `[differential]` section) | NOT_ESTABLISHED | — | — |
| std MIR translation | rows | 82 / 4,206 | 4,124 | `crates/uorust/std/frontier.toml` `f7d8683d…` + module files | `8b147872` 2026-11-16T15:27Z |
| std translation | distinct κ | 75 / 4,199 | 4,124 | derived | same |
| std embedding / evaluator | κ | 4,199 / 4,199; 4,199 evaluable | 0 blocked | `[embedding]` | same |
| std bridge | κ | 7 / 75 | 68 pending | `[bridge]` | same |
| Workspace lift | functions (κ unique: 1,534 rows, 1,534 κ) | 348 / 1,534 | 901 residue + 95 foreign + 190 effect | `frontier.toml` `83410f8d…` | `ccf70c61` 2026-11-22T13:48Z |
| Translator scope (`certify::SCOPE` = `uorust::{mir,lift,lex}::`) | rows | 183 lifted / 674 | 453 residue, 29 effect, 9 foreign | `frontier.toml` | same |
| Certified export | roots | 167 | 16 lifted but not exported = 16 `[[refused]]` (all join by κ) | `crates/certified/manifest.toml` `29d8e497…` | `7f5fd784` 2026-11-20T01:40Z |
| Manifest share | functions | certified 167 / translator 675 | reachable 0 / 0 | `[share]` | same; 675 ≠ 674 current scope |

How the rows join:

- All 167 roots match a currently lifted scope row on both function and κ.
- 183 − 167 = 16. All 16 are `[[refused]]`, joined by κ. This independently reconfirms E0.
- Reachability 0/0 is NOT_ESTABLISHED, not a measured zero, as E0 states.

### Freshness

- **core and std registers are older than the code that writes and reads them.** After 2026-11-16 these commits touched `crates/uorust/src`:
  - `1f008b09`: `mir/core.rs` and others, TOML 1.2 compatibility; 75 lines added, 74 removed;
  - `c4df9369`: test only, by name;
  - `b9acaebf`: production refactor of `lift.rs`, `bridge.rs` and `project.rs`; 18 lines added, 56 removed;
  - `1b705b7c`: `certify.rs` and `main.rs`;
  - `7acb2872`: `certify.rs`, `embed.rs` (+19/−5 lines) and `lib.rs`;
  - `c8ec19c4`, `7d35c21e`, `38f2d2c8`: insertions only, "Pin …" test commits.

  It is **not established** whether regenerating at `ebfb8d94` would change any core or std row. That requires a pinned SDK run, which was not performed.
- **The certified manifest is older than `b9acaebf`, `1b705b7c` and `7acb2872`.** Its `share.translator` = 675 differs by one from the 674 scope rows the current `frontier.toml` holds, so it is stale by at least that field. The 167 root identities still join exactly.
- **The workspace `frontier.toml` (`ccf70c61`) is newer than every `crates/uorust/src` commit** on main (latest `38f2d2c8`, 2026-11-22T10:24Z).

## 5. Largest generalized opportunities (authoritative registers, `ebfb8d94`)

**Translation, core.** These come from the `[[cause]]` queue, which counts rows. Each residue row has one cause, so the individual cause strings partition the 5,346 rows. The families below group cause strings. Families that overlap are marked.

| Rank | Family (generalized mechanism) | Rows | Cause strings | Note |
|---:|---|---:|---:|---|
| 1 | `mir::Ty: mut <T>`: a `&mut` of any type | 1,147 | 43 | Disjoint union of the next four rows plus 36 others (mut Ipv4Addr 10, Ipv6Addr 10, slice::Iter 9, [u32] 3, bool 3, BorrowedBuf 1) |
| 1a | `mut <int>` (u8…u128, i8…i128, usize, isize) | 429 | 12 | mut u32 73, mut u8 36, and 10 types × 32 |
| 1b | `mut Wrapping<int>` / `mut Saturating<int>` | 408 | 24 | 216 + 192 |
| 1c | `mut fmt::Formatter<'_>` | 274 | 1 | Includes 1 duplicate-κ row (slice `do_panic::runtime#3`) |
| 2 | Iterator associated `Item` / Iterator-bounded instantiation | 417 | 52 | `Iterator::fold` `<u32 as Iterator>::Item` 136, `Self::Item` 92, `I::Item` 57, `Instantiation: u32 bounded by Iterator` 28, and others; overlaps the Call family |
| 3 | `Atomic<…>` (any) | 337 | 24 | Atomic<int> 220, sync::atomic::Atomic<int> 62, Atomic<*mut u32> 22, Atomic<bool> 19, … |
| 4 | Closures / `impl Fn*` | 255 | 106 | `impl FnMut` 76; overlaps Call |
| 5 | Loop shapes (header exit not on an order of naturals; loop nested in a loop) | 169 | 39 | Direct 34 + 24, plus callees that stop there |
| 6 | `ProjectionElem::Subslice` (direct or via a callee such as `from_ascii_radix`) | 125 | 19 | |
| — | `mir::Rvalue::Use` | 63 | 1 | |
| — | `Rvalue::Ref` `BorrowKind::Mut` behind a shared reference | 42 | 1 | |
| — | Umbrella families: `TerminatorKind::Call` 1,706 (762 causes); `Operand::Constant` 347 (181 causes) | — | — | These are callee or constant residue that resolves when the callee's own cause is fixed; not independent work |

**Translation, std** (4,124 residue rows; `mir::Ty` causes total 3,834):

| Family | Rows |
|---|---:|
| `io::error::Error` | 809 |
| `core::fmt::Error` | 291 |
| OsStr / OsString / Path / PathBuf (8 spellings) | 419 |
| `fs::Metadata` | 44 |
| fd types (BorrowedFd, OwnedFd) | 69 |

**Evaluator, core.** There are 10 κ in 5 constructs, all memory-model intrinsics. The individual bodies are:

| Construct | Bodies | Paths |
|---|---:|---|
| `aggregate_raw_ptr` subrange and metadata | 4 | `ptr::metadata::from_raw_parts`, `from_raw_parts_mut`, `get_offset_len_noubcheck`, `get_offset_len_mut_noubcheck` (each carries both causes) |
| `ptr_mask` | 2 | `const_ptr::mask`, `mut_ptr::mask` |
| `ptr_offset_from` | 2 | `offset_from`, `offset_from_unsigned` |
| `vtable_size` / `vtable_align` | 2 | `DynMetadata::size_of`, `align_of` |

std has no evaluator blockers. Evaluator work is E2 (Agent 3): 10 bodies at most.

**Bridge, core.** There are 10,235 pending κ. By kind: signature 5,947, timeout 2,911, closure 1,115, proof 241, definition 21. The largest shapes are:

| Shape | κ |
|---|---:|
| `timeout: call` | 1,903 |
| `closure: a callee left to a dictionary` | 1,112 |
| signature `Wrapping<N>` | 743 (+216 for the `(Unit, Wrapping<N>)` tuple) |
| signature `Saturating<N>` | 629 (+192 for the tuple) |
| signature `NonZero<N>` | 459 |
| `TupleUnitNat` | 447 |
| `Result` | 389 |
| `timeout: straight` | 340 |
| `signature: an arity the body does not have` | 337 |

std's bridge has 68 pending κ; the largest shapes are `signature: List` 12 and `definition` 11.

**How the work divides.** The largest marginal *translation* lever is the `&mut T` family: 1,147 rows, 21% of core residue. Its four subfamilies share one mechanism, mutable references to non-place-local types. After that come the Iterator associated-type family and atomics.

Evaluator work is small and bounded: 10 bodies. Bridge work is the largest population, 10,235 κ. It is dominated by `timeout: call` and closure dictionaries, and is independent of translation.

These are recorded blockers, not guaranteed gains. Fixing a cause can expose a later cause in the same body.

## 6. Nonclaims

- No native measurement, regeneration, bridge replay, or differential run was performed.
- The item kinds in section 2 (const, anonymous `const _`, fn) are read from path text, not from a register field.
- Whether current code would regenerate identical registers is not established.
