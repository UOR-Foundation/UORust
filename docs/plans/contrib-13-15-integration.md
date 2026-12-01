# Integration candidate for #13, #14 and #15

Branch `wip/agent7-contrib-13-15`. Base: `origin/main` = `c38baaa8` (includes #81).
Prepared by the Wayfinder Agent 7 lane on 2026-12-01.

This branch is evidence for the owner and the author. It has no PR, nothing about it was posted on GitHub, and no contributor branch was changed. Whether it replaces #13–15 is an open owner decision (see the last section).

**Status: not compilable as committed.** The branch calls the model's export as `foreign_model::run(crate, field)`. The committed `crates/uorust/spec/foreign_model.rs` is the old one-argument export, and only the SDK regenerates it (step Q1 below). Nothing here was compiled or run under cargo. The only things run were Python checks and `cargo metadata --no-deps` probes; see "What was verified".

## Commit map

Commits are listed oldest first, and every original author is kept. The contributor stack is merged by its tip, so no contributor commit was rewritten.

| Commit | Author | What |
|---|---|---|
| `f1849d9a` | humuhumu33 | Model the Solana types the lift reads (Foreign.lex.tex), #13 |
| `8d1808e1` | humuhumu33 | Model pinocchio's AccountInfo, #13 |
| `7239b8cd` | humuhumu33 | UE-21 method threading, #13 |
| `f3b7c4fd` | humuhumu33 | UE-22 nested place writes, #13 |
| `fb42aa84` | humuhumu33 | UE-23 bytes, flags, unit enums, #13 |
| `49dc5677` | humuhumu33 | UE-24 workspace crates' types, #13 |
| `e498c4f5` | humuhumu33 | UE-25 From conversion, #13 head |
| `781ccaef` | humuhumu33 | UE-26, UE-27 Self, associated types, transmute, #14 head |
| `96d06b23` | humuhumu33 | UE-28 AccountMeta, hints, model-export workflow, #15 head |
| `b21df4cb` | Claude (lane) | Merge of `96d06b23` into main `c38baaa8`, with the conflict resolution described below |
| `cae20855` | Claude (Agent 5, cherry-picked from `26400354`) | UE-27 fix: only `core::mem::transmute` / `std::mem::transmute` is the intrinsic, plus the `shadowed` negative test |
| `8acd22df` | Claude (lane) | #13 finding: bind each foreign model to its pinned locked package, the typed refusal, and the controls |
| `df108c2f` | Kevin Knapp (cherry-picked from `006705ce`) | The model-export completeness guard, unchanged (blob `a01eab14…`) |
| `6c1125aa` | Claude (lane) | #15 finding: wire the guard, replay, and success-only upload into `model-export.yml` |
| `2472fb8b` | Claude (lane) | Hold the UE-28 controls in an array, for clippy's `useless_vec` |
| (this file) | Claude (lane) | This plan |

**Stacking.** The three PRs stack linearly, and Agent 5's report confirmed this:
- #13 is 7 commits on `d76b9548`;
- #14 is #13 plus `781ccaef`;
- #15 is #14 plus `96d06b23`.

**Conflicts against main.** All three are resolved in `b21df4cb`:
- `crates/uorust/src/lift.rs` (`method_typed`):
  - Main removed `method_nat_checked_div` and routes `checked_div` and `checked_rem` through `method_nat_checked_div_args`.
  - Resolution: main's arms are kept, and the stack's two `.into()` arms (UE-25) are added before them.
- `model/ids.toml`: both sides are kept. That is main's CI-01..05, PG-01 and CM-01..03, plus the stack's UE-21..28.
- `frontier.toml`: main's file is kept. It is generated, is **not** hand-edited, and must be regenerated (Q3).
- #81's changes need no hand resolution:
  - It changed `project.rs` (`compiler_semantics` reads `assets/compiler-semantics.txt`), the self-model scripts and the factory bundle, and all of these auto-merged.
  - The stack's `crates/uorust/Cargo.toml` `include` adds `/spec/*.rs`. That fits #81's rule that the package builds by itself (`cargo publish --dry-run`), because ingest and lift include the exports via `#[path = "../spec/…"]`.

**Plant branches.** These are evidence only and must never be merged. Each is the candidate head `2472fb8b` with one control disabled:

| Branch | Head | Disabled control | Expected failure |
|---|---|---|---|
| `wip/agent7-plant-name-only` | `e2b2560a` | the whole binding (any edge binds) | UE-28 binding test, first negative |
| `wip/agent7-plant-source` | `5f8cfbdf` | the manifest source check | `ue28-wrong-source` |
| `wip/agent7-plant-pin` | `a562c44a` | the locked identity comparison | `ue28-wrong-version` |
| `wip/agent7-plant-rename` | `35438773` | the rename check | `ue28-renamed` |
| `wip/agent7-plant-optional` | `2a4440f8` | the optional check | `ue28-optional` |
| `wip/agent7-plant-cfg` | `1e0a1fc7` | the platform (cfg) check | `ue28-inactive-cfg` |
| `wip/agent7-plant-ambiguous` | `04f99c1a` | the one-locked-package check | `ue28-ambiguous` |
| `wip/agent7-plant-edge` | `fdefb09c` | the locked-edge check | `ue28-unlocked` |
| `wip/agent7-plant-spelled` | `aba8c41b` | the refusal of a file that spells a model | the `ue28-spelled` assertion |
| `wip/agent7-plant-ue27` | `78bfe8aa` | the UE-27 intrinsic identity (last segment `transmute` accepted again) | `an_integer_read_as_a_fieldless_enum_is_its_variant_ue_27` (`shadowed` lifts) |

The patched-package case has no plant of its own:
- With `pin` disabled, `ue28-wrong-version` fails first, so that plant covers the lock comparison that also refuses `ue28-patched`.
- A single-case plant would need a test that runs `ue28-patched` alone.

## Capability IDs

None of these IDs was renumbered.

| ID | Holder | Statement (short) | State on this branch |
|---|---|---|---|
| UE-21 | #13 (humuhumu33) | a `&mut self` method returning `()` lifts as state threading (`Threading::threadedRecord`) | kept. **Also claimed by #45 figures**: open owner decision |
| UE-22 | #13 | nested place writes thread by `Threading::placeWrite` | kept |
| UE-23 | #13 | `to_le_bytes`/`from_le_bytes`/bool casts by the Prelude; enum casts | kept |
| UE-24 | #13 | a crate reads its path-dependency workspace crates' types | kept; path dependencies stay outside the foreign-model binding |
| UE-25 | #13 | `?` and `.into()` convert by the lifted `From` | kept; the merge keeps its `.into()` arms |
| UE-26 | #14 | `Self`, associated types, impl picked by argument type | kept |
| UE-27 | #14 | `match x { lits/ranges => unsafe { transmute::<uN, E>(x) } }` reads as variants | kept, **corrected** (`cae20855`) |
| UE-28 | #15 | AccountMeta constructors, pinocchio hints, model export | kept, **statement and scenario extended** with the identity binding and the `unbound-foreign-model` refusal (`8acd22df`) |

No new ID was allocated:
- The identity binding is stated under UE-28, the stack's own model ID, because it governs the same `Foreign::foreignModels`.
- Main has no ID free for it. The ledger's provisional range UE-33+ is already used up to UE-37 by other lanes, and `pr/11` uses UE-38 and above.
- If the owner wants the binding as its own capability, it needs an owner-allocated ID. Moving it means updating `model/ids.toml`, the scenario tag, and the test name suffix `_ue_28` on `a_foreign_model_binds_only_its_pinned_package_ue_28`.

## Finding 1 (#13, comment 7327200897): foreign-model identity

**The finding.** Four things combined:
- `ingest.rs::metadata` used `cargo metadata --no-deps --offline`.
- `Dep` kept only name, kind, path and inside.
- `workspace` injected `Foreign::foreignModel` for any non-path normal dependency name.
- `Foreign.lex.tex` keyed models by crate name alone.

### What changed

**Model** (`app/src/Foreign.lex.tex`):
- `ForeignModel` now records `package`, `version`, `source` and `checksum` beside `crateName` and `rust`.
- `foreignModel(wanted, field)` returns one field of a crate's model, or `""`. The fields are `"package"`, `"version"`, `"source"`, `"checksum"` and `"rust"`.
- `everyModelDeclares` now also requires a nonempty pin.
- New theorems:
  - `unmodeledCrateHasNoPin`;
  - `solanaPubkeyIsPinned`: exact package, version, source and checksum;
  - `unknownFieldIsEmpty`.
- The existing theorems take the `"rust"` field.
- The export keeps one production root with `String` parameters and a `String` result. The guard's two-root contract (Finding 2) therefore still holds.

**Pins.** These are a proposal; the author and owner must confirm them.

| crate | package | version | checksum (crates.io) |
|---|---|---|---|
| solana_pubkey | solana-pubkey | 2.4.0 | `9b62adb9c3261a052ca1f999398c388f1daf558a1b492f60a6d9e64857db4ff1` |
| solana_address | solana-address | 2.0.0 | `e37320fd2945c5d654b2c6210624a52d66c3f1f73b653ed211ab91a703b35bdd` |
| solana_program_option | solana-program-option | 2.1.21 | `21f8d02965a1f8382b55c834fc9388c95112e8b238625f5c1e6289f20573b91a` |
| solana_program_error | solana-program-error | 2.2.2 | `9ee2e0217d642e2ea4bee237f37bd61bb02aec60da3647c48ff88f6556ade775` |
| solana_instruction | solana-instruction | 2.3.3 | `bab5682934bd1f65f8d2c16f21cb532526fcc1a09f796e2cacdb091eee5774ad` |
| pinocchio | pinocchio | 0.9.3 | `b8afe4f39c0e25cc471b35b89963312791a5162d45a86578cbeaad9e5e7d1b3b` |

Every pin's source is `registry+https://github.com/rust-lang/crates.io-index`.

How the pins were chosen and checked:
- Each is the newest release in the major line that the UE-28 test names (`solana-* = "2"`, `pinocchio = "0.9"`).
- solana-address 1.x is an empty placeholder crate, so it is pinned at 2.0.0.
- Each checksum equals both the crates.io sparse-index `cksum` and the SHA-256 of the downloaded `.crate`.

Which releases the author actually took the models from is **not established**.

Spot-check of the declarations against the pinned sources:
- Present as the models name them: `Pubkey([u8; 32])`, `Address([u8; 32])`, `AccountMeta::new` and `new_readonly` with `is_writable` true/false, `pinocchio::hint::likely` and `unlikely`, `pinocchio::pubkey::Pubkey = [u8; 32]`, and `ProgramResult`.
- The models are abstractions, not equivalent restatements:
  - solana-pubkey's field is `pub(crate)`, where the model has `pub`;
  - `COption` is an enum, where the model aliases it to `Option`;
  - pinocchio's `AccountInfo` is a raw-pointer view, where the model is a value record.
- Independent verification of the declarations against the pinned source remains open.

**Ingest** (`crates/uorust/src/ingest.rs`, function `workspace`, the binding loop):
- `Dep` keeps `rename`, `optional`, `target` and `source`, read from `cargo metadata` (`ingest.rs` Dep construction).
- `LockedPackage` keeps its resolved `dependencies` entries (`lock`).
- `Cargo.lock` is read before the members.
- For each normal registry dependency whose crate has a model pin, the model is read only if every one of these holds:
  1. it is not renamed;
  2. it is not optional;
  3. it is not platform-only;
  4. its manifest source is the pinned source;
  5. the crate's own locked record lists an edge to it;
  6. exactly one locked package has its name;
  7. that package equals the pin in name, version, source and checksum.
- Any other edge to a modeled crate is recorded in `Package::unbound_models` and is not read.
- If a binding edge and an unbound edge reach the same crate (`[dependencies]` beside a `[target]` table), the binding edge wins.
- Path dependencies are skipped. They keep UE-24's route, so path-only local models stay separate.
- A source file of the crate whose path contains `<model of ` is refused as a `UorustError::Tool` error. Without this, `names.rs` would replace that file's text with a model, and `project.rs` would drop its rows.
- No new function was added and no closure, so no new self-register rows. The binding is inline in the already effectful `workspace`, and the two `.filter`/`.map` closures the stack had there are gone.

**Typed refusal** (`crates/uorust/src/admit.rs`):
- `Refusal::UnboundForeignModel { package, dependency, reason }`;
- code `unbound-foreign-model`;
- route `UR-R05` (`dependency-edge`, the route `external-path-dependency` already uses), so no new route;
- span `<package>/Cargo.toml`;
- detail: `dependency X has a model (Foreign::foreignModel) that is not bound to it: <why>; its types stay foreign`.

`project.rs::components` emits one refusal per unbound edge, beside the `ExternalPath` refusal.

**Modeled (R5/R3).** `model/ids.toml` UE-28 states the binding and the refusal, and the `@UE-28` scenario in `features/suites/engine.feature` carries the controls. Its `CONFORMANCE.md` row must be regenerated (Q3).

**Why not full metadata.** Keeping `cargo metadata --no-deps` was decided from reading the code; a run of full `cargo metadata` was refused by the session's permission check, so no run supports it.
- `ingest::metadata` projects arbitrary workspaces. These include `uorust crate` downloads and the tests' scratch workspaces, which declare dependencies such as `solana-pubkey = "2"`.
- The Justfile has no fetch or vendor step for projected workspaces.
- Full resolution with `--offline` needs every transitive dependency's manifest in the local cargo cache, which a scratch or downloaded workspace does not have.
- `--no-deps` was probed on host cargo 1.97.0 (pin 1.97.1), with no build. It reports `source`, `rename`, `optional` and `target` for registry, git, renamed, optional, `cfg(...)` and patched dependencies. It succeeds offline with a bogus `Cargo.lock`, and it never reads `Cargo.lock`.
- The binding therefore joins the manifest edge from `--no-deps` to `Cargo.lock`, which uorust already parsed.

**Controls** (`crates/uorust/tests/engine.rs`):
- `account_metas_and_branch_hints_lift_by_their_models_ue_28` (the positive Solana case) now carries the `Cargo.lock` its three pins need.
- `a_foreign_model_binds_only_its_pinned_package_ue_28`:
  - **positive:** the locked solana-pubkey 2.4.0 matches the pin, so `keys::same` lifts and there is no refusal;
  - **negatives:** in each, `keys::same` does not lift, and exactly one `unbound-foreign-model` refusal names `solana-pubkey` and the expected reason:

    | Case | Setup | Expected reason |
    |---|---|---|
    | wrong source | git dependency | "the manifest names its source" |
    | wrong version | 2.1.21 locked | "not the model's solana-pubkey 2.4.0" |
    | patched | `[patch.crates-io]` git; the lock has a git source and no checksum | "not the model's solana-pubkey 2.4.0" |
    | renamed | renamed to `pk` | "renames it to pk" |
    | optional | `optional = true` | "it is optional" |
    | inactive cfg | `cfg(any())` | "declared only for cfg(any())" |
    | ambiguous | two locked versions | "resolves 2 packages named solana-pubkey" |
    | no lock | no `Cargo.lock` | "records no edge from keys 0.1.0" |

  - **no attribution to an unrelated local type:**
    - a local `local::Pubkey(pub u64)` beside the bound model lifts `keys::width`;
    - the same crate with only an unmodeled dependency lifts it, and has no refusal;
    - a local file `src/<model of solana_pubkey>.rs` makes `project_workspace` fail with "spells a dependency model".

**Residual, not addressed:**
- Conservative refusals:
  - an optional dependency is refused even when a default feature enables it;
  - a cfg dependency is refused even when the projected platform satisfies it.
  - Both should be decided by the owner.
- A bound model's types are injected at the crate root module. A crate that also declares the same name at its root may then hit a collision. The local-type control covers a submodule only, and the root case is not established.
- The UE-28 statement's claim that the committed export equals the workflow's export is not a `just vv` gate. The workflow now prints the comparison (Finding 2).

## Finding 2 (#15, comment 7327201800): export completeness

**The finding.**
- The collection loop (`find … | while … cp … Cargo.toml || true`) accepted an empty or partial output.
- The upload ran `if: always()` with `if-no-files-found: warn`.

**Checking the real export layout.** Before wiring, the layout was checked against genuine exports:
- `crates/uorust/src/certify.rs::build_batch` reads the JSON result's `success` and `artifacts[0]`, then replays with `lexlean production verify-artifact`.
- `prism-factory/check.sh` uses `.lexlean/production/<result>/`.
- The committed bundle `prism-factory/certified/` holds `result.json`, `evidence/` and `packages/rust-std/<name>/{Cargo.toml, package.json, provenance.json, src/lib.rs}`, and its `Cargo.toml` is `[package] name = "<name>" version = "0.1.0"`.
- The guard's inventory matches that layout under `<bundle>/packages`.

**The guard.**
- Blob `a01eab1470e66315d17977f46322e08aec270025` was verified (`git rev-parse 006705ce:docs/plans/fixtures/check_model_export.py` and `git hash-object`).
- It is cherry-picked with Kevin Knapp's authorship (`df108c2f`), then moved unchanged to `scripts/ci/check_model_export.py`.
- `scripts/ci/test_model_export.py` runs its 9 controls as a script suite, listed in `scripts/ci/suites.txt`. `crates/conformance/tests/ci.rs` runs it under `just vv`'s factory `test` obligation.

**Workflow** (`.github/workflows/model-export.yml`). This is the only workflow changed; `bootstrap.yml` is untouched. Exact changes:
1. **Build.** It runs `lexlean production build … --diagnostic-format json`. The last stdout line must report `success: true` and exactly one artifact; that artifact is the bundle. Previously the build ran in human format, piped through `tee`.
2. **Replay.** It runs `lexlean production verify-artifact '<bundle>' --diagnostic-format json`, which must report `success: true`. The previous workflow did not replay.
3. **Completeness.** `python3 -I scripts/ci/check_model_export.py app/<bundle>/packages` must pass, and its inventory is kept as `export-inventory.json`.
4. **Export contents.** The export is the whole bundle (`export/bundle`, provenance and evidence included), plus the targets, the request, the build JSON and log, the replay JSON, `verify.log` and the inventory. Previously it held only `lib.rs` and a best-effort `Cargo.toml`.
5. **Comparison with the committed exports.** The run prints whether `crates/uorust/spec/<root>.rs` equals the export. It does not gate on this, because this run is what a stale export is regenerated from.
6. **Uploads.**
   - `model-export-<sha>` is uploaded only `if: success()`, with `if-no-files-found: error`.
   - A failed run uploads its logs as `model-export-diagnostics-<sha>` (`if: failure()`), never as the export.
   - `model-export-<sha>` remains the one authoritative model-export artifact.

The SDK invocation (`sdk()`, the image check), the triggers, the permissions and the pinned action SHAs are unchanged.

## What was verified (by this lane)

| Check | Result |
|---|---|
| Guard blob hash | `a01eab14…`, matches the finding |
| Guard self-test, `python3 -I check_model_export.py --self-test` | 9/9 OK |
| `python3 -I scripts/ci/test_model_export.py` | 9/9 OK |
| Guard plants: each check removed in turn | duplicate → `test_duplicate` fails; version → `test_wrong_version` fails; empty source → `test_empty_source` fails; completeness → `test_empty` and `test_one_root` fail; link → `test_link` fails |
| Workflow YAML | parses; the export step passes `bash -n` |
| Emulation of the post-build stage, with a stubbed `sdk` and a genuine-layout bundle | complete → kept, 14 files, both exports reported equal. No replay, empty, one root, no manifest, duplicate, wrong version, empty source → exit 1, nothing kept |
| `cargo metadata --no-deps --offline` probes (host cargo 1.97.0, no build) | fields and behaviour as described under Finding 1 |
| `rustfmt --edition 2021 --check` on every edited `.rs` (host rustfmt 1.9.0, toolchain 1.97) | clean |
| Pins | index `cksum` = `.crate` SHA-256 for all six |

**Not established:**
- compilation;
- any cargo test, including the new and changed engine tests and the UE-27 fix on this base;
- the regenerated export;
- `just generate` outputs;
- ceilings;
- the UE-18 ratchet;
- `just vv`;
- the model's theorems under Lean;
- the workflow on GitHub;
- declaration equivalence with the pinned sources.

## Generated files that need regeneration (none hand-edited)

1. **`crates/uorust/spec/foreign_model.rs`.** This comes first, because the branch does not compile without it. It is the `lexlean production` export of `Uorust.Foreign.foreignModel`. `place_write.rs` should come out byte-identical, since its model is unchanged; this needs confirming.
2. **`just generate`:**
   - `fmt`;
   - `self-model-write`: the `app/src/*.lex.tex` facets that cite moved source lines;
   - `fixtures`: thermostat-prism, whose `Prelude.lex.tex` and manifest the stack changed;
   - `prove-fixture`: `crates/uorust/tests/fixtures/mir-path/lift-verdicts.toml`;
   - `prove`: `lift-verdicts.toml`;
   - `register`: `frontier.toml`, which is main's file today;
   - `model-write`: `CONFORMANCE.md`, for the UE-21..28 rows and the amended UE-28.
3. **Core and std registers** (`crates/uorust/core/frontier.toml`, `crates/uorust/std/frontier.toml`): `lift.rs` changed, so run `just core-gate` and the std equivalent, and rewrite them only through their recipes if the gate says so.
4. **`crates/certified/*`:** the edits to `lift.rs` and `lex.rs` lie in the certified scope. Any certified function whose κ changed must be re-exported through `just certified-project` / `certified-sync`, or `certified.yml` on main. That is the E1 lane's area, and the owner decides how it lands.

## SDK qualification plan (to run later, only when the lead frees SDK capacity)

Set `S=/tmp/claude-0/-home-user-UORust/e539e6b4-9bd2-5509-938d-a08f940bb427/scratchpad`. Each step is one bounded `qualify.sh` job, and outputs are copied out of `$S/q` immediately.

**Q1: Export.**
- Run on the head `H` of `wip/agent7-contrib-13-15`, label `a7exp`.
- The command is the `model-export.yml` step body run in the SDK, from `cd app` onwards:
  1. `lexlean lock`;
  2. `production targets`;
  3. write the request: the same two roots at 0.1.0;
  4. `production build --diagnostic-format json`;
  5. `verify-artifact`;
  6. `lexlean verify --all`;
  7. `python3 -I ../scripts/ci/check_model_export.py <bundle>/packages`.
- Copy `<bundle>/packages/rust-std/{foreign_model,place_write}/src/lib.rs` into `crates/uorust/spec/`.
- Commit them as generated output ("Regenerate the model's exports"); call that commit `E`.
- Keep `result.json`, `provenance.json` and the logs as evidence.
- Pass condition: the build succeeds, the replay succeeds, the guard passes, and every Foreign theorem verifies.

**Q2: Targeted tests at `E`** (label `a7t`):
```
cargo test --locked -p uorust --test engine -- _ue_2 \
  && python3 -I scripts/ci/test_model_export.py
```
- The filter covers UE-20..28, including `a_foreign_model_binds_only_its_pinned_package_ue_28`, `account_metas_and_branch_hints_lift_by_their_models_ue_28` and the UE-27 test.
- Also run the `project.rs` unit tests: `cargo test --locked -p uorust --lib project::tests`.

**Q2p: Plants.**
- Rebuild each `wip/agent7-plant-<x>` on `E` by `git cherry-pick wip/agent7-plant-<x>` onto `E`, giving branch `wip/agent7-plant-<x>-e`.
- Run, for each, `cargo test --locked -p uorust --test engine a_foreign_model_binds_only_its_pinned_package_ue_28`. For the ue27 plant, run `cargo test --locked -p uorust --test engine an_integer_read_as_a_fieldless_enum_is_its_variant_ue_27` instead.
- Each must FAIL, and the panic must name the expected case (see the plant table). A plant that passes means that control does not bite.

**Q3: Generate at `E`** (label `a7gen`):
- Run `just generate`, then commit the outputs as `G`.

**Q4: Ceilings at `G`.** Read the honesty line of `frontier.toml`:

| Measure | Requirement |
|---|---|
| lifted | report the count |
| residue | in the 900–901 band, never above 901 |
| foreign | ≤ 95 |
| effect | ≤ 190 |

- On the stale base the stack measured foreign 98/100 (Agent 5's report), which is a real risk here.
- If any ceiling is exceeded, stop: no vv. Report the rows that exceed it.

**Q5: UE-18 ratchet at `G`:**
```
cargo test --locked -p repo-conformance --test ratchet
```
- It must pass, so that no more uncertified translator functions exist than at the parent.
- If certified κ changed, the certified re-export (item 4 above) comes first, and is the E1 lane's.

**Q6: Exact-head `just vv`** at the final head, label `a7vv`, only if Q4 and Q5 pass.

Record every log's SHA-256. A fail-fast `vv` only establishes the first failing gate.

## Open owner decisions

1. **UE-21 allocation.** #13 and #45 figures both claim UE-21:
   - figures used it first, by commit and by PR-open time;
   - the ledger reserves UE-32 for figures if they are renumbered;
   - this branch keeps UE-21 for the stack and resolves nothing.
2. **Landing shape.** One of:
   - this branch replaces #13–15 as one PR, keeping every original author;
   - it lands as updates to #15's stack: the author takes the merge and the fixes;
   - the author rebases the stack once and takes the fixes as their own commits.
   
   This lane opened no PR and wrote to no contributor branch.
3. **Pins.** Confirm or replace the six package pins, and decide whether declaration equivalence against the pinned sources must be verified before admission.
4. **Binding scope.** Decide whether the binding is a separate capability with an owner-allocated ID, or stays under UE-28.
5. **Conservative refusals.** Decide whether optional and cfg edges should be decided by features and platform instead of being refused.
6. **Workflow.** `model-export.yml` is a contributor-added workflow, so its acceptance remains an owner decision (Agent 5's report), now with the completeness and replay changes above.
7. **UE-27 scope.** Remaining items:
   - text-level shadowing by a local `mod core`;
   - the check that `#[repr(uN)]` matches the transmute width;
   - MIR-resolved callee identity under `--mir`.
