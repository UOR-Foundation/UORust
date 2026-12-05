# integration/accel-1: implementation status and deferred qualification ledger

Owner policy (2026-12-03):
- Complete the cumulative implementation first.
- Then qualify it and deliver it as one consolidated batch.
- Mandatory final acceptance stays intact.

Rules during implementation:
- No new hosted CI dispatches.
- No individual admission PRs.
- No repeated full-SDK acceptance for incremental changes.
- Targeted local regression tests only.

This file separates two things that must not be confused:

- **Implementation complete**: every requirement in scope is implemented on
  `integration/accel-1`, or is recorded as externally blocked or awaiting an
  owner decision. Each implementation has focused local tests that pass on
  the host.
- **Qualification complete**: every obligation in section 3 is discharged at
  the frozen candidate, with the evidence recorded.

A staging commit discharges no qualification obligation. Host-only results
are labelled as such. Nothing here claims an SDK, hosted or Windows result
that was not run.

## 1. Criteria for declaring implementation complete

1. #11: every one of the 115 post-baseline rows (source UE-21..UE-135,
   mapped to SB-01..SB-99 and SC-01..SC-16 in `id-allocation.md`) is
   classified in `reconcile-11.md`. Each row that is missing or partial and
   unambiguous is implemented and registered under its reserved ID. The rest
   are recorded as blocked (named upstream), superseded (with reason) or
   awaiting an owner decision.
2. #45: every remaining requirement is classified in `reconcile-45.md` and
   handled the same way.
3. Translator lanes:
   - Lane I has landed or recorded its adapter-family work.
   - No lane leaves a lifted row unlifted (UE-16, VR-01).
   - No lane raises the UE-18 translator-scope count. Host count: 500 =
     499 + `lift::refused`, which awaits its SDK re-proof.
4. Host checks are green at the candidate:
   - `cargo test -p uorust --lib`, twice;
   - `repo-conformance`;
   - clippy `-D warnings`;
   - `cargo fmt --check`;
   - `xtask validate` up to `audit-bootstrap`, which needs the SDK.

   The only failures allowed are the known stale-generated-output failures
   listed in section 4.
5. Reconcile the finite implementation and owner/provider dependencies in
   #68, including C47; an unresolved required implementation is a blocker,
   not implementation complete. Then freeze the source candidate at an exact
   SHA, and section 2 starts.

## 2. Final acceptance sequence (revision-bound)

Freeze the complete source candidate S0 and record main B, the source tree,
SDK digest, toolchain and authority identities. Reconcile main before
qualification. Use the pinned SDK and flock-serialized local runs. Generated
and certified commits are candidate changes, not permission to reuse stale
receipts; record each successor and its tree. No hosted dispatch before
implementation freeze and owner go-ahead.

1. Run canonical `just generate` at S0. Commit only generator-owned output
   and bind successor S1. Record Q1, Q15-Q17 and Q20 evidence; recheck if later
   generation changes the outputs. Never manually edit derived evidence.
2. Run the applicable local SDK checks on S1, including full `just vv`,
   per-function admission and strict ratchet against B. An unresolved
   proof/export dependency is not a passing result. Record the exact
   lifted/residue/unlifted comparisons for VR-01 (each independent), UE-18,
   and Q19. Stop on unauthorized regressions. No source repositioning or
   exception inferred from a changed source identity.
3. Run `just certified-plan`; record roots, shards, carried, refused and
   diagnose counts. If export is needed, dispatch only the authorized
   frozen candidate, reconcile actual generated/certified successors,
   and rebind their identities. Q4/Q6 remain pending until verified.
4. Seal final candidate F only after all source, generated and certified
   changes are incorporated. Run full pinned-SDK `just vv`, UE-16, UE-18,
   VR-01, applicable certified differential/fixpoint gates on both
   architectures, and any required regeneration consistency checks against
   the bound final candidate and current base. Do not treat an earlier
   revision's green result as final. If F or B changes, rebind and execute
   the invalidated acceptance obligations. Discharge Q2-Q6, Q17 and Q19
   only with their evidence; any exception must have explicit recorded
   authority and scope.
5. Dedicated native Windows Q11 moves to post-main qualification per the
   owner direction below. Keep #85 open; qualify the actual resulting main
   revision before release or a Windows support claim. Keep installer and
   release-artifact acceptance distinct from native source qualification.
   Record this timing exception in the admission PR; all other gates remain.
6. One admission PR from integration/accel-1 into main for the sealed F.
   Complete mandatory prospective-merge pr-ratchet, acceptance, crates
   dry run, devcontainer replay, browser checks, bootstrap and applicable
   release dry run. Record Codex review and approval by either eligible
   accountable owner under GOVERNANCE.md, plus applicable provider rules.
   No second independent owner approval assumed; no bypass authorized.
7. Before merging, verify all required pre-admission gates, exact head/base
   and scoped owner decisions. Retain post-main ARM and Pages verification,
   #22 hosted-positive/moving-main evidence and #83 regression as Q9,
   Q10 and Q14, not as already discharged obligations.
8. Complete actual authorized release and distribution acceptance and
   C47 provider delivery under Q21/Q22 and the #68 ledger. Reconcile
   C51/C84 upstream dependencies and C96 advisory design without silently
   weakening gates. Backlog closure requires actual evidence, not a
   successful dry run or administrative transfer.

## 3. Deferred qualification obligations

| # | Obligation | Where | Status |
|---|---|---|---|
| Q1 | Full `just generate` at the frozen head | SDK | DEFERRED; last clean at e40a1c9b |
| Q2 | Full `just vv` at the frozen head | SDK | DEFERRED; at e40a1c9b only UE-18 failed |
| Q3 | UE-18 count of uncertified translator rows is at most main's 499 (CI=1, base main) | host, then SDK | Host: 500 = 499 + `lift::refused` pending re-proof; confirm at Q1/Q2 |
| Q4 | Hosted certified export, land packages, re-run UE-18 | hosted | DEFERRED; plan at e40a1c9b: 200 roots, 25 shards, 2 refused, 6 to diagnose |
| Q5 | VR-01 workspace frontier vs main | SDK register | OPEN: host at 0ac05d4e has 1413 unlifted vs main's 1184 (+229); owner exception only if irreducible; none authorized |
| Q6 | certified-gate, amd64 and arm64 | hosted | DEFERRED, after Q4 |
| Q7 | Admission PR checks | hosted | DEFERRED |
| Q8 | Codex review; approval by either eligible accountable owner, applicable provider rules | GitHub | DEFERRED |
| Q9 | ARM bootstrap after main; live Pages (Pages corrections preserved) | hosted/live | DEFERRED |
| Q10 | #22 CI-06 hosted-positive and moving-main terminal evidence; owner native ledger fixture | hosted/owner | DEFERRED; local suite 10/10 x2 |
| Q11 | #85 native Windows UE-29, UE-32, UE-33 | Windows | DEFERRED POST-MAIN by owner; NOT_RUN, before release or Windows support claim |
| Q12 | #84 Lean pin | upstream | BLOCKED: PrismPM #688 is open and unmerged |
| Q13 | Clearance batch and C50 release behaviour, Windows archive | hosted dry run | DEFERRED; local release suites pass; not actual publication |
| Q14 | #83 buzz regression on the final main | SDK | DEFERRED; #83 is closed |
| Q15 | SDK `uorust prove` verdicts for new MIR-path lowerings (R2 literal constants, R3, lane I) | SDK | DEFERRED to Q1 |
| Q16 | UE-28 export currency if model or foreign sources change | SDK | VERIFY at Q1 |
| Q17 | Library route: fixture library generate; `lift::refused` re-proof; vv library step | SDK | DEFERRED to Q1/Q2 |
| Q18 | #11 ID reconciliation through SB/SC | staging | Equivalence sign-off accepted 2026-12-04; SB-22 hold and SB-01 test-count reconciliation outstanding; see `reconcile-11.md` |
| Q19 | UE-16 admission of two residue rows whose details embed closure line numbers (embedding_keys, words) | SDK | OPEN; the remedy is an owner UE-16 design decision, not code repositioning (196c2ca3 not merged) |
| Q20 | `just self-model-write` for `app/src/Guide.lex.tex`, `Quality.lex.tex`, `System.lex.tex` | SDK | DEFERRED to Q1 |
| Q21 | C47 provider authentication, attempt-specific artifact custody, replay protection, PR-only App authority and all nine writer paths; actual protected delivery/readback | provider / owner | OPEN; CI-08 and proposed CI-09 local components are not live delivery |
| Q22 | #68 remaining owner settings, C48/C49/C50/C58 actual release and installation, C51/C84 upstream and C96 approved disposition | provider / SDK / owner | OPEN; use the exact #68 acceptance ledger, no dry-run substitution |

## 4. Known host failures until Q1

These are expected and caused by stale generated outputs or missing SDK
tools. They are not implementation defects:

- `no_lifted_kappa_turns_unlifted_ue_16`: stale committed `frontier.toml`.
  It passes against the measured register.
- The fixture staleness tests: `ue_01` and the CLI check.
- `ue_17` and `the_cli_refuses_a_bundle...`: they need lexlean.
- `xtask validate` `audit-bootstrap`: needs the SDK.

## 5. Native Windows qualification procedure (#85, Q11)

Host evidence so far:
- `cargo check` and `clippy -D warnings` pass for
  `x86_64-pc-windows-msvc` on Linux.
- Native execution is NOT_RUN.

Procedure, on the exact resulting main SHA (or a later explicitly rebound release candidate), on `windows-2025` or an equivalent Windows host:

1. Check out the exact 40-hex SHA, without persisted credentials. Confirm
   `git rev-parse HEAD`, then record `rustc -vV`, `cargo -V` and the OS
   version.
2. `cargo build --locked -p uorust`.
3. `cargo clippy --locked --workspace --all-targets -- -D warnings`.
4. `cargo test --locked -p uorust --lib -- --test-threads=1 ue_29 ue_32`.
   This covers the directory links, refusal atomicity and the seeded
   register.
5. `cargo test --locked -p uorust --lib -- --test-threads=1 ue_33`. This
   covers path normalization for verbatim and cross-drive paths and
   membership.
6. Keep the logs and identities as evidence.

If hosted, this needs a `workflow_dispatch` workflow on main. It is a CI
change requiring explicit owner authorization. The draft has:
- a read-only token;
- no secrets, publishing or cache writes;
- only the steps above.

It is not committed and has not been dispatched. Running the same commands
on any Windows machine is equivalent evidence.

## 6. Upstream dependencies (read-only monitoring)

| Upstream | State (checked 2026-12-03 ~21:35Z) | Effect |
|---|---|---|
| PrismPM #688 (feature and journey lists read as balanced appends) | open, unmerged; head 7adea827 (2026-11-15), unchanged | Blocks Q12 (#84). The SDK already carries it as patch row `prismpm-feature-journey-appended-lists`. Implementation does not depend on it. |
| LexLean #661 (release 0.5.0) | open; head f4587c93 (2026-12-03 12:03Z, merged release/v0.4 at #664's landing) | Release prerequisite for a bindable SDK. No staging change depends on it. |

## 7. Recorded owner decisions (do not re-request)

- D45-4A library route: approved (PR #45 comment 7366707657); implemented
  as UE-43.
- C48 release ancestry and tag-object binding: incorporated by source
  identity. `fix/release-main-ancestry` is not merged separately.
- Lane T helper consolidation: retained pending a behavioural-equivalence
  and maintainability review. It is reported as structural, not as lifting.
- No broad flattening, source repositioning or classification changes to
  reduce measured counts.
- Semantic contract changes are presented for approval before
  implementation.
- CI-08 allocation: confirmed at 266ca18c.

- Owner implementation-hold decisions, 2026-12-04 (session directive from the
  accountable owner to the integration orchestrator; recorded here verbatim
  in substance):
  - D-1204-1 VR-01: rewrite the two SB-05 helpers so they lift; the four
    SB-02 rows may be narrowly bounded exceptions only after irreducibility
    is demonstrated (inventory decision VR-01-SB-02, limit 4).
  - D-1204-2 D45-3: option A, at most three additional effect rows, with
    deep-call-chain safety and preserved semantics demonstrated (VR-01-D45-3,
    limit 3).
  - D-1204-3 #45 ownership reading: in scope, under the next collision-free
    UE ID; `admit` refuses reopening a previously closed kappa unless an
    explicitly authorized semantic transition permits it.
  - D-1204-4 SB-79 and SB-18: corrected test expectations accepted where
    independent semantic evidence establishes their correctness.
  - D-1204-5 SB-08 and SB-09: implementation and actual SDK re-proof
    authorized; existing valid proof identities preserved wherever
    applicable. Conflict resolution (orchestrator, applying "preserve
    existing valid proof identities"): SB-24's retention of historical
    verdicts across compiler-input selections (already integrated) wins;
    SB-09 is ported without 65bbc3bb's dropping of non-live verdicts. Only
    translations that actually collide are renamed (SB-08); unaffected
    definition names and digests stay stable.
  - D-1204-6 SB-40: the duplicate delivery-policy authority is retired.
    Qortara Logic defines repository governance; UORust consumes it. Existing
    CI rows enforce product evidence, not parallel governance. Any unique
    necessary governance capability belongs upstream in Qortara Logic.
  - D-1204-7 Windows: a dispatch-only native Windows qualification workflow
    is authorized for the exact frozen candidate; no release or publication
    authority (branch ci/windows-native-85).
  - D-1204-8 UE-18: option A, narrowly bounded to the 17 additional
    uncertified translator functions introduced by SB-57, SB-63 and SB-68
    (inventory decision UE-18-A, limit 17, model/ratchet-exceptions.toml):
    each function recorded with identity, source, purpose and certification
    blocker; necessity demonstrated; no loss of previously certified
    functions; SC-04 measured independently before any further request;
    strict enforcement outside the inventory; certification re-attempted at
    the final SDK qualification and certified functions removed from the
    inventory; the ratchet is not redefined as 516 and unrestricted growth
    is not authorized.
- Owner decisions, second batch (2026-12-04):
  - D-1204-9 SC-03 and SB-88: integrate after confirming the combined UE-18
    measurement remains within the applicable ratchet and no previously
    lifted function regresses.
  - D-1204-10 Conditional: if the ratchet has formally tightened to 495, a
    separate bounded exception of at most three net additional uncertified
    functions, with exact function identities and independently verified
    removals; D-1204-8 is not expanded. (Orchestrator note: the UE-18 base
    is the base revision's committed frontier.toml; main f4332bf0's
    committed register counts 491, see section 8.)
  - D-1204-11 SB-73: a stored SDK refusal must not authorize a change to the
    original function's semantic contract. An alternate internal translation
    name or representation is permitted only with explicit identity
    binding, verified conversion to the original signature, behavioral
    equivalence and no proof reuse across incompatible identities.
  - D-1204-12 Priority: SB-46 and SB-64 (they unblock SB-73, SB-74, SB-76,
    SB-98); LOWER-B's capacity is reallocated to independent prerequisites
    or C47 integration.
  - D-1204-13 Continue incremental integration toward the consolidated
    staging candidate; all mandatory qualification and GitHub Pages
    acceptance requirements are preserved.
- Owner decisions, third batch (2026-12-04):
  - D-1204-14 SB-05: the ASCII-only rewrite (b4096507) is not admitted.
    Existing Unicode semantics are preserved; a lift-compatible equivalent is
    investigated. ASCII-only only with evidence that the authoritative
    language contract already requires it, plus explicit boundary tests.
  - D-1204-15 SC-13: native projection conditionally authorized, provided
    registry dependency semantics, type identity, provenance and proof
    obligations remain intact; equivalence shown with focused positive and
    negative controls.
  - D-1204-16 D-1204-10 is reconciled against the actual baseline 491, keeping
    its original scope and limits; actual and counterfactual measurements are
    reported separately.
  - D-1204-17 One consolidated decision packet for SB-12, SB-47, SB-30, SB-31,
    SB-22, SB-19 and the #45 ownership reading (owner-decision-packet-1204.md),
    without stopping unrelated work.
  - D-1204-18 RESID is reconciled against the integrated LINK foundation after
    HOLD-A and the combined measurement; no automatic exception for its ten
    new translator functions.
  - D-1204-19 Priority SB-23 -> SB-38 -> SB-42; newly buildable rows are spread
    across lanes. Inventory updated per integration batch. C47 credential
    isolation and writer binding preserved; offline suites do not establish
    live provider authority. No premature full-SDK or hosted qualification.

## 8. Owner decisions open

- The Q19 detail format (UE-16 own-path clause itself is reconciled into
  UE-16 at integration).
- #11 PROVE rows awaiting a decision (lane PROVE, 2026-12-04): SB-30 (binding
  the shared context into the digest changes every committed verdict digest;
  shared-context SDK error aborting a campaign), SB-31 (an unattributed single
  failure becoming a campaign error; new translator tokenizer under UE-18),
  SB-46, SB-52, SB-62, SB-89, SB-94 (dependent on SB-09/30/31).
- Removal of the unused `prismpm-native-library-facets` patch row.
- Field erasure of Cell/RefCell (lane S proposal): +2 lifts; deferral
  recommended; would need a new ID.
- Q5: a VR-01 exception, only if the final residual is irreducible.
- SB-19 (lane LOWER, merged daf58844 in 13b1938e): adds translator
  function `mir::lower::Fun::check_aggregate_fields`, which is residue on the
  host register ("vec! of a repeated value") and calls the residue helpers
  `wrapper` and `split_path`; UE-18 491 -> 492 against 97f220cb. Not covered
  by D-1204-8 (SB-57/63/68 only). Needs one of: a lifting rewrite (blocked
  while its callees are residue), a bounded exception, or reverting SB-19 to
  a held branch before freeze. Flattening it into its caller is excluded.
- SB-22 (lane LOWER): porting rewrites existing native loop translations,
  changing the registered UE-17 `measure:` expectation in
  `the_mir_path_translates_and_admits_on_verdicts_ue_17` and moving committed
  verdict digests (fixture and host) until an SDK re-proof. Accept under
  D-1204-4-style independent evidence, or defer.
- SB-47 (lane LOWER): changes the `tests/cli.rs` UE-17 assertion; also
  blocked on SOURCE 4391afe6.
- SB-12 (lane REG): RcCellRef replacing an accepted expectation.
- SC-03 and SB-88 (lane LOWER-B, held on lane/lowerb-held aff9e045,
  96496c4a): green, but add residue translator functions, UE-18 +1 (SC-03,
  net of two removed residue rows) and +2 (SB-88); register a3b6b0d6 495 ->
  held tip 498. Not covered by D-1204-8. Held pending a lifting rewrite or a
  bounded exception decision.
- SB-73: decided (D-1204-11).
- SOURCE foundation UE-18 (lane VIEWS, held on lane/views-held 38956ddd):
  SB-38 +2 (`mir::stdlib::apply_in`, `apply_with_types`), SB-39 +2
  (`lower::Fun::function_item`, `lower::shared_borrow_item`), SB-42 +8
  (`lift::lift_candidates`, `lift::lift_models`, `lower::Fun::model_callables`,
  `mir::source::{apply, callable_environment, inherent, source_type,
  value_interface}`); base fadc1e5c 498 -> 510, all residue, no lifted row
  lost. Every SOURCE row behind SB-42 inherits this hold. Lifting rewrite or
  bounded exception?
- Inventory gap: SB-45 (UE-67), and through it SB-47, SB-64 and SB-73/74/76/98,
  needs #11's pre-UE trait-dictionary source lift (c6279af8, 0e8700ae,
  fbccaa65, d4f33b31; over 2,600 lines; `Ty::Param`, `lift::Generic`,
  `Candidate.generic`, `Callee.generic`) that has no reconcile-11 row and is
  absent from staging. Scope it as a prerequisite of SB-45 (no new ID), or
  defer SB-45 and its dependants?
- SB-43 blocking hunk: 4391afe6 turns `Rc<RefCell<u32>>` from an expected error
  into `Prelude::RcCellRef`, changing the accepted
  `readonly_owner_paths_and_registered_contents_stay_scoped_sb_35`
  expectation; part of the SB-12 decision.
- VR-01 coverage for SB-57/63/68 (integrated e072eb73 under D-1204-8, which is
  UE-18 only): +21 unlifted rows (residue +18, effect +3; base 7dd8a0a5 1426
  -> 1447), 14 translator functions plus names::Resolver::{calculate_sysroot_
  visibility, compiler_definition_type_identity, compiler_type_identity,
  identity_type, source_type_identity}, names::TypeIdentity::matches,
  project::compiler_method. No VR-01 decision covers them; pr_ratchet frontier
  refuses them until one does. Joins the Q5 VR-01 residual with REG's +6,
  SB-19 +1 and admit_closure +1.
- SC-04 (held, lane/hold-a-sc04-held e2c2fa93): UE-18 +0; VR-01 +1 effect row
  `ingest::path_module_functions`, uncovered.
- SB-46 depends on SB-31 (`lex::proof_closure`) and SB-30's digest binding;
  SB-09 held (`mir::prove::proof_batches` residue; lifting rewrite in lane
  PROVE2; re-plan-instead-of-halving is a semantic deviation for review).
- SB-05 lifting rewrite (lane HOLD-B, held b4096507): `expression_calls` cannot
  lift while treating any Unicode letter or digit as a name character (no
  Unicode table model, lift.rs:6046). The rewrite treats only ASCII letters,
  digits, `_` and `:` as name characters; equivalent on 20,000 generated texts
  and 3,000 declaration sets except a non-ASCII letter or digit directly after
  a name. Expected VR-01 residue -2, lifted +14 (probe; workspace measurement
  not completed). Decided D-1204-14: not admitted; Unicode-preserving
  investigation in lane HOLD-B.
- #45 ownership reading (lane E45, lane/e45b aa1e352b, built, held): the
  ownership reading adds 17 functions (5 lifted, 9 residue, 2 foreign, 1
  effect), a VR-01 breach; UE-18 unchanged (503 -> 503 on the lane base).
  The UE-42 admit hold already integrated in staging (6965e24d) adds one
  residue row, `register::admit_closure`, which joins the Q5 VR-01 residual.
  Question: a bounded VR-01 exception for these rows (at most +10 residue,
  +13 unlifted), or rewriting until they lift?
- #45 ownership reading ID: no two-digit UE ID is free on every branch (UE-01
  to UE-99 are each registered somewhere, including #11's source IDs before
  remapping). The lane used UT-02, free in the model and on every branch
  (UT-01 exists). Confirm UT-02, or name a UE ID to free.
- SB-12 now gates the SB-64 critical path: SB-43 needs UE-34/35 (SB-12 and
  SB-13); lane VIEWS builds up to that point.

### Decision batch D-1204-20..31 (owner, after checkpoint 3 d618155f)

| ID | Decision (owner wording condensed) |
|---|---|
| D-1204-20 | SB-12 accepted: shared-cell reference carriers. Allocation identity is preserved; unsupported content access, mutation, allocation and native export are refused. |
| D-1204-21 | SB-13 implementation accepted. SDK formatting and verification are deferred to consolidated qualification. SB-17 is treated the same where implementation equivalence is established. |
| D-1204-22 | SB-38/39/42 and the A2 source-model expectation change (UE-17) accepted. Behavioural equivalence must be established, and the std MIR fallback is preserved where no source model applies. |
| D-1204-23 | A5 UE-18 exception inventory: exactly the ten named functions. No transferable allowance and no additional functions. Entries are removed when no longer necessary. |
| D-1204-24 | SB-47 compiler structure views accepted. Staging's exact-equality CLI assertion is preserved. |
| D-1204-25 | SB-30 and SB-31 accepted as one versioned proof-digest transition. Serialization is canonical, historical evidence is retained, and incompatible verdicts may not be reused. SDK re-proof is bundled with SB-08/09 at final qualification. Unattributed verifier failures must not fabricate function-level refusals. |
| D-1204-26 | The trait-dictionary infrastructure is a required SB-44/45 prerequisite. The corrected SB-18 lifting expectation is accepted, and its no-rebinding guarantee is preserved. |
| D-1204-27 | The six irreducible RESID functions are authorized as an exact named inventory, subject to demonstrated necessity and separately applicable ratchet enforcement. The solve_domain structural rewrite is accepted with differential equivalence; no production behaviour may exist solely to satisfy a test. |
| D-1204-28 | #11 29de5756 (multi-parameter mutable-state threading) is a tracked SB-26 prerequisite. The 115-row denominator is unchanged, and prerequisite additions are tracked separately (P-1: trait dictionaries; P-2: 29de5756). |
| D-1204-29 | SB-22 packed-state termination measure accepted, only with semantic equivalence and unchanged proof obligations. |
| D-1204-30 | UT-02 confirmed for the #45 ownership reading. Lifting rewrites are preferred. Narrow exceptions are permitted for the two demonstrated foreign functions and one filesystem effect, subject to exact measurement. |
| D-1204-31 | SB-36 stays held until the mir::int::helper proof is restored or an equivalent replacement is proved. No regression waiver. |

Execution constraints: capacity is limited. Integrate in consolidated batches,
prioritize dependency-unlocking rows, use lower-cost models for direct ports,
avoid repeated measurements and suites, and move SDK-dependent acceptance and
re-proof to the qualification backlog. The VR-01 workspace gap is not waived
and is reconciled at qualification.

### Batch 4 integration (D-1204-22/23/27)
- 830b69e4, 5cd8117c: SB-38/39/42/55/59. Commit c35ee878 adds the UE-18-SRC
  inventory (10 entries).
- a0b9c116: SC-04/05/06/09/10/11/15/16 with the resid-lift rewrites.
  Commit 838c4f57 adds the UE-18-RESID inventory (6 entries).
- UE-17 fixture consequence of A2 (qualification item Q-A2):
  - `walk::above` now translates through `walkAboveSourceModel`.
  - Its committed fixture verdict is keyed to the old digest, so the test
    asserts it residue: "verifier has not decided yet".
  - At SDK regeneration the verdict must be re-proved and the test's
    must-lift entry for `walk::above` restored. This is not a waiver.
- VR-01 open item: SC-04 adds the effect row `ingest::path_module_items`.
  No entry was made; no owner decision names it. It is reconciled with the
  VR-01 gap at qualification.
- Held: SB-25 + SB-80. The combined measurement shows lifted
  `mir::int::helper` going to residue (verdict pending); SB-80 edits
  `mir/int.rs`. D-1204-31 applies.
- Not established: whether `the_prover_keeps_a_decided_register_ue_17`
  fails before the merge (lexlean is not installed here).

### Q18 owner decision (2026-12-04)

Owner decision, 2026-12-04 (Q18): Authorize Q18 equivalence acceptance for SB-01 → UE-21, SB-06 → UE-44, and SB-07 → UE-45. For SB-01, accept the existing explicit column non-behavior declaration policy, retaining the documented reason, movement records, line-movement refusal and lifting identity safeguards. Reconcile the historical test-count discrepancy during consolidated qualification. Preserve all mandatory regression, SDK, frontier, conformance and independent review obligations. Do not duplicate the equivalent requirements in the SB/SC registry. Retain the historical denominator of 115 and preserve SB-40's authorized retirement.

Coverage at this checkpoint: 110 unique registered SB/SC requirements, 3 accepted equivalents, 1 held implementation, 1 retired; 115 historical total. Source coverage by registration/equivalence: 113/115. Integrated historical baseline 51/115 unchanged. Do not count this decision as a passed executable gate. The isolated SB-22 branch is not admitted. Reconcile the historical 17 vs 16 located tests on the frozen candidate; preserve all applicable Q1–Q22 obligations.

### SB-40 owner clarification (2026-12-04)

Owner clarification (2026-12-04): Qortara Logic defines repository governance. UORust consumes Qortara Logic's governed-work routing, repository policy and lifecycle gates; it does not define a competing delivery-governance engine. The repository's accountable owner register, authorized decisions, host enforcement and project-specific CI/SDK/conformance obligations remain binding. CI-06/CI-08/CI-09/VR-01 are product evidence and enforcement contracts, not a second governance authority. SB-40 stays retired; no replacement delivery-policy engine or duplicate registry row is authorized. Any unique necessary governance capability belongs upstream in Qortara Logic through the authorized policy process, not in a parallel UORust authority. This clarification records the owner direction; it does not amend root GOVERNANCE.md, bypass its accountable-owner amendment rules, change Qortara runtime policy, or attest that host checks ran.

### Q11 sequencing clarification (2026-12-04)

Owner direction (2026-12-04): dedicated native Windows Q11 qualification is not a condition of merging the consolidated candidate into main; execute it after main admission. This changes timing only. Keep #85 open until exact native Windows evidence passes; qualify the resulting main revision before release or a Windows support claim, and remedy failures through the normal governed PR process. All ordinary mandatory CI, SDK, ratchet, independent review and accountable-owner approval requirements remain in force. Record this scoped sequencing exception in the admission PR under GOVERNANCE.md; no merge, release, workflow dispatch or branch-protection bypass follows from this entry.
