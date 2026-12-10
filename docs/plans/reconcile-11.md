# Reconciliation of PR #11 against integration/accel-1 (lane E11)

Source: PR #11 head `e7d21759a6836473861189fe51fd1212460fdcb3` (`origin/tool/source-span-context`),
model register of 141 IDs (6 SM, 135 UE). Staging base: `integration/accel-1` at `29401555`.
Allocation: `docs/plans/id-allocation.md`, section Q18 (owner-approved). This file is an
inventory and workstream record; it grants no admission, scope waiver or ratchet exception.

## Method

- Each source row was mapped to the commit that introduced its tests on #11 (first commit
  adding a `fn ..._ue_NN` test, author recorded) and to its test locations at the PR head.
- `git cherry` finds no patch-equivalent commit on staging for the 108 Alexander Flom commits
  (the source branch is a separate history merged from lanes 6/7 of 2026-11-16), so staging
  was checked by behaviour: same-named tests, code paths at the cited staging lines, and, for
  the source-lift rows UE-22/31/39/40/48, a scratch run of the source test's projection
  assertions against the staging build (scratch files deleted; SDK calls omitted).
- The native rows extend infrastructure that staging does not contain at all: the files
  `crates/uorust/src/{registered,ownership,literal_macros}.rs` and
  `crates/uorust/src/mir/{source,definitions,residual,flow,identity,codec,views}.rs` exist on
  #11 and are absent on staging; `mir/lower.rs` is 9,476 lines on staging and 12,045 + split
  modules on #11. Those rows are `missing` with their prerequisite workstream named.
- Every source acceptance test that shells out to `lexlean` (most native rows) cannot be
  reproduced in this environment (no SDK/docker); that is recorded per row where it bounds
  the evidence, not treated as a pass.
- UE-18 context (owner audit 2026-12-01 on #11): #11 projects 583 uncertified translator
  functions against main's 507 (+76); exporting every newly lifted root still leaves +36.
  Any port of the PROVE/LOWER/SOURCE/LINK/RESID workstreams adds `uorust::mir::` functions
  that count until certified.

## Totals (115 rows UE-21..UE-135, plus the UE-16 clause)

| Class | Rows |
| --- | ---: |
| admitted-equivalent | 0 |
| staging-equivalent | 3 |
| implemented in lane E11 | 7 |
| partial | 4 |
| missing | 94 |
| externally blocked | 6 |
| retired | 1 |
| total | 115 |

`admitted-equivalent` is 0: no source row beyond UE-20 is equivalent to an admitted (main)
ID alone; the three equivalents are staging rows (UE-21, UE-44, UE-45). Rows implemented in
this lane were `missing` at `29401555`. Round 2 (base `7dd8a0a5`): SB-79 implemented, SB-18
partial (moved from missing), SB-40 retired (was superseded/conflicting).

### UE-16 clause

Source UE-16 adds, beyond staging UE-16: "every function has a row of its own path, the
inline modules around it included". Staging already keys an item of an inline module by its
inline module path (crates/uorust/src/project.rs:10861
`inline_a_call_reads_the_function_its_own_inline_module_declares`, :10904
`inline_functions_of_one_name_in_nested_modules_are_three_items`, :10941, :10973, :11114) and
the per-function construct law is staging UE-16 (`a_lifted_kappa_that_turns_unlifted_is_refused_ue_16`).
Class: staging-equivalent in behaviour; reconciled in this lane (WS5): staging UE-16 now states
the clause and `every_function_has_a_row_of_its_own_inline_module_path_ue_16` holds it. VR-01
wording is kept. The orchestrator assigns the UE-16 statement and implementation to lane E45
(e81a64e3); at integration E45's statement is kept with this lane's engine test. The source's
older aggregate wording
("never a ceiling") is not imported over VR-01.

## Row inventory

| Source | Target | Statement (source, abridged) | Class | Evidence | Remaining work |
| --- | --- | --- | --- | --- | --- |
| UE-21 | SB-01 | Every numeric literal of a workspace gets a home by extraction and rewrite: `uorust figures extract` reads every file the compiler reads, with the ... | staging-equivalent | #11:  (src/figures.rs:4766; src/figures.rs:4824; src/figures.rs:4851; src/figures.rs:4894; src/figures.rs:5015; src/figures.rs:5133; src/figures.rs:5205; src/figures.rs:5784; src/figures.rs:5814; src/figures.rs:5843; src/figures.rs:5919; src/figures.rs:6070; src/figures.rs:6110; src/figures.rs:6208; src/figures.rs:6233; src/figures.rs:6245). Staging: staging UE-21 (model/ids.toml) is the stronger statement; all 17 source tests exist with identical names on staging in crates/uorust/src/figures.rs (e.g. figures_every_numeric_literal_is_a_site_at_its_place_ue_21 at :5611) | owner accepted Q18 equivalence to UE-21 on 2026-12-04, including explicit column policy; historical test count to reconcile at qualification; no duplicate ID |
| UE-22 | SB-02 | Unconditional exported numeric parameter macros of workspace libraries preserve the surface lift: an absolute invocation through a declared Cargo ... | implemented in lane E11 | #11: 213ee3d5 (tests/numeric_macros.rs:6). Staging: staging has no literal_macros module; ingest (crates/uorust/src/ingest.rs:420) expands no parameter macro; probe of the source test on staging: fails (calc::direct is residue `expression form outside the lift: expr::macro`); built here: 76439c4c + fix 357711eb | none in this lane (generated outputs owed below) |
| UE-23 | SB-03 | A library embedding resolves crate-relative MIR implementation spans against that crate's mounted sources and explicitly library-qualified spans ... | implemented in lane E11 | #11: 10c8ef5d (src/mir/link.rs:1492). Staging: staging crates/uorust/src/mir/mod.rs:476 resolve_impls(root, path) reads every impl span against one root; library embeddings cannot prefer the crate's mounted sources; built here: 1c44cf04 | none in this lane (generated outputs owed below) |
| UE-24 | SB-04 | The surface lifter refuses a recursive-descent parameter outside the caller's formal parameters with typed form residue, and preserves valid ... | implemented in lane E11 | #11: 10c8ef5d (src/lift.rs:14925). Staging: staging crates/uorust/src/lift.rs:4509 counts `tails.get(v) == params.get(i)` as descent when both are None, and lift.rs:11613 indexes names[i] (panics outside the parameters); built here: 1c44cf04 | none in this lane (generated outputs owed below) |
| UE-25 | SB-05 | Surface declarations are emitted after the declarations their expression calls name across source files, preserving mutually recursive groups and ... | implemented in lane E11 | #11: 10c8ef5d (src/project.rs:9491). Staging: staging crates/uorust/src/project.rs:4830 emits surface definitions per file order (`decls.extend(lifted)`), no cross-file dependency order; built here: 1c44cf04 | none in this lane (generated outputs owed below) |
| UE-26 | SB-06 | A dependency resource containing only one string literal cannot define a caller-location reader and does not taint unrelated figure rewrites; ... | staging-equivalent | #11: 3dde9dd1 (src/figures.rs:5956). Staging: staging UE-44; test body identical to source figures.rs:5956 at crates/uorust/src/figures.rs:7982 figures_dependency_string_resource_does_not_taint_calls_ue_44 (inert literal resource, malformed `probe(` stays unknown, tracked reader detected) | owner accepted Q18 equivalence to UE-44 on 2026-12-04; no duplicate ID |
| UE-27 | SB-07 | A closed assertion calling an explicitly qualified associated function uses that function's lifted signature, preserving its owner and refusing a ... | staging-equivalent | #11: 3dde9dd1 (src/lift.rs:14884). Staging: staging UE-45; crates/uorust/src/project.rs:11615 qualified_acceptance_retains_its_owner_ue_45 asserts the source cases plus unqualified refusal (stronger) | owner accepted Q18 equivalence to UE-45 on 2026-12-04; no duplicate ID |
| UE-28 | SB-08 | MIR translations of methods with the same owner and short name receive stable source-qualified names, independent of which compiler bodies are ... | missing | #11: 65bbc3bb (tests/engine.rs:2168). Staging: staging project.rs mir_lift names a colliding MIR translation by package prefix only, dependent on the selected dumps; no source-reserved homonym names | stopped (owner decision + SDK): renaming colliding MIR translations by kappa changes translation text, so the digests of SDK-proved verdicts in lift-verdicts.toml that use the package-prefix fallback go stale; a lifted function could stop lifting until an SDK re-prove (UE-16/VR-01 risk); staging mir_lift (project.rs:5160-5175) is also restructured (reached/keyed passes) |
| UE-29 | SB-09 | MIR proof trials are partitioned by their dependency graph into bounded batches that keep recursive components together, reject zero budgets, ... | missing | #11: 65bbc3bb (tests/engine.rs:2241). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse; no proof_batches/prove_bounded | stopped (owner decision + SDK): 65bbc3bb also changes `uorust prove` semantics (drops non-live verdicts, refuses a whole recursive component on an unattributed failure; later reversed in part by UE-46/UE-59) and adds uorust::mir::prove functions that count under UE-18 until certified; validation needs the SDK verifier |
| UE-30 | SB-78 | A locked registered number alias retains its admitted type reading before generic registry alias expansion, while an incorrect archive checksum ... | missing | #11: 5522629b (tests/engine.rs:2308). Staging: needs the registry carrier register `crates/uorust/src/registered.rs` and its lift/names readings (source 5522629b, +395/+1260/+1077 lines); staging has no registered.rs, no BigInt/BitVec/JSON carrier in `assets/project/src/Prelude.lex.tex` | REG workstream first; then native carriers |
| UE-31 | SB-79 | Qualified type paths in fields and signatures are resolved in their declaring module before localization, distinguishing homonymous declarations ... | missing | #11: 58f8f08f (src/project.rs:10538). Staging: probe of the source test on staging: fails (pathed::inner::number is residue `one of several types of this name in its crate, which the file does not tell apart`: sound refusal, no scoped resolution) | built here (round 2, D-1204-4): `qualified_fields_keep_their_scope_sb_79` (failing first: `pathed::inner::number` was residue); two staging expectations changed on rustc evidence, see "Round 2 evidence" below |
| UE-32 | SB-10 | Dumped workspace targets encode every body into metadata without emitting native target objects, retaining the exact pre-LLVM body inventory and ... | implemented in lane E11 | #11: 58f8f08f (src/mir/mod.rs:823). Staging: staging crates/uorust/src/mir/mod.rs:100 FLAGS lack `--emit=metadata` and `-Zalways-encode-mir`; dumps still emit target objects; built here: c5d8c198 (narrower statement, see below) | none in this lane (generated outputs owed below) |
| UE-33 | SB-11 | Locked serde_json values and numbers have explicit recursive carrier models for passive transport, preserving numeric storage variants and object ... | missing | #11: 3970cdc3 (src/project/library.rs:1219; tests/engine.rs:2353). Staging: needs the registry carrier register `crates/uorust/src/registered.rs` and its lift/names readings (source 5522629b, +395/+1260/+1077 lines); staging has no registered.rs, no BigInt/BitVec/JSON carrier in `assets/project/src/Prelude.lex.tex` | REG workstream first; then native carriers |
| UE-34 | SB-12 | Passive Rc and Arc ownership of RefCell and Cell retains allocation identity in explicit reference carriers rather than snapshotting mutable ... | missing | #11: adc11652 (src/project/library.rs:1235; tests/engine.rs:2429). Staging: needs the registry carrier register `crates/uorust/src/registered.rs` and its lift/names readings (source 5522629b, +395/+1260/+1077 lines); staging has no registered.rs, no BigInt/BitVec/JSON carrier in `assets/project/src/Prelude.lex.tex` | REG workstream first; then native carriers |
| UE-35 | SB-13 | Generated structure fields and recursive size-proof records retain the pinned LexLean canonical layout when qualified and nested type names exceed ... | missing | #11: adc11652 (tests/engine.rs:2474). Staging: staging crates/uorust/src/lex.rs render_decl breaks structure fields only as whole items; no per-field or linear_arithmetic proof wrap; acceptance test runs the pinned SDK (`lexlean verify`/`fmt`), unavailable locally | port adc11652 (lex part); translator scope; owner of SDK formatter run |
| UE-36 | SB-14 | Owned Box, Rc and Arc slice pointers retain their ordered element sequences for transport, reads and cloning, while pointer counts and mutable ... | missing | #11: f6dd5c58 (tests/engine.rs:2498). Staging: needs the registry carrier register `crates/uorust/src/registered.rs` and its lift/names readings (source 5522629b, +395/+1260/+1077 lines); staging has no registered.rs, no BigInt/BitVec/JSON carrier in `assets/project/src/Prelude.lex.tex` | REG workstream first; then native carriers |
| UE-37 | SB-15 | The locked default bitvec 1.0.1 BitVec model retains its logical Boolean sequence for transport and logical length; raw backing storage, ... | missing | #11: f6dd5c58 (tests/engine.rs:2543). Staging: needs the registry carrier register `crates/uorust/src/registered.rs` and its lift/names readings (source 5522629b, +395/+1260/+1077 lines); staging has no registered.rs, no BigInt/BitVec/JSON carrier in `assets/project/src/Prelude.lex.tex` | REG workstream first; then native carriers |
| UE-38 | SB-16 | A changed native translation may reuse prior SDK-observed axiom policies as trial hints, but its new digest always requires actual SDK ... | missing | #11: f6dd5c58 (tests/engine.rs:2610). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-39 | SB-17 | Workspace type aliases retain the scope of their defining module when expanded inside fields and signatures, including nested tuple arguments, ... | partial | #11: f6dd5c58 (tests/engine.rs:2660). Staging: probe of the source test (projection part) on staging: passes on staging (left::keep, holder::keep, holder::retained lift; holder::unread does not; Behavior names LeftNode/RightNode and `List ScopedAliasesRightNode`); acceptance test runs the pinned SDK (`lexlean verify`/`fmt`), unavailable locally | projection behaviour present on staging; only the SDK-verified Behavior and `cargo check` evidence of the source test are not established locally; register SB-17 only with that evidence |
| UE-40 | SB-18 | Renamed imports of unique workspace types retain their declared type in fields and signatures without rebinding a function's own generic type ... | missing | #11: 3a18116f (tests/engine.rs:5737). Staging: probe of the source test (projection part) on staging: fails (renamed_types::holder::keep does not lift); acceptance test runs the pinned SDK (`lexlean verify`/`fmt`), unavailable locally | built here (round 2, D-1204-4), partial: `renamed_unique_types_preserve_imports_and_generic_shadowing_sb_18` (failing first: `keep` stopped at `Held.payload: Renamed`); keep/get/direct lift and generic parameters shadow the import. Not built: #11's `hold_generic` lifting with `type_parameters: [T]` depends on #11 generic-signature lifting, which staging refuses ("generic, async, unsafe or variadic", UE-41 erases only bound-only parameters); the source's `lexlean verify` step needs the SDK |
| UE-41 | SB-19 | Native field reads and aggregate construction check each operand against its destination field representation before emitting a tuple, array, ... | missing | #11: 3a18116f (tests/engine.rs:5665). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-42 | SB-20 | Native type lowering reuses lock-admitted registry carrier readings for passive values, including BigInt, BigRational, JSON and default BitVec; ... | missing | #11: 3a18116f (tests/engine.rs:5587). Staging: needs the registry carrier register `crates/uorust/src/registered.rs` and its lift/names readings (source 5522629b, +395/+1260/+1077 lines); staging has no registered.rs, no BigInt/BitVec/JSON carrier in `assets/project/src/Prelude.lex.tex` | REG workstream first; then native carriers |
| UE-43 | SB-21 | Native proof trials verify Behavior and its actual dependency closure through the pinned SDK, persist the SDK's structured result for machine ... | missing | #11: 3a18116f (tests/engine.rs:5534). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-44 | SB-22 | Native loops with directly derived natural measures bundle multiple live values into one changing state argument, preserving invariant payloads in ... | missing | #11: 3a18116f (tests/engine.rs:5494). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-45 | SB-23 | Native standard HashMap and HashSet transport reuses the source lift's unordered collection carriers without requiring a value model for the ... | missing | #11: fb742484 (tests/engine.rs:5441). Staging: needs the registry carrier register `crates/uorust/src/registered.rs` and its lift/names readings (source 5522629b, +395/+1260/+1077 lines); staging has no registered.rs, no BigInt/BitVec/JSON carrier in `assets/project/src/Prelude.lex.tex`; native HashMap/HashSet transport also needs extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | REG + LOWER |
| UE-46 | SB-24 | Selecting a subset of compiler bodies preserves historical proved and refused verdicts for other selections, so returning to the full selection ... | missing | #11: fb742484 (tests/engine.rs:5382). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-47 | SB-25 | Ordinary workspace MIR scopes share the source lift's primitive f32 and f64 readings from pinned core constants for transport, literals, bit ... | missing | #11: 9cd04da5 (tests/engine.rs:3948; tests/engine.rs:3993). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-48 | SB-26 | Source Result and Option propagation returns the current values of all threaded mutable parameters on early failure as well as success, including ... | missing | #11: d2d1c632 (tests/engine.rs:3801). Staging: probe of the source test (projection part) on staging: fails (propagate::option does not lift); acceptance test runs the pinned SDK (`lexlean verify`/`fmt`), unavailable locally | not attempted: d2d1c632 changes the lift of the thermostat fixture (Behavior.lex.tex, uorust.manifest), a generated projection that the SDK must re-accept (lexlean fmt/lock), and its acceptance test runs `lexlean verify` |
| UE-49 | SB-27 | Native BigInt and BigRational unary observations and identities use their checksum-admitted stored-value readings, including noncanonical raw ... | missing | #11: 5a1ec8f8 (tests/engine.rs:3620). Staging: needs the registry carrier register `crates/uorust/src/registered.rs` and its lift/names readings (source 5522629b, +395/+1260/+1077 lines); staging has no registered.rs, no BigInt/BitVec/JSON carrier in `assets/project/src/Prelude.lex.tex` | REG workstream first; then native carriers |
| UE-50 | SB-28 | A requested machine report from prove writes the final verdict-backed projection and derives its census, remaining work and ranked blockers from ... | missing | #11: 5a1ec8f8 (tests/cli.rs:374). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-51 | SB-29 | Locked BigInt constructors convert unsigned source values and compiler-derived signed or unsigned words through one width-driven binary integer ... | missing | #11: aa7f6597 (tests/engine.rs:3457). Staging: needs the registry carrier register `crates/uorust/src/registered.rs` and its lift/names readings (source 5522629b, +395/+1260/+1077 lines); staging has no registered.rs, no BigInt/BitVec/JSON carrier in `assets/project/src/Prelude.lex.tex` | REG workstream first; then native carriers |
| UE-52 | SB-30 | Native proof digests bind the shared source and type context, bundled semantic assets and pinned SDK lock, plus each translation's native ... | missing | #11: aa7f6597, 4e1d0777 (src/mir/prove.rs:841; src/mir/prove.rs:916; tests/engine.rs:3408). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-53 | SB-31 | Native trials verify the reachable declaration closure of their complete obligations, including transitive definitions, type schemas and mutual ... | missing | #11: 4e1d0777 (src/lex.rs:1447; tests/engine.rs:3351). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-54 | SB-32 | Native SDK source locations are attributed against the exact root trial Behavior module even when a projection also contains library Behavior ... | missing | #11: 82d8d169 (src/mir/prove.rs:819). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-55 | SB-33 | Native enum matches bind fields to their typed immutable values rather than temporary local addresses, so copied references and tuple-pattern ... | missing | #11: bbf30e36 (src/mir/lower.rs:11876; tests/engine.rs:3179). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-56 | SB-34 | Matching-width mathematical source integers (i128 and isize) cross native fields, aggregates and nonthreaded calls through width-derived integer ... | missing | #11: afe930f3 (src/mir/codec.rs:194; tests/engine.rs:2725). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-57 | SB-35 | Native standard Rc and Arc transport, construction, cloning and readonly access reuse the source content representation, while reference counts, ... | missing | #11: 5ae85fdb (src/mir/lower.rs:11936; tests/engine.rs:3056). Staging: needs the registry carrier register `crates/uorust/src/registered.rs` and its lift/names readings (source 5522629b, +395/+1260/+1077 lines); staging has no registered.rs, no BigInt/BitVec/JSON carrier in `assets/project/src/Prelude.lex.tex` | REG workstream first; then native carriers |
| UE-58 | SB-36 | Native primitive checked negation, wrapping negation, unsigned magnitude and signum derive from width and signedness, and lock-admitted exact ... | missing | #11: 5c4abb9e (src/mir/int.rs:568; tests/engine.rs:2892). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging); exact integer/rational negation needs needs the registry carrier register `crates/uorust/src/registered.rs` and its lift/names readings (source 5522629b, +395/+1260/+1077 lines); staging has no registered.rs, no BigInt/BitVec/JSON carrier in `assets/project/src/Prelude.lex.tex` | REG + LOWER |
| UE-59 | SB-37 | A partial compiler selection whose caller is blocked by a missing transitive callee cannot invalidate the caller's reusable SDK verdict; cached ... | missing | #11: 9881ceeb (tests/engine.rs:5269). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-60 | SB-38 | Native HashMap get, contains_key, len and is_empty read the existing unordered logical carrier through shared standard-library models, using ... | missing | #11: 51d4bb61 (tests/engine.rs:5054). Staging: needs the registry carrier register `crates/uorust/src/registered.rs` and its lift/names readings (source 5522629b, +395/+1260/+1077 lines); staging has no registered.rs, no BigInt/BitVec/JSON carrier in `assets/project/src/Prelude.lex.tex` | REG workstream first; then native carriers |
| UE-61 | SB-39 | Native first-class calls reuse admitted immutable workspace signatures and exact standard Rc/Arc AsRef, Borrow and Deref content adapters; mutable ... | missing | #11: 9db161fd (src/mir/lower.rs:11888; tests/engine.rs:4886). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-62 | SB-40 | Delivery automation rejects leaf-fix plans, partial registry scopes, unbound model authorities, unchanged failed work, and unsupported completion ... | superseded/conflicting | #11: 13889497 (tests/engine.rs:4864). Staging: source adds model/delivery-policy.json and crates/uorust/delivery/guard.py (agent delivery plans/receipts); staging governs delivery through CI-06/CI-08 producer contracts and GOVERNANCE.md, so a second delivery-policy authority conflicts | retired (D-1204-6, 2026-12-04): no unique necessary control; see "Round 2 evidence", SB-40. Reservation retired, not reused; nothing ported |
| UE-63 | SB-41 | Compiler-derived natural control-flow regions compose through explicit exit-state packets and retained immutable frames, supporting nested loops, ... | missing | #11: f818e5e5 (src/mir/lower.rs:11809; tests/engine.rs:4703). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-64 | SB-42 | Native standard inherent calls import the existing source translator's semantic models through compiler-owned paths and exact source/native type ... | missing | #11: 87f18c4b, 28cccc44, b965befb (src/mir/source.rs:835; src/mir/source.rs:877; tests/engine.rs:4231; tests/engine.rs:4509). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-65 | SB-43 | Native type lowering imports closed source semantic type readings when its own reading is absent, preserving native primitive ABI priority and ... | missing | #11: 4391afe6 (src/mir/source.rs:798; tests/engine.rs:4062). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-66 | SB-44 | Compiler calls compose source-lifted generic dependencies through the existing source generic-call binder, retaining exact type-parameter ... | missing | #11: 1b99ba4e (src/lift.rs:14817; tests/engine.rs:5787). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-67 | SB-45 | Compiler bodies reuse declared source type-parameter readings and preserve them through SDK-owned products and generated control-flow declarations ... | missing | #11: 22de721c (src/lex.rs:1286; tests/engine.rs:5967). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-68 | SB-46 | Native proof reuse binds the emitted dependency closure and pinned SDK assets, preserving intact original decisions across unrelated ... | missing | #11: 2c3a93e3 (src/mir/verdict.rs:377; tests/engine.rs:6141). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-69 | SB-47 | Compiler struct views preserve every declared field through SDK products, retaining unavailable field meanings as parametric values while ... | missing | #11: 65847376 (src/mir/views.rs:107; tests/engine.rs:6467; tests/engine.rs:6622). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-70 | SB-48 | Compiler mutations retain the incoming value carrier throughout place-update recursion and reuse the existing representation codec at storage ... | missing | #11: 0015df95 (src/mir/lower.rs:11625; tests/engine.rs:6657). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-71 | SB-49 | Parametric map entries use the canonical SDK product carrier across type rendering, schema dependencies, source collection operations and existing ... | missing | #11: b133e123 (src/lift.rs:14769; tests/engine.rs:8060). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-72 | SB-50 | Compiler constant operands reuse exact admitted source constant definitions through target and module identities, retaining their semantic ... | missing | #11: 7077a65d (tests/engine.rs:7893). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-73 | SB-51 | Compiler representation boundaries normalize fixed-width signed source values through the pinned SDK integer conversion and the shared ... | missing | #11: dd27cc3e (tests/engine.rs:7742). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-74 | SB-52 | Native verification retains intact prior decisions when dependency contexts alternate, admitting a stored decision only at its exact original ... | missing | #11: effc4033 (src/mir/verdict.rs:316; tests/engine.rs:7629). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-75 | SB-53 | Native signed word values cross source integer boundaries through balanced, content-bound compositions of pinned SDK bit operations, preserving ... | missing | #11: 50e4760b (tests/engine.rs:7466). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-76 | SB-54 | Admitted integer representation boundaries compose through products, lists, options, results and collection entries, preserving container shape, ... | missing | #11: 0d60d354 (tests/engine.rs:7184). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-77 | SB-55 | Compiler calls materialize explicit SDK applications at every source signature arity, including parameterless dependencies in returned values, ... | missing | #11: 255375d0 (tests/engine.rs:7051). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-78 | SB-56 | Compiler bodies retain authoritative implementation source sites when erased owner/method paths collide, allowing registered trait and inherent ... | missing | #11: 1c23cffc (src/mir/mod.rs:797; tests/engine.rs:6923). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging) | LINK workstream |
| UE-79 | SB-57 | Compiler-qualified trait calls bind registered source definitions by resolved owner, trait identity and closed type arguments through a common ... | missing | #11: 5121f0ca (src/mir/identity.rs:201; src/names.rs:3864; src/names.rs:3965; tests/engine.rs:6792). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging) | LINK workstream |
| UE-80 | SB-58 | Shared auxiliary proof kernels retain exact-input SDK axiom observations independently of their owners' emission order; current observations ... | missing | #11: d830565c (src/project.rs:9358). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-81 | SB-59 | The compiler imports existing source semantics for immutable ABI-compatible receiver and associated call forms, including parameterless standard ... | missing | #11: 5bdf5a10, b965befb (src/mir/source.rs:760; tests/engine.rs:4509). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-82 | SB-60 | Imported model type dependencies resolve through actual local algebraic declarations and content-bound qualified prelude type declarations; term ... | missing | #11: a8f0488c, b965befb (src/lex.rs:1393; src/mir/lower.rs:11975; tests/engine.rs:4509). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-83 | SB-61 | Compiler-generated call results inside recursive regions are evaluated once and transported through a shared typed constructor binding; recursive ... | missing | #11: b965befb (tests/engine.rs:4509). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-84 | SB-62 | Proof campaigns reuse the same dependency-scoped projected package for SDK-observed axiom-policy-only retries, preserving every statement and ... | missing | #11: becaeaf2 (src/lex.rs:1349). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-85 | SB-63 | Compiler-generated local implementation dependencies retain their exact source identities and import actual closed MIR bodies using ... | missing | #11: 6239ba7b, b42472da (src/mir/definitions.rs:290; src/mir/definitions.rs:332; src/mir/definitions.rs:344; src/mir/mod.rs:772; tests/engine.rs:4369). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging) | LINK workstream |
| UE-86 | SB-64 | Native signatures and bodies share rigid type-flow constraints anchored in complete source field views; compiler value transport preserves those ... | missing | #11: 874a9b3f (src/mir/flow.rs:302; src/mir/flow.rs:368; tests/engine.rs:6293). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-87 | SB-65 | Exact compiler type equalities specialize existing opaque source carrier parameters throughout one coherent native frame; unrelated identities, ... | missing | #11: e5c65bdc (src/mir/flow.rs:326; src/mir/flow.rs:350; tests/engine.rs:8320). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-88 | SB-66 | Compiler downcasts of admitted single-constructor data reuse content-bound SDK projection kernels and constructor identity proofs; ... | missing | #11: 4ad7bf1f (src/mir/lower.rs:11706; tests/engine.rs:8349). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-89 | SB-67 | Standard compiler calls reuse existing source semantic models through parametric native carrier interfaces and the coherent generic binder; ... | missing | #11: 4ad7bf1f (src/mir/source.rs:710; src/mir/source.rs:732; tests/engine.rs:8496). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-90 | SB-68 | Compiler aggregate constructor forms resolve through admitted source algebraic declarations and preserve declared field identity and order; ... | missing | #11: 4ad7bf1f (src/mir/lower.rs:11678; tests/engine.rs:8632). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging) | LINK workstream |
| UE-91 | SB-69 | Source and native auxiliary definitions share one complete declaration dependency graph, including function values; providers precede consumers ... | partial | #11: 61f1f944 (src/project.rs:9467; tests/engine.rs:8771). Staging: surface half is SB-05 (UE-25); the native auxiliary/function-value half needs imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | native half after SOURCE workstream |
| UE-92 | SB-70 | Compiler-qualified source semantic imports can use exact source ABI representations through shared native/source codec kernels; both input and ... | missing | #11: c47f785c (src/mir/source.rs:656; tests/engine.rs:8816). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-93 | SB-71 | Compiler-qualified standard trait calls on closed primitive owners reuse existing source semantics and exact ABI kernels; workspace traits, ... | missing | #11: 0c66410d (src/mir/source.rs:640; tests/engine.rs:8954; tests/engine.rs:9080). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-94 | SB-72 | Pointer-sized source/native imports use the captured compilation target and its uniquely matching compiler layout, through existing fixed-width ... | missing | #11: 3add9524 (src/mir/mod.rs:753; src/mir/source.rs:622; tests/engine.rs:9123; tests/engine.rs:9258). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-95 | SB-73 | Native compiler assertions can produce computed return/panic outcomes together with tracked value-state using SDK Result values and compiler ... | missing | #11: 96cbbbcf (src/mir/lower.rs:11570; tests/engine.rs:9279). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-96 | SB-74 | Computed native return/panic interfaces propagate through the existing dependency graph and direct callee ABI with tracked mutable state on both ... | missing | #11: 87daed2c (src/mir/lower.rs:11499; tests/engine.rs:9415). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-97 | SB-75 | Closed inherent constants of source-owned types import through the existing source initializer and native constant ABI, retaining owner/module ... | missing | #11: 2a00ab35 (src/ingest.rs:2220; src/mir/lower.rs:11339; tests/engine.rs:9561). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-98 | SB-76 | Native callable interfaces propagate the existing modeled memory state through dependency closures, including computed panic outcomes, changing ... | missing | #11: cc42ffd1 (src/mir/lower.rs:11255; tests/engine.rs:9677). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-99 | SB-77 | Native calls import existing source semantics for exact lock-admitted registry owners and compiler-resolved language operators through shared ... | missing | #11: 7bdd7810 (src/mir/source.rs:575; tests/engine.rs:9855). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-100 | SB-80 | Compiler-owned primitive namespaces bind existing native type, constant and unary kernels without changing their semantics; workspace lookalikes, ... | missing | #11: 4dd857a4 (src/mir/lower.rs:11315; tests/engine.rs:9965). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-101 | SB-81 | First-class tuple-variant constructors reuse admitted enum schemas and native aggregate kernels through shared typed callable bindings; ... | missing | #11: a68625e8 (src/mir/lower.rs:11286; tests/engine.rs:10083). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-102 | SB-82 | Native generic bodies reuse admitted source trait dictionaries through compiler-owned trait identities, exact carrier bindings and shared ... | missing | #11: 7595b6a8 (tests/engine.rs:10220; tests/engine.rs:10346). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-103 | SB-83 | Native type interfaces import closed compiler-library declaration schemas from the exact pinned Rust source archive through the existing core ... | externally blocked | #11: 579d12c9 (src/mir/core.rs:3174; src/mir/core.rs:3832; tests/engine.rs:10374). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging); reads closed declarations/bodies from the exact pinned Rust source archive and compiler body graph, which the Factory/SDK supplies (not in this checkout) | needs the pinned SDK/Factory compiler capture |
| UE-104 | SB-84 | Native calls import compiler-library dependency closures from exact pinned compiler bodies through the existing library resolver and shared MIR ... | externally blocked | #11: 2d421783 (src/mir/link.rs:1815; src/mir/link.rs:2070; src/mir/link.rs:2129; tests/engine.rs:10534; tests/engine.rs:10677). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging); reads closed declarations/bodies from the exact pinned Rust source archive and compiler body graph, which the Factory/SDK supplies (not in this checkout) | needs the pinned SDK/Factory compiler capture |
| UE-105 | SB-85 | Compiler-library dependency bodies use the exact pinned compiler optimization stage through the existing resolver and native ABI, retaining typed ... | externally blocked | #11: 7028bd7d (tests/engine.rs:10717). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging); reads closed declarations/bodies from the exact pinned Rust source archive and compiler body graph, which the Factory/SDK supplies (not in this checkout) | needs the pinned SDK/Factory compiler capture |
| UE-106 | SB-86 | Source and imported native declarations share one lexical dependency order before emission, preserving mutual groups and retaining invalid cycles, ... | partial | #11: c88b391a (src/project.rs:9418; src/project.rs:9440; tests/engine.rs:10864). Staging: surface ordering is SB-05 (UE-25); imported native declarations need extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging) | native half after LINK workstream |
| UE-107 | SB-87 | Compiler-owned fixed-width plain MIR integer arithmetic reuses the existing modular intrinsic kernels across compiler forms, retaining explicit ... | missing | #11: 270bfd43 (src/mir/lower.rs:11440; tests/engine.rs:10924). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-108 | SB-88 | MIR reinterpret casts and compiler intrinsic calls share one typed native representation kernel, preserving pointer carriers, UTF-8 views and ... | missing | #11: 3987765d (src/mir/link.rs:2112; src/mir/lower.rs:11376; tests/engine.rs:11032). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-109 | SB-89 | Rooted native proof contexts share one immutable lexical dependency index per combined model, retaining exact declaration bytes, UTF-8 boundaries ... | missing | #11: 02c59f01 (src/lex.rs:1419). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-110 | SB-90 | Pinned closed compiler record schemas are imported when native ABI lowering declines a type even if a source-only carrier fallback exists; native ... | missing | #11: a85a05c3 (src/mir/core.rs:3754; tests/engine.rs:10379). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging) | LINK workstream |
| UE-111 | SB-91 | Compiler-owned closed record dependencies retain their canonical and consumer type identities, including schemas introduced by imported body ... | missing | #11: b88132a5 (src/mir/core.rs:3645; src/mir/lower.rs:11203; tests/engine.rs:11243). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging) | LINK workstream |
| UE-112 | SB-92 | The immutable content-validated compiler graph reuses complete linkage queries including callee argument types and destination, preserving both ... | missing | #11: d2a87dde (src/mir/link.rs:1962; src/mir/link.rs:2043). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging) | LINK workstream |
| UE-113 | SB-93 | Resolved workspace type identities survive later module-scoped registry rewrites, including qualified parent reexports inside modules with ... | missing | #11: b4386931 (src/lift.rs:14749; src/project.rs:13241; tests/engine.rs:11361). Staging: staging names.rs has no frozen resolved identity through registry overlays; depends on registry alias overlays of 5522629b; acceptance test runs the pinned SDK (`lexlean verify`/`fmt`), unavailable locally; test needs crates.io serde 1.0.229 offline | after REG workstream |
| UE-114 | SB-94 | Dependency-ordered bounded proof batches reuse one immutable model catalogue while applying observed axiom policies and exact verdict contexts, ... | missing | #11: 465bfa32 (src/mir/prove.rs:741; src/mir/prove.rs:779; tests/engine.rs:11445). Staging: extends `uorust prove` campaign/verdict reuse; staging `crates/uorust/src/mir/prove.rs` (374 lines) has no batch planner, catalogue, rooted bindings or policy-hint reuse | PROVE workstream (translator scope; SDK-decided acceptance) |
| UE-115 | SB-95 | Native dependency closure imports retained compiler-owned library captures beyond core through the existing resolver and ABI lowering, bound to ... | externally blocked | #11: 0e81e430 (src/mir/link.rs:2196; src/mir/link.rs:2245; src/mir/link.rs:2402; tests/engine.rs:11552). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging); consumes Factory-retained compiler captures (alloc/core/std, 17,162 core MIR files) bound to the SDK Factory output digest | needs the Factory-retained capture artifacts from the pinned SDK |
| UE-116 | SB-96 | Zero-input source kernels may return an empty container over stateful payload types only when the emitted result is the exact literal empty ... | missing | #11: bbce71df (src/mir/source.rs:502; src/mir/source.rs:538; tests/engine.rs:11656). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-117 | SB-97 | Imported compiler dependency queries retain admitted caller ABI readings through exact declaration namespace normalization, including nested type ... | missing | #11: f2f13394 (src/mir/link.rs:2162; tests/engine.rs:11747). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging) | LINK workstream |
| UE-118 | SB-98 | Compiler-owned returned mutable borrows reuse the existing forward and backward native lowering kernels in one exact imported scope, with both ... | missing | #11: b551b54d (src/mir/lower.rs:11172; tests/engine.rs:11866). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-119 | SB-99 | Imported compiler generic bodies retain concrete consumer trait dispatch through the existing source type identity resolver and method index, ... | missing | #11: 96fbb815 (src/mir/core.rs:3613; src/names.rs:3879; tests/engine.rs:11983). Staging: imports source semantics into native bodies through `crates/uorust/src/mir/source.rs` (954 lines, absent on staging) | SOURCE workstream after LOWER |
| UE-120 | SC-01 | Source type annotations reuse the existing checksum-bound alias graph and scoped name identities for recursive alias substitution, while generic ... | missing | #11: f0d542f9 (src/registry.rs:2456; tests/engine.rs:12093). Staging: staging registry.rs has no checksum-bound alias graph shared with annotations (1 alias reference); acceptance test runs the pinned SDK (`lexlean verify`/`fmt`), unavailable locally; test needs rustc-hash 1.1.0 offline | after REG workstream |
| UE-121 | SC-02 | Compiler constant dependencies reuse the complete exact Factory core capture and existing native kernels under their owning source and target ... | externally blocked | #11: 89bfdd2c (src/mir/link.rs:2330; src/mir/link.rs:2377; tests/engine.rs:12206). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging); consumes Factory-retained compiler captures (alloc/core/std, 17,162 core MIR files) bound to the SDK Factory output digest | needs the Factory-retained capture artifacts from the pinned SDK |
| UE-122 | SC-03 | Native MIR captures enum discriminants at the read and uses the compiler intrinsic's checked constructor and integer representation for value ... | missing | #11: 53320728 (tests/engine.rs:12324). Staging: extends native MIR lowering kernels (`mir/lower.rs`, `mir/int.rs`, and new `mir/codec.rs`, `mir/flow.rs`, `mir/views.rs`, all absent on staging) | LOWER workstream (translator scope) |
| UE-123 | SC-04 | Native callers may import closed free functions from source-bound workspace path modules through their exact compiler bodies and dependency ... | missing | #11: 4020837c (src/ingest.rs:2167; tests/engine.rs:12568). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging) | LINK workstream |
| UE-124 | SC-05 | A native lowering residue may retry the same function through the pinned compiler's paired runtime MIR, preserving its argument and result ... | missing | #11: 4c0964e0 (src/mir/residual.rs:355; tests/engine.rs:12651). Staging: residual recovery through `crates/uorust/src/mir/residual.rs` (absent on staging) on top of UE-104/115 compiler pairs | RESID workstream after LINK |
| UE-125 | SC-06 | A native translation with a blocked transitive call may select a content-bound compiler provider with a closed dependency graph, retaining ... | missing | #11: d848395e (src/mir/residual.rs:325; tests/engine.rs:12704). Staging: residual recovery through `crates/uorust/src/mir/residual.rs` (absent on staging) on top of UE-104/115 compiler pairs | RESID workstream after LINK |
| UE-126 | SC-07 | An exact SDK refusal of a native model can select a paired compiler representation with the same native interface for a separately bound SDK decision | missing | #11: 6921ccc1 (tests/engine.rs:12754). Staging: residual recovery through `crates/uorust/src/mir/residual.rs` (absent on staging) on top of UE-104/115 compiler pairs | RESID workstream after LINK |
| UE-127 | SC-08 | A qualified standard trait call on a primitive receiver may import its unique concrete implementation from the target-matched compiler library, ... | missing | #11: cb2cfc02 (src/mir/link.rs:2283; tests/engine.rs:12815). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging) | LINK workstream |
| UE-128 | SC-09 | A refused compiler closure can use its paired runtime body when its owner, argument types and complete capture layout match, preserving ordinary ... | missing | #11: 464c22f3 (src/mir/residual.rs:296; tests/engine.rs:12854). Staging: residual recovery through `crates/uorust/src/mir/residual.rs` (absent on staging) on top of UE-104/115 compiler pairs | RESID workstream after LINK |
| UE-129 | SC-10 | A uniquely catalogued implementation may recover its own compiler-paired body across otherwise ambiguous method paths, subject to exact source, ... | missing | #11: f9c3ad03 (tests/engine.rs:12911). Staging: residual recovery through `crates/uorust/src/mir/residual.rs` (absent on staging) on top of UE-104/115 compiler pairs | RESID workstream after LINK |
| UE-130 | SC-11 | A caller may recover a locally refused compiler-generated dependency from its catalogue-bound paired implementation in the dependency's own target ... | missing | #11: 2cc50b5e (tests/engine.rs:12984). Staging: residual recovery through `crates/uorust/src/mir/residual.rs` (absent on staging) on top of UE-104/115 compiler pairs | RESID workstream after LINK |
| UE-131 | SC-12 | Qualified standard-library calls may draw on the retained std compiler capture at its exact source and target binding, preserving prior providers ... | externally blocked | #11: 592636d8 (src/mir/link.rs:2226). Staging: extends the compiler-library graph and identity catalogue (`mir/link.rs`, `mir/core.rs`, new `mir/definitions.rs`, `mir/identity.rs`, absent on staging); consumes Factory-retained compiler captures (alloc/core/std, 17,162 core MIR files) bound to the SDK Factory output digest | needs the Factory-retained capture artifacts from the pinned SDK |
| UE-132 | SC-13 | A source refusal naming a registry dependency can enter native projection under the same compiler identity, field-view and SDK verdict rules as ... | missing | #11: cd3a02d8 (tests/engine.rs:13056). Staging: residual recovery through `crates/uorust/src/mir/residual.rs` (absent on staging) on top of UE-104/115 compiler pairs | RESID workstream after LINK |
| UE-133 | SC-14 | The MIR reader preserves qualified nullary constructors whose compiler-written type arguments contain compound Rust types and sends them through ... | implemented in lane E11 | #11: 366ac5c5 (src/mir/parse.rs:1221). Staging: staging crates/uorust/src/mir/parse.rs rvalue admits only `[A-Za-z0-9_:<>, &']` owners and split_path closes `<` on `->`; built here: 02744a47 | none in this lane (generated outputs owed below) |
| UE-134 | SC-15 | The finite native-provider domain retains its greatest dependency-closed set, preferring the earliest viable body. Invalidation visits each ... | missing | #11: 3a47d42d (src/mir/residual.rs:219; src/mir/residual.rs:280). Staging: residual recovery through `crates/uorust/src/mir/residual.rs` (absent on staging) on top of UE-104/115 compiler pairs | RESID workstream after LINK |
| UE-135 | SC-16 | Native dependencies from literal path modules can carry their source-bound fieldless enums across the compiler ABI. Qualified module identity and ... | missing | #11: e7d21759 (tests/engine.rs:13112). Staging: residual recovery through `crates/uorust/src/mir/residual.rs` (absent on staging) on top of UE-104/115 compiler pairs | RESID workstream after LINK |

## Workstreams implemented in lane E11 (branch lane/e11)

Each port re-implements the source commit on the staging code (the source history is
separate, so `git cherry-pick -x` does not apply); every commit carries `Ported-from:` and
credits Alexander Flom. Tests are renamed to the target IDs (CM-02); each new test failed on
the staging base before the change, except SB-03, whose API change makes the old code fail
to compile rather than fail the test.

| Workstream | Targets (source) | Commit | Tests |
| --- | --- | --- | --- |
| Surface recursion, cross-file order, crate-relative spans | SB-03 (UE-23), SB-04 (UE-24), SB-05 (UE-25) | 1c44cf04 | `crate_relative_impl_spans_use_only_the_defining_crate_sb_03` (mir/link.rs), `recursive_descent_must_name_a_callers_parameter_sb_04` (lift.rs), `surface_dependencies_cross_files_without_splitting_mutual_groups_sb_05` (project.rs) |
| Exported numeric parameter macros | SB-02 (UE-22) | 76439c4c, fix 357711eb | `numeric_parameter_macros_lift_without_rewriting_the_sources_sb_02` (tests/numeric_macros.rs) |
| MIR reader: compound nullary constructor owners | SC-14 (UE-133) | 02744a47 | `qualified_nullary_constructors_keep_compound_types_sc_14` (mir/parse.rs) |
| MIR dump flags encode every body | SB-10 (UE-32) | c5d8c198 | `metadata_collection_preserves_pre_llvm_bodies_sb_10` (mir/mod.rs) |
| UE-16 own-path clause | UE-16 (statement + test) | ec46b152 | `every_function_has_a_row_of_its_own_inline_module_path_ue_16` (tests/engine.rs) |

357711eb fixes 76439c4c: the first port re-parsed rewritten files from raw text and lost the
UE-21 figure resolution ingest applies, failing two `figures_lift_*_ue_21` tests; the fix
resolves figure calls first. Measurement below was taken before the fix; the fix adds no row.

SB-10's registered statement is narrower than source UE-32: under `cargo rustc` rustc merges
`--emit=metadata` with cargo's own `--emit=...,link`, so dumps still link; only a compile with
the dump flags alone emits no native archive. The statement says exactly that.

## Host register measurement

Built binary, `uorust mir .`, then `uorust project . --mir --verdicts lift-verdicts.toml`
(stamp 2026-11-11T00:00:00Z). With `--register frontier.toml` the base itself is refused:
`uorust::lift::refused` was lifted and is now residue (`mir::Verdict: a translation the
verifier has not decided yet`), the known SDK re-proof debt, so the counts are taken without
admission and the lifted-kappa law is checked by comparing the two frontiers directly.

| Measure | Base 29401555 | Lane head | Delta |
| --- | ---: | ---: | ---: |
| functions | 1878 | 1884 | +6 |
| lifted | 465 | 465 | 0 |
| residue | 947 | 949 | +2 |
| foreign | 217 | 220 | +3 |
| effect | 249 | 250 | +1 |
| translator rows (mir/lift/lex) | 674 | 674 | 0 |
| translator uncertified (UE-18) | 500 | 500 | 0 |

No lifted kappa of the base is unlifted at the lane head; no translator function was added,
so the UE-18 delta of every workstream is 0 (modified translator functions were neither
lifted nor kappa-listed). The six new rows are all outside translator scope:
`project::expression_calls` and `project::surface_dependency_order` (WS1) are residue
(`mir::TerminatorKind::Goto: a loop nested in a loop`); `literal_macros::{numeric,
exported_literals, Expand::visit_expr_mut}` (WS2) are foreign (syn) and
`literal_macros::expand` is an Fs effect. Per workstream: WS1 +2 residue; WS2 +3 foreign, +1
effect; WS3, WS4, WS5 0. VR-01's pull-request ratchet refuses more residue or more unlifted
functions than the base, so WS1 and WS2 as committed would be refused by VR-01 unless an
owner admits the increase or the helpers are rewritten to lift (WS1's two helpers are the
candidates; WS2's syn-typed functions cannot lift without a syn model).

## Round 2 evidence (owner decisions D-1204-4 and D-1204-6, 2026-12-04; ledger section 7 at `f4ce20da`; lane E11b, base `7dd8a0a5`)

The owner authorized SB-79, SB-18 and the SB-40 retirement, accepting a changed staging
expectation only where independent semantic evidence establishes it. Each probe below was
compiled with rustc 1.97.0 (`rustc --edition 2021`, `--emit=mir` for the MIR lines); probe
sources are not committed.

### SB-79 (UE-31): qualified type paths

Rust semantics: a path whose first segment is `crate`, `self` or `super` is resolved from the
crate root, the current module or its parent (Rust Reference, Paths: path qualifiers), and a
first segment naming a child module of the current module resolves to that module (2018
uniform paths; a same-named import would be E0255). The path names the declaration at its end,
whatever the current scope binds to the bare last segment.

rustc behaviour, on the SB-79 test's crate plus the `paths` crate of the existing test:

- `Holder.number: crate::a::Declared` reads `_0 = copy (((*_1).0: a::Declared).0: u8)` in
  `inner::number`, and `Holder.flag: Declared` (imported `crate::b::Declared`) reads
  `(((*_1).1: b::Declared).0: bool)`. `std::any::type_name` prints `pathed::a::Declared` and
  `pathed::b::Declared`. `h.number.right` is E0609 ("no field `right` on type `a::Declared`").
- `fn direct(_1: &a::Declared) -> u8` and `fn nested(_1: Vec<a::Declared>) -> Vec<a::Declared>`.
- `fn theirs(_1: inner::P) -> u8` (written `crate::inner::P` in the root) and `fn back(_1: P)
  -> u8` (written `super::P` in `inner`). Coercing `theirs` to `fn(P) -> u8` (the root's `P`)
  is E0308.
- In the construct-site fixture, `fn fa(_1: &a::Node)` and `fn fb(_1: &b::Node)` (written
  `a::Node`/`b::Node` from the root).

Changed expectations, and why the old ones were wrong:

1. `project.rs` `inline_a_type_written_through_a_module_path_is_not_the_readers_own`: the old
   test asserted that `paths::theirs` and `paths::inner::back` do not lift. That was a sound
   refusal, not a semantic fact: it compensated for the reader shortening a path to its last
   segment (`ast::Path::localized`). With the path read first (`RustType::qualified`), they
   lift with `parameters: [p : PathsInnerP]` and `[p : PathsP]`, the types rustc's MIR gives.
   `paths::make` (a `crate::inner::P { .. }` literal in its body) still does not lift: the
   body reader still uses the last segment, so a shared name written through a path in a body
   stays blinded.
2. `project.rs` `register_kai_a_type_construct_is_sited_where_its_names_are_written`: the old
   test expected `fa`/`fb` to stop at the constructs `a::Node`/`b::Node` (the path read as no
   type). rustc types those parameters as the inline modules' own `Node`, whose field
   `c: RefCell<u8>` is outside the lift. The stops are now `KaisitesANode.c: RefCell<u8>` and
   `KaisitesBNode.c: RefCell<u8>`, sited at the same lines 25 and 34. (#11 wrote
   `UnsafeCell<u8>` because its fixture differs; staging's fixture uses `RefCell`.)

Implementation on staging: each scope overlay also maps `crate::`, `self::` and `super::`
paths to every type of the crate. The UE-28 child-module path rule no longer excludes names
that two of the crate's modules declare. Field and signature types are qualified before
`localized`. A shared name is blinded only where a path to it does not resolve (fields), or
where it is written through a path in a function body. `project.rs` and `ast.rs` are outside
UE-18 translator scope; `lift.rs` is unchanged.

### SB-18 (UE-40): renamed imports and generic shadowing

Rust semantics: `use path as Name` binds `Name` in the importing module to the item at `path`
(Rust Reference, Use declarations: `as` renaming). A generic parameter of a function or impl
is a type name in scope inside that item and shadows a module-level name of the same
spelling (Reference, Generic parameters; Names, scopes: generic parameter scopes).

rustc behaviour (rustc 1.97.0, `--emit=mir`):

- `pub use inner::Deep as Alias; pub fn fr(x: &Alias)` compiles to `fn fr(_1: &Deep) -> u16`.
- With `use crate::data::Payload as Renamed;`: `fn direct(_1: Payload) -> Payload`, `fn
  keep(_1: Held) -> Held`, and `get` reads `_0 = copy (((*_1).0: data::Payload).0: u8)`.
- With `use crate::data::Payload as T;` also in scope, `hold_generic<T: Read>(x: &T)` is
  `fn hold_generic(_1: &T)` and `main` calls `hold_generic::<u8>`, so its `T` is the parameter,
  not `Payload`.

Changed expectation, and why the old one was wrong: `project.rs`
`register_kai_a_type_construct_is_sited_where_its_names_are_written` expected `fr` to stop at
the construct `Alias`, as if `Alias` named no type. rustc types the parameter as `inner::Deep`,
whose field `c: RefCell<u16>` is outside the lift. So the stop is now `Deep.c: RefCell<u16>`,
at the same site, line 75. (#11 wrote `UnsafeCell<u16>`; staging's fixture uses `RefCell`.)

Implementation on staging: a scope's overlay maps each `use .. as` local name whose path leads
to a type of the crate. A function's own type parameters and its impl block's parameters are
removed from its scope's names. Outside UE-18 translator scope.

### SB-40 (UE-62): delivery-policy authority retired

Owner clarification (2026-12-04): Qortara Logic defines repository governance. UORust consumes Qortara Logic's governed-work routing, repository policy and lifecycle gates; it does not define a competing delivery-governance engine. The repository's accountable owner register, authorized decisions, host enforcement and project-specific CI/SDK/conformance obligations remain binding. CI-06/CI-08/CI-09/VR-01 are product evidence and enforcement contracts, not a second governance authority. SB-40 stays retired; no replacement delivery-policy engine or duplicate registry row is authorized. Any unique necessary governance capability belongs upstream in Qortara Logic through the authorized policy process, not in a parallel UORust authority. This clarification records the owner direction; it does not amend root GOVERNANCE.md, bypass its accountable-owner amendment rules, change Qortara runtime policy, or attest that host checks ran.

Source 13889497 adds `model/delivery-policy.json`, `crates/uorust/delivery/guard.py` (a
preflight over agent delivery plans, bindings and receipts) and a test that runs it. Each guard
control, compared with staging's authoritative framework:

| Guard control | Existing control | Disposition |
| --- | --- | --- |
| DG_SCHEMA, DG_STRATEGY (plan schema, registered work classes) | none; these classify agent campaign plans, which no staging artifact carries | not a delivery control; nothing to bind to |
| DG_LEAF_PLAN (no per-function repair queues) | none | planning methodology, not delivery integrity; a new rule of this kind would be new owner policy, not part of retiring a duplicate |
| DG_PARTIAL_SCOPE (whole registry, unchanged function population and source) | VR-01 (the base-bound PR ratchet refuses fewer lifted, more residue or more unlifted functions); UE-18 (the translator count) | covered |
| DG_AUTHORITY (authority pinned to local bytes) | CI-08 (manifest bound to an authenticated digest, bytes bound to the diff); CI-09 (artifact identity and digest) | covered |
| DG_MANUAL_SEMANTICS (frozen manual semantic registry) | none; the registry it guards (#11's native model TOML) does not exist on staging | no subject on staging |
| DG_INPUT_BINDING (source, tool, MIR, SDK, verdict bindings) | CI-06 (land-register.sh states its measured commit, head and MIR key); VR-01/CI-07 (binding verified again in pr-ratchet) | covered |
| DG_UNCHANGED_FAILURE (no rerun of unchanged failed work) | CI-06 (FAILED/REFUSED outcomes stated with the exit status unchanged; deferrals left to the next run) | not necessary: a rerun gets a new typed outcome and changes no evidence |
| DG_RECEIPT (reuse only intact receipts) | CI-08/CI-09 (mismatched claims, bytes or digests are refused) | covered |
| DG_EVIDENCE, DG_BASELINE_LOSS (SDK-verified, no lost lifted) | VR-01 (no fewer lifted); UE-18 (certified) | covered |
| DG_FALSE_COMPLETION (completion needs every function, release gate, adoption) | CI-06 (every outcome is a producer claim, not evidence; consumers verify main) | covered |

GOVERNANCE.md names the accountable owners and grants no tool authority, so a second policy
file would be a parallel authority beside it. No guard control is both unique and necessary
for staging's delivery path, so no CI row is amended and no file of 13889497 is ported. SB-40
is retired, not reused. If the owner wants DG_LEAF_PLAN or DG_MANUAL_SEMANTICS as policy, that
is a new decision, recorded under "Owner decisions needed" below.

## Owner decisions needed

1. VR-01: admit +2 residue/+4 foreign-or-effect from WS1/WS2, or require WS1's helpers to be
   rewritten to lift before integration (WS2 cannot lift its syn-typed functions).
2. SB-79 (UE-31) and SB-18 (UE-40): decided 2026-12-04 (accept on independent semantic
   evidence; see Round 2 evidence).
3. SB-08 (UE-28) and SB-09 (UE-29): renaming colliding MIR translations and the bounded
   prove loop change SDK verdict digests and `uorust prove` refusal semantics.
4. SB-40 (UE-62): decided 2026-12-04 (D-1204-6): retired; see Round 2 evidence.
5. Optional, new policy (not required by D-1204-6): whether planning rules such as #11's
   DG_LEAF_PLAN or a manual-semantics freeze should become CI rows.
6. SB-01/SB-06/SB-07: owner accepted equivalence to staging UE-21/UE-44/UE-45 on 2026-12-04. Keep historical mappings, do not allocate duplicate IDs; reconcile SB-01 test-count discrepancy during qualification.

## External blockers

- Pinned PrismPM/LexLean SDK (`lexlean verify`/`fmt`/`lock`, docker): needed by most native
  rows' acceptance tests and by any change to generated projections; not available here.
- Factory/SDK compiler captures: UE-103/104/105 (pinned Rust source archive and compiler body
  graph) and UE-115/121/131 (Factory-retained alloc/core/std captures).
- Offline crates.io packages used by UE-113 (serde 1.0.229) and UE-120 (rustc-hash 1.1.0).

## Remaining workstreams (dependency order)

1. REG: registry carrier register (5522629b `registered.rs` plus lift/names readings) for
   UE-30/33/34/36/37/42/49/51/57/60, then UE-113/UE-120 alias identity. Mostly `lift`/`names`
   (translator scope for lift).
2. LOWER: native MIR lowering kernels (codec/flow/views/int) for the 21 LOWER rows. Translator
   scope: every new `uorust::mir::` function counts under UE-18 until lifted and certified.
3. SOURCE: `mir/source.rs` semantic import (22 rows), after LOWER and REG.
4. LINK: compiler-library graph, identity catalogue, definitions (10 rows, plus the 6
   externally blocked rows).
5. RESID: residual recovery (9 rows), after LINK.
6. PROVE: campaign/verdict reuse (14 rows, plus SB-09), SDK-validated.
7. Surface rows awaiting decisions: SB-08, SB-09, SB-13 (UE-35, SDK formatter), SB-17
   (UE-39, SDK evidence only), SB-26 (UE-48, fixture regeneration). SB-79 is built and SB-18
   partially built (round 2); SB-08/SB-09 are assigned to lane PROVE (D-1204-5).

Unregistered reservations stay reserved: every SB/SC target in the table above that is not
listed as implemented (SB-01, SB-06..SB-09, SB-11..SB-99 except SB-10, SB-18 and SB-79,
SC-01..SC-16 except SC-14). SB-40 is retired (D-1204-6) and is not reallocated.

## Generated outputs owed to the final SDK generate

- `frontier.toml` (this workspace's lift register): six new product functions and changed
  kappas of the modified functions (lift::fn_call, lift::lift_all, mir::resolve_impls,
  mir::link::CoreLink::new, mir::core::{census, shard}, mir::parse::{rvalue, split_path},
  embed::{sample, embed_linked}, ingest::{workspace, source}, project::behavior).
- `lift-verdicts.toml`: re-prove of any MIR translation whose digest moved (not established
  without the SDK).
- crates/certified/** and the self projection (`crates/uorust/spec/*.rs`, app self-model):
  unchanged by hand; regenerate in the SDK generate.
- The thermostat fixture projection is byte-identical between base and lane binaries in this
  environment (both differ from the committed golden by the same library-root refusals, an
  environment effect), so no fixture regeneration is owed by this lane.

No workflow change is needed for these workstreams.


## Q18 owner equivalence acceptance (2026-12-04)

Owner decision, 2026-12-04 (Q18): Authorize Q18 equivalence acceptance for SB-01 → UE-21, SB-06 → UE-44, and SB-07 → UE-45. For SB-01, accept the existing explicit column non-behavior declaration policy, retaining the documented reason, movement records, line-movement refusal and lifting identity safeguards. Reconcile the historical test-count discrepancy during consolidated qualification. Preserve all mandatory regression, SDK, frontier, conformance and independent review obligations. Do not duplicate the equivalent requirements in the SB/SC registry. Retain the historical denominator of 115 and preserve SB-40's authorized retirement.

The earlier 17-test assertion is historical, not freshly confirmed: the final reconciliation located 16 named historical figures.rs tests, all retained. See accel-1-final-source-reconciliation.md for exact evidence and discrepancy. The three historical slots remain mapped, not reusable or duplicated. This decision does not qualify the staging equivalents or clear SB-22.
