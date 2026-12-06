# Single integration candidate for #13, #14 and #15

| | |
|---|---|
| Branch | `wip/agent7-contrib-13-15`, local head: the commit that adds this file |
| Base | main `39a36626`, merged in at `adc0fc17` |
| Supersedes | #15 (humuhumu33's same-repo branch `foreign-builders` @ `96d06b23`; never pushed to). The owner closed #13 and #14 unmerged, and their whole scope is here |
| Status | Not admitted. Source-level work only: no SDK job, no push since `c1cbd61f`, no PR, no comment |

The candidate **compiles, passes clippy and passes its host-runnable tests**.

Every new UE-28 identity-binding control, and the UE-28 positive test, still need the regenerated model export:
- `crates/uorust/spec/foreign_model.rs` is the old export: the same `run(Str) -> Str` signature, but the old data.
- Only the SDK regenerates it. It has not been hand-edited.

## Owner directions and where each stands

| # | Direction | State | Evidence |
|---|---|---|---|
| 1 | One attributed replacement PR | Branch ready; PR body drafted at the end. **Not opened** | All nine humuhumu33 commits and Kevin Knapp's commit keep their original authorship (commit map) |
| 2 | UE-21 stays with #45; threading gets a verified free ID | **UT-01** | "Capability IDs": every two-digit UE number is taken |
| 3 | Semantic correspondence with the pinned upstream source | Done, by reading the upstream source; anything that does not correspond is corrected or refused | Correspondence table |
| 4 | Optional, cfg and renamed dependencies refused, each with a negative control | Done; default-features-off is refused too | Cases in `a_foreign_model_binds_only_its_pinned_package_ue_28`. SDK-only: the test needs the regenerated export |
| 5 | Stale lock: a changed-manifest negative and a real pinned positive | Done | `ingest.rs` binding; cases `ue28-stale-package`, `ue28-stale-requirement`, `ue28-no-edge`, `ue28-edge-mismatch`. SDK-only, as in 4 |
| 6 | UE-27 fails closed: no lift by textual name | Done, tests first, one plant per rule | Host: the test failed before the change and passes after; 6 plants bite |
| 7 | Model-export workflow and guard; the SDK steps proving regeneration, replay, completeness and byte identity | Kept; steps Q1–Q6 | Guard 9/9 and its plants (earlier pass) |
| 8 | Foreign ceiling 95; no hand-edited exports | No export or generated file was hand-edited. **The ceiling is not established**: that needs `just generate` (Q3) | "Ceilings" |

## Commit map (first parent, oldest first)

Contributor commits, all by **humuhumu33**:

| Commit | PR | Content |
|---|---|---|
| `f1849d9a` … `e498c4f5` | #13 | models, AccountInfo, threading, place writes, bytes, workspace types, From |
| `781ccaef` | #14 | Self and associated types, transmute |
| `96d06b23` | #15 | AccountMeta, hints, model-export workflow |

Integration commits, all by the lane (Claude) except `df108c2f`:

| Commit | Change |
|---|---|
| `b21df4cb` | Merge onto main `c38baaa8` |
| `cae20855` | UE-27 identity fix (Agent 5's `26400354`) |
| `8acd22df` | First identity binding |
| `df108c2f` | The completeness guard. **Author: Kevin Knapp**, cherry-picked from `006705ce` |
| `6c1125aa` | Guard wired into `model-export.yml` |
| `2472fb8b` | Clippy fix |
| `c1cbd61f` | First plan; the last pushed head |
| `8b3b2fa9` | Threading moves to UT-01; UE-21 left to #45 |
| `ba1dbff0` | Model-first: pin lines, corresponded declarations and stale-lock controls (tests first) |
| `a622bddb` | Merge fix: main's new lift test candidates get the stack's `threads` field |
| `8517a70c` | Binding against a validated lock |
| `3e594e7f` | Tests first: UE-27 identity and width controls |
| `db560557` | UE-27 fail-closed identity and repr width |
| `790a2658` | Block-level `core` shadow control (see the correction under UE-27) |
| `adc0fc17` | Merge main `39a36626` (#94 E1, #92 CI-07, #95). One conflict, `model/ids.toml`, resolved by union |
| `c694ad44` | UE-22 reconciled with main's TEST-02 pins |
| `55aeead8` | Bridge and embed byte-stability tables repinned for the stack's Prelude |

## Capability IDs

| ID | Capability |
|---|---|
| UT-01 | Method threading (humuhumu33's UE-21, `7239b8cd`). Provisional, pending the owner's allocation |
| UE-22 | Nested place writes |
| UE-23 | Bytes and casts |
| UE-24 | Workspace types |
| UE-25 | From |
| UE-26 | Self and associated types |
| UE-27 | Transmute, fail-closed |
| UE-28 | Builders, hints and the export, **plus the identity binding** |

UE-21 is left to #45's figures, which claimed it first.

**Evidence that UT-01 is free** (run in `/home/user/UORust`, 2026-12-02):
1. **The ID format allows only two digits.** `crates/model/src/lib.rs` `id_is_well_formed` accepts two uppercase letters, a hyphen and two digits; its own test refuses `UE-010`. So UE-136 (the first number above #11's range) is not well formed.
2. **Every two-digit UE number is taken.** I ran `git grep -oE '\bUE-[0-9]{2}\b'` over `model features crates docs CONFORMANCE.md` on main, on the 12 open PR heads (from `gh api repos/UOR-Foundation/UORust/pulls?state=open`), and on every remote and local branch. It found every number from UE-01 to UE-99.
3. **The UT prefix is unused.** `git grep -E '\bUT-[0-9]{2}\b|_ut_[0-9]{2}\b'` matches nothing on any of 172 refs. `git log --all -G'\bUT-[0-9]{2}\b|_ut_[0-9]{2}\b' -E` also finds nothing.
4. **The meta-gate accepts it.** The meta-gate reads an ID back from a test name only for prefixes the register uses (`crates/conformance/src/meta.rs`). Registering UT-01 is therefore what makes `_ut_01` count.
   - On the host, `cargo test -p repo-model` passes `the_id_register_is_well_formed_cm_02` and `model_is_consistent_cm_01`.
   - Only the CONFORMANCE.md rendering check fails, because that file is generated and stale.

**Collision, reported and not resolved.** #11 (`tool/source-span-context`, `e7d21759`) registers UE-21 … UE-28 (and on to UE-135) for *other* capabilities. For example, its UE-22 is numeric parameter macros and its UE-27 is qualified associated functions. The ledger allocates UE-22..28 to this stack, so this is for the owner to decide.

## Correspondence of each admitted model with its pinned upstream source

- Sources are the `.crate` files from static.crates.io. Each file's SHA-256 equals the index `cksum`, which is the pin.
- The revision is the upstream git revision recorded in the crate's `.cargo_vcs_info.json`.
- `file:line` references are into that crate.

| Model crate | Pin | Revision | Upstream declaration | Model declaration | Verdict |
|---|---|---|---|---|---|
| solana_pubkey | solana-pubkey 2.4.0, `9b62adb9…` | `483720e2` | `src/lib.rs:166` `pub struct Pubkey(pub(crate) [u8; 32]);` | `pub struct Pubkey([u8; 32]);` | Corresponds. **Corrected**: the model's field was `pub`, wider than upstream's |
| solana_address | solana-address 2.0.0, `e37320fd…` | `2f663038` | `src/lib.rs:96` `pub struct Address(pub(crate) [u8; 32]);` | `pub struct Address([u8; 32]);` | Corresponds; corrected the same way. `Copy` exists only under the `copy` feature, and the model claims no derives |
| solana_program_option | solana-program-option 2.1.21, `21f8d029…` | `8a085eeb` | `src/lib.rs` `#[repr(C)] pub enum COption<T> { None, Some(T) }` | `pub enum COption<T> { None, Some(T) }` | Corresponds. **Corrected**: the model was `pub type COption<T> = Option<T>;`, which claimed every Option method. COption's own methods are not modeled, so calls to them stay residue |
| solana_program_error | solana-program-error 2.2.2, `9ee2e021…` | `a5a56cb9` | `src/lib.rs:33` `ProgramError` (26 variants, including `BorshIoError(String)`); `:28` `ProgramResult` | the same variants, in order, and the same alias | Corresponds. **Corrected**: `BorshIoError` was a unit variant and now carries `String` |
| solana_instruction | solana-instruction 2.3.3, `bab56829…` | `f6cd41ac` | `src/account_meta.rs:25` the fields; `:61` `new` (writable true); `:97` `new_readonly` (writable false); `src/lib.rs:97` `Instruction`, under `cfg(feature = "std")`, which is a default feature | the same | Corresponds under default features; default-features-off is refused. Its `Pubkey` is solana_pubkey's, so the pin line lists `solana_pubkey` and the model binds only together with it |
| pinocchio | pinocchio 0.9.3, `b8afe4f3…` | `3a62aff8` | `src/pubkey.rs:24` `pub type Pubkey = [u8; 32]`; `src/program_error.rs:9` `ProgramError` (unit `BorshIoError`); `src/lib.rs:263` `ProgramResult`; `:267` `pub mod hint` (`likely` and `unlikely` return their argument) | `pub mod pubkey {..}`, `pub mod program_error {..}`, `ProgramResult`, `pub mod hint` | Corresponds. **Corrected**: Pubkey and ProgramError were at the crate root, where pinocchio has neither |
| pinocchio `account_info::AccountInfo` | (same) | (same) | `src/account_info.rs:133` `pub struct AccountInfo { raw: *mut Account }`. Every reader dereferences the raw pointer in `unsafe`, and copies alias one account | (removed) | **Refused, not modeled.** A value record cannot state aliasing through a shared raw pointer. Readers stay foreign. This drops humuhumu33's `8d1808e1` model, which is an owner and author decision |

## UE-28 binding (`crates/uorust/src/ingest.rs`, `workspace`)

**How the model is consulted:**
- `Foreign::foreignModel(crate)` returns the pin line: `package version source checksum`, followed by the crates whose models the declarations name.
- `Foreign::foreignModel(pin line)` returns the declarations.
- Only the exact identity therefore reaches the declarations; the theorem `anotherReleaseHasNoModel` covers this.

**A model is read only when all of the following hold:**
- The edge is a normal registry dependency that is unconditional, unrenamed and non-optional, and keeps its default features.
- Its manifest source is the pin's.
- No workspace `[patch.*]` or `[replace]` names it.
- Cargo.lock has the crate's own record at its manifest version, with exactly one edge of that name.
- Exactly one locked package has that name, and it agrees with the edge's version and source where the edge states them.
- The locked version satisfies the manifest requirement (`semver::VersionReq`).
- That package equals the pin: name, version, source and checksum.
- Every crate the pin line lists is bound too.

Anything else becomes an open `unbound-foreign-model` refusal (UR-R05) naming the dependency and why. In addition:
- If one of the crate's own files has a path that spells a model, the projection is refused.
- Path dependencies keep UE-24's route.

**Why `--no-deps` rather than full `cargo metadata`.** Full offline resolution needs every dependency's manifest in the local cache. Scratch and downloaded workspaces have none, and the Justfile vendors nothing. This comes from reading the code. The one run of full metadata was refused by the permission check earlier and was not retried. So the binding uses `--no-deps` plus a validated Cargo.lock.

**Controls** (`crates/uorust/tests/engine.rs`):
- **Positive:** `account_metas_and_branch_hints_lift_by_their_models_ue_28`, and the positive case of `a_foreign_model_binds_only_its_pinned_package_ue_28`. Both use real pinned checksums and a lock edge that satisfies the requirement.
- **Negatives:** each expects one refusal naming the reason:

  | Case | Setup |
  |---|---|
  | wrong source | git dependency |
  | wrong version | another locked version |
  | manifest-patched | `[patch]` in the workspace manifest |
  | lock-patched | patched in the lock only |
  | renamed | dependency renamed in the manifest |
  | optional | `optional = true` |
  | inactive cfg | target-only dependency |
  | default-features off | `default-features = false` |
  | two locked versions | the lock resolves the name twice |
  | no lock | no Cargo.lock |
  | stale own version | the manifest changed after locking |
  | stale requirement | `^3` against locked 2.4.0 |
  | no edge | the lock records no edge to it |
  | mismatched edge | the edge names `solana-pubkey 2.1.21` |
  | instruction alone | solana-instruction without solana-pubkey |

- **Further checks:** no model is attributed to a local `Pubkey`, and a source file whose path spells a model is refused.
- **On the host now:** both UE-28 tests fail at their positive step (`builder::metas lifts: []`, `same lifts: []`). That is expected with the old export. **They are SDK-only until Q1.**

## UE-27 fail-closed identity and width

`core::mem::transmute` or `std::mem::transmute` is read as the intrinsic only when both of these hold:

1. **`Package::std_paths` holds.** Ingest scans every source file's tokens. Any of the following clears it:
   - a `core` or `std` ident that is not followed by `::`, or that follows a binder (`mod fn struct enum union trait type const static crate as let`);
   - a macro outside the standard list;
   - an attribute outside the built-in and tool attributes;
   - a derive outside the nine standard derives;
   - a file that does not tokenize.
2. **The target enum carries exactly `#[repr(uN)]` of the transmuted integer.** A compound or repeated repr counts as no width.

Both checks are in `transmute_in` (`crates/uorust/src/lift.rs`). They add no new function or closure.

**Tests first.** `an_integer_read_as_a_fieldless_enum_is_its_variant_ue_27` plants nine crates:
- a local `mod core`;
- `extern crate alloc as core`;
- `use alloc_shim as std`;
- an item macro;
- a foreign attribute;
- no repr;
- `repr(u16)`;
- `repr(C, u8)`;
- a block-level `use crate::fake as core`.

On the host, the test failed before `db560557` (`ue27-local-core: code lifts: ["codes::Code::default", "codes::code"]`). After `db560557` it passes, twice, and also at the post-merge head.

**Plants** were run on the host at code head `55aeead8`. Each is the head with one rule disabled:

| Plant branch (local) | Rule disabled | Result |
|---|---|---|
| `wip/agent7-plant-ue27` `2717cec6` | identity: last segment `transmute` accepted | FAILED: `shadowed lifts: [... "codes::shadowed" ...]` |
| `wip/agent7-plant-ue27-std-paths` `c4bce9a0` | the lift's `std_paths` check | FAILED: `ue27-local-core: code lifts` |
| `wip/agent7-plant-ue27-core-binding` `98832d6e` | the token binder/path rule | FAILED: `ue27-local-core: code lifts` |
| `wip/agent7-plant-ue27-macro` `a2a5b116` | the macro rule | FAILED: `ue27-macro: code lifts: ["codes::code"]` |
| `wip/agent7-plant-ue27-attribute` `510056d5` | the attribute rule | FAILED: `ue27-attribute: code lifts: ["codes::code"]` |
| `wip/agent7-plant-ue27-repr` `9aef4f12` | the repr width check | FAILED: `ue27-no-repr: code lifts: ["codes::code"]` |

**Correction to `790a2658`'s message.** That commit says the binder plant does not bite. The plant used then was faulty:
- It wrote `false && !path || binder`. Because `&&` binds tighter than `||`, `binder` stayed active.
- With `(!path || binder)` disabled, the test fails, as the table shows.
- So the binder rule is not redundant.

## UE-28 plants (SDK-only: they need the regenerated export)

These are local branches at `55aeead8`, named `wip/agent7-plant-<name>`. Each is expected to make `a_foreign_model_binds_only_its_pinned_package_ue_28` fail at the named case:

| Plant | Commit | Expected failing case |
|---|---|---|
| `name-only` | `2e362ae3` | the first negative |
| `rename` | `474bc3b8` | `ue28-renamed` |
| `optional` | `6625d3ce` | `ue28-optional` |
| `cfg` | `f38bea6d` | `ue28-inactive-cfg` |
| `default-features` | `a3e88a84` | `ue28-no-default-features` |
| `source` | `7ee91e26` | `ue28-wrong-source` |
| `patch` | `2b6d9e2c` | `ue28-patched` |
| `own-record` | `674c2468` | `ue28-unlocked` |
| `edge` | `e37cbbf6` | `ue28-no-edge` |
| `ambiguous` | `3c3ed4d8` | `ue28-ambiguous` |
| `edge-identity` | `8de21f7f` | `ue28-edge-mismatch` |
| `requirement` | `38aba05a` | `ue28-stale-requirement` |
| `pin` | `870c8e4e` | `ue28-wrong-version` |
| `requires` | `baa3c910` | the solana-instruction-alone block |
| `spelled` | `5bfdbb9a` | `ue28-spelled` |

## Semantic merge fixes found by the host tests

- **`a622bddb`.** Main's lift tests (`c8ec19c4`) build `Candidate` without the stack's new `threads` field. Fix: set `threads: false`.
- **`c694ad44`.** Main's TEST-02 pins two arms that this stack changes:
  - `p.z = 3`, a field the struct does not have: main's residue "a field update of P" is kept, and the place write now states it.
  - `o.inner.n = 2`: main pinned it to `Residue::Statements`. Lifting exactly that write is UE-22's capability, so the assertion now checks the `placeWrite` record. This supersedes main's pin; the owner may want to note that.
- **`55aeead8`.** The bridge and embed byte-stability tables each move one entry:
  - The entry is `src/Prelude.lex.tex`, `41c1dd7c…` → `f879eaf3…`. The new value is the sha256 of the stack's Prelude, and is the digest the stack already wrote into the thermostat manifest.
  - It was updated by the tests' own documented procedure.
  - These are test tables, not evaluator semantics. The E2 writer's branch also edits embed.rs's table, so expect a one-line merge there.

## Overlap with #11 and #45, and how to reconcile it

| Shared item | #11 `e7d21759` | #45 `d0b3fca8` | Reconciliation without duplication |
|---|---|---|---|
| ID UE-21 | figures | figures (first claim) | UT-01 here; UE-21 stays with figures (#45) |
| IDs UE-22..UE-28 | other capabilities under the same numbers | — | Owner allocation. This branch keeps the ledger's numbers. #11 would have to renumber; every two-digit UE is taken, so that likely needs a new prefix |
| `model/ids.toml`, `features/suites/engine.feature` | edits | edits | Union of rows and scenarios |
| `CONFORMANCE.md` | edits | edits | Regenerated by `just model-write`; never merged by hand |
| `crates/uorust/src/{lift,ingest,project,names,facts,admit}.rs`, `crates/uorust/tests/engine.rs` | edits | edits | No shared capability symbol. `threadedRecord`, `foreignModel`, `transmute_in`, `SelfAssoc`, `written_discriminants`, `workspace_deps` and `unbound-foreign-model` occur only here (`git grep` counts per head). The overlap is textual: whichever lands second rebases. Neither PR's figures or source-span work is duplicated |
| `crates/uorust/src/embed.rs` | edits | edits | One test-table line here; no evaluator semantics (the E2 writer's) |
| Prelude (`crates/uorust/assets/project/src/Prelude.lex.tex`) | edits | — | Compare the definitions each side adds before merging; #11 adds its own |
| `crates/uorust/Cargo.toml` | edits | — | Textual merge; the second to land rebases |
| Thermostat fixture `Prelude.lex.tex` and `uorust.manifest` | edits | manifest | Generated: regenerate after the second lands |
| mir-path `lift-verdicts.toml` | edits | — | Generated: regenerate after the second lands |

## What was run on this host

All runs were offline (no network for cargo), with no SDK, with `CARGO_TARGET_DIR` in scratch and debug info off.

| Command | Result |
|---|---|
| `cargo check -p uorust --lib --tests` | clean (after the `threads` merge fix) |
| `cargo clippy -p uorust --all-targets --all-features -- -D warnings` | clean, at `adc0fc17` and at the UE-27 commits |
| `cargo test -p uorust --lib` | **327 passed, 0 failed**, twice, at `55aeead8` |
| `cargo test -p uorust --test engine -- _ue_2 _ut_01` | 7 passed (UT-01, UE-22..27); 2 failed (both UE-28, as expected); twice, at `adc0fc17` |
| `cargo test -p repo-model` | 6 passed; 1 failed (the CONFORMANCE.md rendering: generated, stale) |
| `python3 -I scripts/ci/test_model_export.py` | 9 tests, OK |

The guard blob, its plants and the workflow emulation ran in the first pass.

Not run:
- the full engine suite (its MIR-path tests dump the whole workspace);
- `repo-conformance`;
- `just`;
- the SDK, the export, or Lean.

## Ceilings (foreign 95, residue 900–901, effect 190)

- **Not established.** They need Q3.
- The fix commits here add no function, and no closure (closures are rows).
- The stack itself adds syn-typed functions (`written_discriminants`, `SelfAssoc::visit_type_mut`). These are likely foreign rows; on its stale base the stack measured foreign 98–100.
- If Q3 shows foreign above 95, that goes to the owner with the numbers from the regenerated `frontier.toml`. **No loosening is proposed.**

## SDK qualification steps (for the lead's job; not run)

Use `S=/tmp/claude-0/-home-user-UORust/e539e6b4-9bd2-5509-938d-a08f940bb427/scratchpad`. Run one bounded `qualify.sh` job per step, each on an exact SHA.

**Q1: regeneration, replay, completeness.** Label `a7exp`, on head `H`, in `app/`. Run the `model-export.yml` step body:
1. `lexlean lock`.
2. `lexlean production targets --diagnostic-format json > production-targets.json`.
3. Write the two-root request: `foreign_model` → `Uorust.Foreign.foreignModel` and `place_write` → `Uorust.Threading.placeWrite`, both at 0.1.0.
4. `lexlean production build --request production-request.json --diagnostic-format json`. **Regeneration** passes if the last JSON line is `success: true` with exactly one artifact.
5. `lexlean production verify-artifact <bundle> --diagnostic-format json`. **Replay** passes if it reports `success: true`.
6. `lexlean verify --all`. **The model's theorems** must pass, including:
   - `solanaPubkeyIsPinned`
   - `solanaPubkeyIsThirtyTwoBytes`
   - `anotherReleaseHasNoModel`
   - `foreignCratesAreDistinct`
   - `everyForeignModelDeclares`
7. `python3 -I ../scripts/ci/check_model_export.py <bundle>/packages`. **Completeness** passes if the inventory holds exactly `foreign_model` and `place_write` at 0.1.0.

Then:
- Copy `<bundle>/packages/rust-std/{foreign_model,place_write}/src/lib.rs` to `crates/uorust/spec/`.
- Commit them as generator output. Call that commit `E`.
- Keep `result.json`, the `provenance.json` files and the logs.

**Q1b: byte identity.** At `E`, run the same build again. For each root, `cmp` the fresh `<bundle>/packages/rust-std/<root>/src/lib.rs` with `crates/uorust/spec/<root>.rs`; they must be equal. `place_write.rs` should also equal the currently committed file. The workflow prints the same comparison ("equals" or "differs").

**Q2: tests at `E`.** UE-28's two tests can pass only here. All must pass:
```
cargo test --locked -p uorust --lib
cargo test --locked -p uorust --test engine -- _ue_2 _ut_01
python3 -I scripts/ci/test_model_export.py
```

**Q2p: plants at `E`.**
- Cherry-pick each `wip/agent7-plant-<x>` onto `E`.
- Run the named test: the UE-28 binding test for the UE-28 plants, the UE-27 test for the `ue27*` plants.
- Each must FAIL at its case.
- The UE-27 plants already bite on the host.

**Q3: `just generate` at `E`.** Commit the outputs as `G`:
- the self-model facets;
- the thermostat fixture;
- the mir-path verdicts;
- `lift-verdicts.toml`;
- `frontier.toml`;
- `CONFORMANCE.md`.

**Q4: ceilings at `G`.** Read the honesty line in `frontier.toml`:
- residue ≤ 901 (900–901 band);
- foreign ≤ 95;
- effect ≤ 190.

On any excess, stop and report the rows to the owner.

**Q5: translator ratchets at `G`.**
- `cargo test --locked -p repo-conformance --test ratchet` (UE-18).
- CI-07's pull-request ratchet, run as main runs it.
- `lift.rs` and `lex.rs` are in the certified scope. If a certified κ changed, the certified re-export goes through the E1 path first.

**Q6:** exact-head `just vv`, only if Q4 and Q5 pass. Record every log's SHA-256.

## Open owner decisions

1. **IDs:** confirm UT-01, or allocate another ID for threading. Settle UE-22..28 against #11's identical numbers.
2. **Pins:** confirm the six pins in the correspondence table.
3. **AccountInfo:** accept removing pinocchio's AccountInfo model (humuhumu33's `8d1808e1`) until aliasing is modeled.
4. **Refused dependency shapes:** optional, cfg, renamed and default-features-off dependencies stay refused, as directed. Is any of them ever to be modeled?
5. **TEST-02:** accept that UE-22 supersedes main's TEST-02 pin on `o.inner.n = 2`.
6. **Foreign ceiling:** if Q4 exceeds 95, decide with the numbers. Nothing is loosened here.
7. **UE-27 reach:** the rule fails closed on any non-standard macro, attribute or derive anywhere in the crate, which costs lifts in such crates. Widening it needs an owner-approved resolution source, such as MIR callee identity.

## Draft PR body (to be opened only when the lead releases it after qualification)

> **Integrate #13–#15 (humuhumu33) onto main as one attributed candidate; supersedes #15**
>
> This brings the whole #13/#14/#15 stack onto main `39a36626`: nine commits by @humuhumu33, with their authorship kept. It adds the corrections the admission reviews required:
> - Foreign models are bound to an exact locked package: the pin, a validated lock edge, and the manifest requirement. An unbound dependency gets the typed refusal `unbound-foreign-model`.
> - Each model is checked against its pinned upstream source. pinocchio's AccountInfo is refused.
> - UE-27 reads `transmute` only when the intrinsic's identity and the repr width are established.
> - The model export must be complete and replayed, and is kept only on success, using Kevin Knapp's guard (authorship kept).
> - Threading moves to UT-01, and UE-21 stays with the figures claim.
>
> Qualification:
> - SDK export, replay, completeness and byte identity: *(log SHAs)*
> - `just generate`: *(ceilings)*
> - ratchets: *(result)*
> - exact-head `just vv`: *(log SHA)*
>
> Supersedes #15. The owner closed #13 and #14. Every commit is traced in `docs/plans/contrib-13-15-integration.md`.
>
> 🤖 Generated with [Claude Code](https://claude.com/claude-code)
>
> https://claude.ai/code/session_0114De5pETYp53BP6DfohK7F

The draft names @humuhumu33 deliberately, so that the contributor is notified when the PR is opened.
