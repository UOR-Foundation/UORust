# Owner decision packet 1204 (D-1204-17)

Staging `integration/accel-1`, read at `09d64dd4` (a successor of `c9e6f202`).
Read-only research, plus this file. No code was changed, no cargo build ran and
no new measurement was taken. Every number below comes from a register that was
already measured. The tool used to read the registers is the UE-18 counter
`count.py` (scratchpad), applied to existing files with
`python3 count.py REG REV [OLDREG]`. All revisions read carry the same
`crates/certified/manifest.toml` blob (`ccb716f6`), so REV does not change any
count. This packet grants no admission, exception or approval. Each
disposition below is a recommendation only.

Markers used:
- **[V: source]**: verified at the named source.
- **[NE]**: not established.
- **[derived]**: inferred from verified facts and not measured; the
  inference is stated.

## 0. Inputs and baselines

| Fact | Value | Marker |
|---|---|---|
| UE-18 base | The base revision's committed `frontier.toml`. main `f4332bf0`: 674 in-scope rows, **491** uncertified | [V: count.py on `git show f4332bf0:frontier.toml`] |
| Staging committed register (stale until Q1) | 512 uncertified | [V: count.py on `09d64dd4:frontier.toml`]. Not a ratchet input |
| Register LOWER `lowerm/frontier-base.toml` (rev 97f220cb, parent of SB-19) | 491 uncertified; 466 lifted / 948 residue / 250 effect / 220 foreign | [V: count.py] |
| Register LOWER `lowerm/frontier-sb19.toml` (daf58844) | 492 uncertified; 466 / 949 / 250 / 220 | [V: count.py] |
| Register E45 `e45tools/e45b-base-frontier.toml` / `e45b-head-frontier.toml` (the brief calls them base-/head-frontier.toml) | 495 / 495 uncertified; 475/955/251/220 to 480/965/252/222 | [V: count.py] |
| MIR-verdict-dependent lifted rows on the host register | 5 of 8 workspace verdicts are proved, and those 5 rows are lifted: `mir::int::helper`, `lift::some`, `lift::refused` (all three certified), `xtask::scaffold::id_is_well_formed`, `project::compiler_semantics` | [V: `lift-verdicts.toml` at 09d64dd4, `lowerm/frontier-base.toml`, manifest] |
| Fixture `tests/fixtures/mir-path/lift-verdicts.toml` | 11 verdicts; no `model_context_sha256` field | [V: 09d64dd4] |
| A digest mismatch makes a lifted MIR row residue ("a translation the verifier has not decided yet") | UE-17: "a projection lifts a translation only on a proved verdict of its digest". Precedent: `lift::refused` | [V: main `model/ids.toml` UE-17; reconcile-11.md host measurement] |

Discrepancy, recorded but not resolved: ledger section 8 gives #45 UE-18 as
"503 -> 503 on the lane base". count.py on the E45 registers gives 495 -> 495.
The delta is 0 in both readings. Which method the 503 figure used is [NE].

### Dependency counts (ordering rule from the owner addition)

The graph combines two sources:
- The dependencies that the ledger, the inventory and the brief state (SB-43
  on SB-12/SB-13/SB-42; SB-47 on SB-43; SB-48/64/65/73 on SB-47;
  SB-46/52/62/89/94 on SB-09/30/31; SB-73/74/76/98 on SB-46 and SB-64).
- The lane RS identifier scan `rs/prereq.txt`, which lists the #11
  identifiers a row's code uses that staging lacks, with the commit that
  introduced each. It covers 21 SOURCE rows only. LOWER and PROVE rows were
  not scanned.

Two edges were checked here:
- SB-31 needs SB-30: 4e1d0777 edits SB-30's `shared_context_error` and
  proof context [V: git show].
- SB-47's `tests/cli.rs` hunk needs SB-46: `model_context_sha256` first
  appears in 2c3a93e3 (SB-46), which is an ancestor of 65847376 [V: git log -S].

Counts are transitive dependents among #11 rows. They are a lower bound
wherever the scan did not reach [derived; graph script `depgraph.py` in the
scratchpad].

| Item | Transitively blocked rows | If SB-47's cli hunk is imported verbatim (adds SB-47 -> SB-46) |
|---|---:|---:|
| SB-12 | 18: SB-43 47 48 50 60 64 65 67 70 72 73 74 75 76 80 81 82 98 | 18 |
| SB-47 | 14: SB-48 64 65 67 70 72 73 74 75 76 80 81 82 98 | 14 |
| SB-30 | 10: SB-31 46 52 62 73 74 76 89 94 98 | 21 |
| SB-31 | 9: SB-46 52 62 73 74 76 89 94 98 | 20 |
| SB-19 | 0 recorded | 0 |
| SB-22 | 0 recorded | 0 |
| #45 ownership reading | 0 recorded | 0 |

Sections follow this order. Ties at 0 are ordered as integrated first, then
held. SB-43 also needs SB-13 (UE-35, SDK formatter), which is not part of
this packet. **Deciding SB-12 alone does not unblock SB-43.** SB-13 remains
an open owner item [V: reconcile-11 UE-65 row; inventory].

---

## 1. SB-12 (source UE-34): RcCellRef shared-cell carrier

**Requirement.** #11 UE-34, introduced in adc11652 (Alexander Flom,
2026-11-18), held unchanged at #11 head e7d21759 [V]:

> Passive Rc and Arc ownership of RefCell and Cell retains allocation identity
> in explicit reference carriers rather than snapshotting mutable contents;
> transport and cloning lift, while allocation, content reads and writes, owner
> counts, value equality and native export without a heap model remain refused

**Proposed change (adc11652, lift.rs part) [V: git show]:**
- Prelude asset: adds `RcCellRef` and `ArcCellRef`, each written
  `inductive{ constructors: [{name: Allocation, fields: [Nat]}] }`.
- `Types::named`: `("Rc" | "Arc", 1) if imported && cell_of(..) is RefCell|Cell`
  now gives `Ty::Named("Prelude::{Rc,Arc}CellRef")`. Locks (Mutex, RwLock)
  stay residue.
- `std_call`: `Rc::clone`/`Arc::clone` accepts any argument expression where
  the workspace does not declare `Rc`/`Arc`. Before, it required a non-mutable
  `&a`.
- `project/library.rs` `admit`: a root that reaches `{Rc,Arc}CellRef` is
  refused with "it reaches a shared cell reference, whose native export
  requires a heap and ownership model". Test
  `library_shared_references_require_a_native_heap_model_ue_34`.
- Tests: `fields(&types, "Cellular") == [inner: Prelude::RcCellRef]`; and
  `*m.inner.borrow()` and `*m.inner.borrow_mut() = 1` must still fail to lift.
- Generated outputs: fixture `mir-path` verdict `walk::through_raw` digest
  64dccef5.. -> 27c2a6e1..; thermostat Prelude hashes in `uorust.manifest`.

**Accepted expectation it replaces [V].** Main f4332bf0 lift.rs:12370 and
staging lift.rs:13804, in `shared_ownership_reads_as_its_content`:
`assert_eq!(types.outside["Cellular"], "Cellular.inner: RefCell<u32>");`. Under
this expectation the cell is outside the lift and is the leaf. The #11 hunk
targets #11's own wording ("a RefCell that another owner shares"), so a
staging port has to rewrite the staging line.

**Alternatives.**
- A. Accept the carrier and change the expectation, with D-1204-4-style
  independent semantic evidence. The evidence would be a rustc probe showing
  that `Rc::clone` shares one allocation (`Rc::ptr_eq`), plus negative
  controls showing that borrow, borrow_mut, `Rc::new(RefCell::new(..))`,
  counts and `==` stay refused.
- B. Defer SB-12. SB-43 and its 16 further dependents stay blocked.
- C. Port SB-43 without the carrier, refusing Rc<RefCell>. That changes
  SB-43's semantics. Not recommended.

**Semantic consequences.**
- A `Rc<RefCell<T>>`/`Arc<Cell<T>>` value becomes an opaque identity token.
  Reading or writing its contents still yields no lifted value, so no
  snapshot semantics are introduced [V: hunk tests].
- Native library export gains a typed refusal.
- The `Rc::clone` argument broadening is semantically neutral:
  `Rc::clone(&mut x)` coerces to `&Rc` [derived from Rust coercion rules; no
  rustc probe was run].
- The Prelude asset changes. Whether staging's verdict digest binds the
  Prelude is [NE]. On #11 one fixture digest moved.
- Thermostat fixture regeneration is owed to the SDK writer (Q1).

**Frontier impact.** Not measured.
- UE-18 static reading: the hunks add no translator function. The two
  modified ones, `lift::Types::named` and `lift::std_call`, are already
  residue on `lowerm/frontier-base.toml`, so the expected UE-18 delta is 0
  [derived].
- VR-01: no new function in the hunks [V]. Residue could fall where
  workspace types hold `Rc<RefCell<..>>` [NE].

**Downstream.** SB-43 and SB-60 directly; 18 transitively (section 0).

**Recommended disposition: A, accept on independent semantic evidence (same
standard as D-1204-4), with SB-13 decided alongside.** Rationale: it replaces
a sound but lossy refusal with a carrier that still refuses every content
operation, and it is the head of the largest blocked chain.

## 2. SB-47 (source UE-69, #11 65847376): compiler struct views

**Requirement.** #11 UE-69, from 65847376 (Alexander Flom, 2026-11-19) [V]:

> Compiler struct views preserve every declared field through SDK products,
> retaining unavailable field meanings as parametric values while compiling
> known field access and update; incomplete shapes, recursive unfolding,
> opaque operations, unresolved dispatch and unmodeled drop effects remain
> typed residue

**Proposed change [V: git show 65847376]:**
- New `mir/views.rs` (165 lines) with `touches`, `borrows_mutably`, `bind`
  and nested `bind::written`.
- `lower.rs`: bodies whose locals touch a native view, or have parametric
  types, take the generic path.
- `project.rs`: `Types::native_views` and generic parameters collected from
  signatures.
- Tests: `compiler_struct_views_preserve_opaque_fields_ue_69` and
  `compiler_struct_views_refuse_unbound_custom_calls_ue_69` (engine.rs), and
  `views_follow_shapes_and_keep_unknown_fields_ue_69`.
- `tests/cli.rs` (UE-17 CLI test):
  - **before:** `assert_eq!(original, committed)`, with `original` = migrated
    minus `model_context_sha256` lines;
  - **after:** both sides stripped of those lines, plus
    `if committed.contains("model_context_sha256 = ") { assert_eq!(migrated, committed) }`.
- Fixture: all 11 `walk::*` digests replaced and `model_context_sha256`
  added.

**Staging state [V: tests/cli.rs:136-190 at 09d64dd4].**
- Staging's test asserts exact byte equality of the verdicts after
  `prove`, and "in 0 verifier runs".
- Staging has no `model_context_sha256` anywhere in `src`.
- The #11 hunk presupposes SB-46 (2c3a93e3). On #11 it is equal to or
  stronger than #11's previous assertion (exact equality whenever rooted
  evidence is committed) [derived from the hunk].
- Staging's current exact-equality assertion is at least as strong as both
  [derived].
- The fixture digests on #11 differ from staging's (for example,
  `walk::capped_sum` is cd4aa953.. on staging). The #11 fixture hunk is not
  portable byte for byte.
- Which part of #11's digest moves SB-47 itself causes, as opposed to the
  earlier SB-46 digest scheme, is [NE].

**Alternatives.**
- A. Port views and **keep staging's exact-equality CLI assertion**. Owe the
  fixture verdicts to SDK re-proof (Q15). The CLI test is already a listed
  host-known failure (ledger section 4).
- B. Port with #11's cli.rs hunk after SB-46 lands. This adds the dependency
  SB-47 -> SB-46 -> SB-09/30/31.
- C. Defer (14 rows stay blocked).

**Semantic consequences.**
- Native lowering reads complete source structs with opaque fields as
  parametric values. Opaque methods, incomplete shapes and drop effects stay
  residue [V: statement and tests].
- Native translation text changes for bodies that touch views. Their
  verdict digests move [derived].
- No weakening of the UE-17 evidence assertion under A.

**Frontier impact.** Not measured.
- UE-18 static: +4 `uorust::mir::views::` functions until lifted and
  certified [derived from the diff].
- VR-01: [NE].
- Lifted MIR rows (section 0) are at risk until re-proof [derived].

**Downstream.** Blocked by SB-43, so SB-12 must come first [V: ledger, "also
blocked on SOURCE 4391afe6"]. Blocks SB-48, SB-64, SB-65 and SB-73 (brief),
plus scan edges to SB-67, 70, 75 and 80; 14 transitively.

**Recommended disposition: A, approve the semantic change without importing
the cli.rs hunk; keep the exact-equality UE-17 assertion and discharge the
moved fixture digests by SDK re-proof at Q1/Q15.** Rationale: it keeps the
stronger staging assertion and removes a needless dependency on SB-46.

## 3. SB-30 (source UE-52, aa7f6597 and 4e1d0777): context-bound proof digests

**Requirement.** #11 UE-52, introduced in aa7f6597 and refined in 4e1d0777
(Alexander Flom, 2026-11-18); unchanged at e7d21759 [V]:

> Native proof digests bind the shared source and type context, bundled
> semantic assets and pinned SDK lock, plus each translation's native
> dependency closure; changing a source callee invalidates its callers' cached
> decisions while unchanged replay reuses them, and shared-context SDK errors
> stop the campaign without poisoning individual function verdicts

**Proposed change [V: git show].**

project.rs `behavior` builds the proof context:

```
proof_context = sha({"spec":"uorust/native-proof-context/2",
  "sdk":include_str!("../../../prismpm.lock"), "assets":crate::assets::FIXED,
  "source":lifted.iter().map(render_decl), "types":format!("{mir_scopes:?}"),
  "limits":format!("{:?}",ctx.limits)})
```

- `mir_lift` replaces each translation's digest with
  `sha({"context":proof_context, "dependencies": closure digests})`.
- prove.rs `verify` returns `UorustError::Tool("shared proof context ...")`
  for a diagnostic outside `Behavior.lex.tex` with no named declaration.
- 4e1d0777 narrows this to `shared_context_error` (new function) and adds
  `"proof_strategy":"reachable-declarations/1"` to the context.
- Tests: `a_shared_model_failure_is_not_a_function_verdict_ue_52` and
  `module_behavior_failures_remain_batch_feedback_ue_52`.
- aa7f6597 also carries SB-29 (word conversions, externally blocked). Only
  its prove.rs and project.rs parts belong to SB-30.

**Alternatives.**
- A. Accept as one explicitly authorized digest-scheme transition, bundled
  with SB-31 and SB-08/SB-09 (D-1204-5) so that a single SDK re-proof
  campaign covers them. Under D-1204-5, historical verdicts stay retained
  (SB-24).
- A'. As A, but replace the `Debug`-formatted `types` and `limits` with a
  canonical serialization before porting.
- B. Defer SB-30, SB-31 and their dependents (10 rows).

**Semantic consequences.**
- Every committed verdict digest changes: 8 workspace verdicts and 11
  fixture verdicts [V: counts; derived: all change, since the context is
  in every digest]. No existing proof identity survives. This is in tension
  with D-1204-5 ("existing valid proof identities preserved wherever
  applicable"), so it needs an explicit owner transition.
- Invalidation is coarse: any change to any lifted source declaration, the
  SDK lock, assets or limits invalidates every native verdict [V: hunk].
- Digests depend on Rust `Debug` output, which is not a stable format
  [V: hunk].
- A shared-context SDK error aborts the campaign instead of recording
  per-function refusals [V].

**Frontier impact.** Not measured. [derived] Until SDK re-proof:
- The 5 lifted MIR-verdict rows become residue: VR-01 lifted -5 /
  residue +5, and UE-16 refuses them.
- UE-18 rises by 3: `mir::int::helper`, `lift::some` and `lift::refused` are
  certified now.

Q1/Q2 re-proof must restore them before any ratchet is read (ledger section
2). Static: 4e1d0777 adds `mir::prove::shared_context_error` (+1 translator
function); the aa7f6597 SB-30 hunks add none, and `prove::verify` is already
an effect row [V: lowerm register].

**Downstream.** SB-31, SB-46, SB-52, SB-62, SB-89, SB-94, then
SB-73/74/76/98; 10 rows.

**Recommended disposition: A', approve one versioned digest-scheme transition
with canonical serialization, bundled with SB-31 and SB-08/09 under one SDK
re-proof at Q1.** Rationale: caller invalidation is a soundness requirement
for cached verdicts, and bundling pays the forced re-proof once.

## 4. SB-31 (source UE-53, 4e1d0777): reachable declaration closure

**Requirement.** #11 UE-53, from 4e1d0777 [V]:

> Native trials verify the reachable declaration closure of their complete
> obligations, including transitive definitions, type schemas and mutual
> groups, instead of unrelated source acceptance roots; native counterexamples
> remain refused and full-project acceptance still fails on its own false
> assertions, while unattributed verifier failures never become fabricated
> per-function counterexamples

**Proposed change [V: git show 4e1d0777].**
- New tokenizer `lex::proof_closure(text, roots)` (+180 lines in lex.rs).
  `prove_bounded` rewrites `src/Behavior.lex.tex` to the roots' closure.
- `components.len() == 1` becomes `<= 1`.
- In the unattributed branch, the per-candidate
  `Decision::Refused(first)` insertion is replaced by
  `Err(UorustError::Tool("inconclusive native proof: {first}; no function
  verdict recorded; SDK receipt ..."))`.
- Tests: `proof_closure_keeps_transitive_types_and_mutual_groups_ue_53` and
  `native_trials_keep_only_reachable_obligations_ue_53`.
- Both the closure and the error survive at e7d21759 [V].

**Staging behaviour it replaces [V: prove.rs:328-352 at 09d64dd4; main
f4332bf0 prove.rs:286-299].** When a single-candidate trial fails without
attribution, the candidate is recorded as `Refused` with the first
diagnostic, or with "the verifier failed without a diagnostic". This is
admitted main behaviour under UE-17. `prove_bounded` exists only on
lane/prove2 (SB-09, fd45a3e5) [V], so SB-31 needs SB-09.

**Alternatives.**
- A. Accept: unattributed failures abort the campaign and are not recorded.
- A2. Accept the closure, but record unattributed failures as a distinct,
  non-reusable "inconclusive" outcome instead of aborting. This needs a
  modelled status and is a new semantic decision.
- B. Defer.

**Semantic consequences.**
- Trials are no longer contaminated by unrelated false source roots
  [V: statement].
- A per-function refusal is recorded only with attribution. This is more
  honest evidence (R2).
- A single inconclusive function stops a whole campaign, which is an
  availability cost [V].
- The digest changes again through `proof_strategy`, folded into SB-30's
  transition [V].

**Frontier impact.** Not measured.
- UE-18 static: +1 `uorust::lex::proof_closure`, plus SB-30's
  `shared_context_error` if counted with this commit [derived from the
  diff].
- VR-01: [NE].

**Downstream.** SB-46, SB-52, SB-62, SB-89, SB-94, SB-73, SB-74, SB-76 and
SB-98; 9 rows.

**Recommended disposition: A, accept together with SB-30 in the same
transition; the UE-18 count for `lex::proof_closure` is re-measured at Q1
and needs a bounded exception if it does not certify.** Rationale: never
fabricating a counterexample from an unattributed failure is the honest
reading of UE-17's verdict register.

## 5. SB-19 (source UE-41, integrated daf58844 in merge 13b1938e)

**Requirement.**
- #11 UE-41 (3a18116f): "Native field reads and aggregate construction check
  each operand against its destination field representation before emitting
  a tuple, array, variant or structure; unsupported signed integer
  representation changes are typed residue and cannot poison verification of
  compatible candidates" [V].
- Staging registers a narrower SB-19 statement (daf58844, model/ids.toml)
  [V].

**Change (integrated) [V: git show daf58844; lower.rs:4974-].**
- New `Fun::check_aggregate_fields(&self, ..)`.
- Its residue cause is `vec![t.as_ref(); actual.len()]` ("vec! of a repeated
  value").
- It calls `wrapper`, which is residue (`mir::Ty: RangeTo<usize>`), and
  `parse::split_path`, which is residue (`str::as_bytes`)
  [V: lowerm/frontier-sb19.toml].
- Test `native_aggregates_check_field_representations_sb_19` failed on the
  base (mistyped unpack, pack, variant, array and optional were admitted)
  [V: commit message].

**Alternatives.**
- A. A bounded exception naming this one function, under a new decision.
  D-1204-8 covers SB-57/63/68 only. Whether SB-19 falls within D-1204-10's
  three-function scope (reconciled to 491 by D-1204-16) is the owner's call
  and is not inferred here.
- B. A lifting rewrite. The `vec!` repeat is rewritable, but both callees
  are residue. Lifting needs `wrapper` and `split_path` rewritten to lift
  first [NE: feasibility]. Flattening is excluded (section 7).
- C. Revert SB-19 to a held branch before freeze. The silent mistyped
  candidates return.

**Semantic consequences.** A, or B if it succeeds, keeps the correctness
gain. C reintroduces mistyped native candidates that can poison batch
verification [V: statement].

**Frontier impact (measured, 97f220cb -> daf58844):**
- UE-18: 491 -> 492 (+1, `uorust::mir::lower::Fun<'_, '_>::check_aggregate_fields`).
- VR-01: lifted 466 -> 466; residue 948 -> 949 (+1); total unlifted
  1418 -> 1419 (+1).
- Other changes are kappa only (`Fun::read`, `Fun::rvalue`, still residue)
  [V: count.py].

The VR-01 +1 is not recorded in ledger section 8, which names UE-18 only.
It needs the same disposition.

**Downstream.** None recorded.

**Recommended disposition: A, one bounded exception entry each for UE-18 and
VR-01 (same function, "remove when certified/lifted"), with B attempted at
final qualification; reject C.** Rationale: one residue function is the
smallest cost of a soundness fix, and the exception mechanism already bounds
it by identity.

## 6. SB-22 (source UE-44): native loop state packets

**Requirement.** #11 UE-44 (3a18116f) [V]:

> Native loops with directly derived natural measures bundle multiple live
> values into one changing state argument, preserving invariant payloads in
> the termination context and the SDK-exact decrease obligation; the SDK still
> decides every decrease and overflow obligation

Lane LOWER's uncommitted attempt (`sb22-attempt.diff`, scratchpad) proposes
a narrower statement that excludes "carried, memory, backward or
invariant-guard state" [V: file]. It is on no branch [V: ref scan].

**Proposed change.**
- #11 3a18116f changes the accepted UE-17 expectation in
  `the_mir_path_translates_and_admits_on_verdicts_ue_17` (staging
  engine.rs:1713; main engine.rs:1558) [V]:
  - **before:** `"measure: (prim subtract (project iter item2) (project iter item1) : Nat)"`
  - **after:** `"measure: (prim subtract (project (project loopState item1) item2) (project (project loopState item1) item1) : Nat)"`
- Lane attempt [V: diff]:
  - `Loop.packet: Option<Ty>`; `goto` calls the helper with one tuple
    argument;
  - `decreases` takes the packet and keeps the measure applied to the
    recursive argument unreduced;
  - new test `native_loop_state_preserves_invariants_in_evidence_sb_22`
    (no `: Bool` fixed argument in the decrease evidence; a `loopState`
    parameter present).
- Whether the narrower lane port changes the line at engine.rs:1713 is
  stated by lane LOWER (ledger section 8). No build was run here, so this is
  not independently established [NE].

**Alternatives.**
- A. Accept the changed `measure:` text under D-1204-4-style evidence and
  owe the moved digests to SDK re-proof.
- B. Port only the narrower lane form, if it leaves the expectation intact
  [NE].
- C. Defer.

**Semantic consequences.**
- The new measure is the old cursor distance, read through the packed state
  (`iter` = `item1` of `loopState`). It is a representation change of the
  same measure [derived from the two strings].
- The SDK still decides every decrease and overflow obligation [V].
- Loop translation text changes, so fixture verdict digests move (ledger;
  on #11, 3a18116f replaces 9 of the 11 fixture digests [V]). The CLI
  "in 0 verifier runs" and exact-equality checks fail until re-proof.
- Whether any of the 5 lifted workspace MIR rows contains an affected loop
  is [NE].

**Frontier impact.** Not measured.
- No new function [V: diff].
- The modified functions `Fun::goto`, `Fun::helper` and `Fun::decreases`
  are residue on lowerm/frontier-base.toml, so the expected UE-18 delta is 0
  [derived].
- VR-01: [NE].

**Downstream.** None recorded.

**Recommended disposition: A, accept on the evidence that the new measure
is the same measure under state packing (an equivalence check across the
two expectations), with the re-proof bundled into Q1/Q15.** Rationale: the
obligation is unchanged and only its representation moves; the SDK remains
the decider.

## 7. #45 ownership reading (lane/e45b aa1e352b, ID UT-02)

**Requirement.**
- PR #45 description, head d0b3fca8: "**lift**: each register row records
  whether its body is embedded and closed, plus the ownership reading."
- Source commits 4eca3790 and 30bf9327 [V: scratchpad pr45.txt; git show].
- In scope under D-1204-3, "under the next collision-free UE ID" [V: ledger
  section 7].
- Lane statement UT-02 (aa1e352b, `model/ids.toml`), abridged: the module
  record carries one `[[holding]]` row per type its bodies hold;
  `project --embedding` states one `[[holding]]` row per struct or enum of
  the declared configurations, as owned, shared or interior-mutable; and
  "the holding rows change no row, count, total or queue of the lift" [V].

**Change [V: git show aa1e352b].**
- New `ownership.rs` (679 lines), plus embedding.rs, shard.rs, facts.rs,
  ingest.rs and project.rs.
- Tests: `the_frontier_states_how_each_type_is_held_ut_02`,
  `each_type_is_read_by_how_the_program_holds_it_ut_02`,
  `a_type_holds_what_its_fields_hold_and_a_crate_cell_is_no_cell_ut_02` and
  `a_record_states_how_the_bodies_of_its_modules_hold_each_type_ut_02`.
- Adapted to staging: only declared-configuration records are read (D45-6).

**Frontier impact (measured, e45b base -> head) [V: count.py].**

| Measure | Base | Head | Delta |
|---|---:|---:|---:|
| lifted | 475 | 480 | +5 |
| residue | 955 | 965 | +10 |
| foreign | 220 | 222 | +2 |
| effect | 251 | 252 | +1 |
| total unlifted | 1426 | 1439 | +13 |
| UE-18 uncertified | 495 | 495 | 0 (all new functions are outside `mir`/`lift`/`lex`) |

The 18 new rows split into 17 ownership functions and 1 other row:
- Lifted (5): `ownership::{word, alone, Holding::word, Holding::from_word}`
  and `project::type_keys`.
- Residue (9):
  - `ownership::{scan, resolve}` and `embedding::holdings` (nested loops);
  - `Held::merge` (`Ord::max`);
  - `chain_words` (closure);
  - `note` (`str::Split`);
  - `read` (`str::Lines`);
  - `render` (closure over `toml::Value`);
  - `render_chain` ("a translation the verifier has not decided yet", a MIR
    candidate pending SDK).
- Foreign (2): `ingest::source_fields` (syn) and `ownership::parse` (toml).
- Effect (1): `shard::holdings_of`.
- Other (1): `register::admit_closure` (residue), from the UE-42 admit hold
  764c1693, already integrated as 6965e24d. It belongs to Q5.

So the ownership reading alone is +9 residue and +12 unlifted. The
"+10 / +13" figure includes `admit_closure`. No lifted function regressed
[V].

**Alternatives.**
- A. A bounded VR-01 exception for all 12 unlifted rows.
- B. Rewrite until they lift. Candidates are the nested loops (split into
  helpers, not flattened), `merge` and `note`/`read` (iterator types). An
  SDK prove may lift `render_chain` [NE].
- C. Hybrid: rewrite the residue rows, then take a bounded exception only
  for rows shown to be irreducible. Likely the 2 foreign rows (syn, toml)
  and 1 effect row (Fs), following the D-1204-1 precedent.

**Semantic consequences.** The holding rows are additive frontier rows. The
statement and test assert that they change no lift row, count or queue
[V]. `frontier.toml` gains a new table, so readers must accept it.

**ID question, checked here.**
- The model grammar is two capital letters, a hyphen and exactly two digits:
  `crates/model/src/lib.rs:168-176` `id_is_well_formed`, enforced on load at
  lib.rs:99. The scaffold (`xtask/src/scaffold.rs:43`) and CM-02 test-name
  matching (`crates/conformance/src/meta.rs:162`) also accept only two
  digits [V].
- Each of UE-01..UE-99 is registered in `model/ids.toml` on at least one of
  the 260 local and remote refs [V: scan of every ref].
  - UE-46..UE-99 appear only on #11 heads (`origin/tool/source-span-context`,
    `pr/11`, `lane/d3-11-head`), in #11's source numbering.
    `id-allocation.md` preserves that reservation and maps it to SB-24..SB-77.
  - UE-34..UE-36 are on #11 and on `wip/agent3-e2-controls`, as different
    evaluator capabilities (ptr_mask, ptr_offset_from, vtable).
  - Staging lacks UE-34..36 and UE-46..99. main has UE-01..20, UE-30, UE-31
    and UE-38.
- UT-02 is registered only on lane/e45b, and UT-01 exists on staging [V].
- The claim is therefore **verified**: no UE ID is collision-free across
  branches. Any UE number would mean releasing a #11 or E2 reservation.

**Downstream.** None recorded among #11 rows.

**Recommended disposition: C (rewrite residue first, bounded VR-01
exception only for demonstrated-irreducible rows, expected 3, limit set from
the post-rewrite measurement) and confirm UT-02.** Rationale: this follows
the D-1204-1 standard, and UT-02 is the only collision-free ID the grammar
permits.

---

## 8. Summary

| # | Item | Blocks (transitive) | UE-18 | VR-01 | Recommendation |
|---|---|---:|---|---|---|
| 1 | SB-12 RcCellRef | 18 | not measured; static 0 [derived] | not measured | Accept on independent evidence; decide SB-13 with it |
| 2 | SB-47 views | 14 | not measured; static +4 [derived] | not measured | Accept; keep staging's exact-equality CLI assertion; SDK re-proof |
| 3 | SB-30 context digests | 10 | not measured; static +1; +3 until re-proof [derived] | not measured; lifted -5 until re-proof [derived] | One versioned digest transition, canonical serialization, bundled with SB-31/08/09 |
| 4 | SB-31 reachable closure | 9 | not measured; static +1 [derived] | not measured | Accept with SB-30; exception only if proof_closure does not certify |
| 5 | SB-19 aggregate check (integrated) | 0 | **491 -> 492, +1 [V]**; after B (5c88aa6a) raw +1 (`splits_at_top`, lifted, uncertified), projected 0 | **residue +1 -> resolved by B: 0 lifted lost [V]** | **Superseded: alternative B done (addendum A1); no exception requested** |
| 6 | SB-22 loop packets | 0 | not measured; static 0 [derived] | not measured | Accept on measure-equivalence evidence; SDK re-proof |
| 7 | #45 ownership (UT-02) | 0 | **495 -> 495, 0 [V]** | **residue +9, unlifted +12, lifted +5 (ownership only) [V]** | Rewrite first, then bounded exception for irreducible rows; confirm UT-02 |

Not established, and owed:
- No SB-12/22/30/31/47 register has been measured.
- Whether staging's verdict digest binds the Prelude.
- The lane-SB-22 effect on engine.rs:1713.
- The ledger's "503" counting method.
- Rewrite feasibility for the SB-19 callees and the ownership residue.

## Addendum (2026-12-04, after packet commit 6d3117b1)

### A1. SB-19 resolved by alternative B (no decision needed)
- Lane SB19 (dbf448e4, merged into staging as 5c88aa6a) rewrites
  `check_aggregate_fields`, `split_path` and `wrapper` in place, with
  identical behaviour, so that all three lift. It adds one lifted helper,
  `mir::parse::splits_at_top` [V: frontier-sb19-tip.toml].
- Equivalence: differential tests against the verbatim 09d64dd4
  implementations (more than 200,000 generated inputs), each run twice.
  Planted mutations make every test fail [V: lane report]. The existing
  SB-19 and path-split tests are unchanged and pass.
- Frontier: VR-01 0 lifted lost. Raw UE-18 +1 (`splits_at_top`, lifted
  and uncertified until Q4). Projected UE-18 after Q4: -2 net non-lifted
  [V: count.py versus lowerbm/frontier-tip.toml].
- Item 5 needs no exception. It remains in this packet only for record.

### A2. SB-42 breaks accepted test UE-17 (new semantic deviation, owner decision)
- Held SB-42 (lane/views-held 38956ddd) makes
  `the_mir_path_translates_and_admits_on_verdicts_ue_17` fail: "the trial
  projection lacks name: stdOptionOptionUnwrapOrU32" [V: lane VIEWS
  bisect; passes at 3981faf8, first fails at 38956ddd].
- Cause: SB-42's source-model import now admits `floor.unwrap_or(7)` in
  `walk::above` through a source model (`walkAboveSourceModel`). The test's
  expected declaration, lifted from std's own MIR, is therefore not
  produced.
- The #11 source fails the same way at 87f18c4b (UE-64) [V]. The port is
  faithful, and the conflict is between the source requirement and an
  accepted staging test.
- Alternatives:
  - A. Accept the changed expectation. The UE-17 test would assert the
    source-model reading. This is a test-expectation change, so it needs the
    owner.
  - B. Narrow SB-42 so it does not take precedence where a std MIR lift
    exists. This deviates from the source.
  - C. Keep SB-38/39/42 held. This blocks SB-55/59 (built on top) and the
    rows after them.
- Recommendation: A, decided together with the SOURCE UE-18 +12 item.
  PROVE2's lifting rewrites of those 12 functions are measuring. The
  source reading is the requirement, and std's own lift remains available
  wherever no source model applies.

### A3. Trait-dictionary prerequisite and SB-18 expectation (owner scoping)
- SB-44 (UE-66) needs #11's pre-UE trait-dictionary source lift (d4f33b31
  = c6279af8 + 0e8700ae, plus parts of fbccaa65), which has no reconcile row.
  It is ported as an uncommitted diff (15 files, +1886/-36), saved as
  `viewsm/sb44-wip.diff`.
- With dictionaries, `renamed_types::holder::hold_generic<T: Read>` lifts,
  so the accepted SB-18 assertion
  `!generic.starts_with("[[lifted]]")` fails. The #11 source test (UE-40,
  e7d21759) expects it lifted. The second assertion (no `Payload`
  rebinding) is unaffected [V: lane VIEWS].
- Owed to the final generate: thermostat fixture frontier (2 lines) and
  manifest digest.
- Alternatives:
  - A. Scope the dictionary prerequisite in as an SB-44 sub-item and flip
    the one SB-18 assertion to the source's expectation.
  - B. Leave SB-44/45 (and anything after them) unimplemented.
- Recommendation: A. The flip aligns staging with the #11 source
  expectation. The no-rebinding guarantee is kept.
- Blocks: SB-44, SB-45 and the rows that build on them.

### A4. Classification correction
SB-90, SB-91, SB-92, SB-97 and SC-08 depend on the pinned compiler-library
and std-declaration captures (SB-83/84/85/95, externally blocked). Some of
them also depend on SB-43 or SB-99 [V: lane LINK2, `git log -S` on the
source]. They move from "prerequisite not built" to "externally blocked
(via an external row)".

### A5. SOURCE foundation UE-18 growth after the lifting attempt (owner decision)
- PROVE2's lane/views-lift 5e0f4bf7, on views-held 38956ddd, lifts
  `mir::source::value_interface` and `callable_environment` and adds the
  lifted helper `interface_parts`. Measured against the 38956ddd tip:
  lifted +3, residue -2, no lifted function lost [V: vlm/frontier-tip.toml].
- Ten functions stay irreducible without changing code outside the
  rows. The measured refusal reasons:

  | Function | Row | Refusal |
  |---|---|---|
  | `stdlib::apply_in` | SB-38 | shared `Defaults` `dyn Fn` type |
  | `stdlib::apply_with_types` | SB-38 | shared `Defaults` `dyn Fn` type |
  | `Fun::function_item` | SB-39 | `&mut self` of Fun |
  | `shared_borrow_item` | SB-39 | `str::split_once` |
  | `lift::lift_candidates` | SB-42 | nested-loop fixpoint driver |
  | `lift::lift_models` | SB-42 | calls `lift_candidates` |
  | `Fun::model_callables` | SB-42 | `&mut self` of Fun |
  | `mir::source::apply` | SB-42 | `fmt::rt::Argument`, syn |
  | `mir::source::inherent` | SB-42 | `proc_macro2::Ident` |
  | `mir::source::source_type` | SB-42 | `str::replace`, syn |
- Rejected without an owner decision: folding `apply_in` into the existing
  residue `stdlib::apply`. It would reduce the count by repositioning, which
  the standing constraints exclude.
- Alternatives:
  - A. A bounded UE-18 exception naming exactly these ten functions, removed
    individually once certified or lifted.
  - B. Wider refactors of the shared `Defaults` signature and of Fun's
    `&mut self` threading. These are outside the rows' scope and would be
    discretionary.
  - C. Keep SB-38/39/42 held. This also holds SB-55 and SB-59.
- Projected effect if A is granted: UE-18 after Q4 stays below 491.
  Staging's non-lifted translator count is 470 to 493 before these ten,
  depending on which register is used [V: frontier-m2/sb19-tip].
- Recommendation: A, together with A2. 5e0f4bf7 is integrated with the
  stack when the decision is made.

### A6. SB-25 held at +1 residue; SB-26 needs an uninventoried prerequisite
- SB-25 (lane/lower2-held ec68bd7d, tree identical to c448d179) is built
  and its targeted gates are green. Measured base 782d5adb against the
  tip: translator rows 679 -> 680, non-lifted 476 -> 477. The added
  residue is `lift::Types::float` (refused at `std::mem::size_of`; it also
  calls residue `Format::from_core`). No lifted function is lost
  [V: lower2m/frontier-{base,tip}.toml].
  - Alternatives: A. a one-function bounded UE-18 exception; B. a lifting
    rewrite, blocked while `Format::from_core` is residue; C. keep it held.
  - Recommendation: A. SB-80 builds on SB-25.
- SB-26 (UE-48) needs #11 29de5756, "Thread &mut receivers and parameters
  as state" (+1132 lines in lift.rs). It has no reconcile row and is not on
  staging. Staging threads only a single `&mut` parameter, and only in
  functions that return nothing, so the case SB-26 fixes cannot arise.
  - Owner action: decide whether to inventory 29de5756 as its own row.
  - Porting it later also changes one lift.rs unit-test expectation from
    residue to lifted, which needs the owner.
