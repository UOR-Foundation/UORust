# Final source reconciliation and qualification preparation

Status: Q18 equivalence mappings accepted by owner; implementation freeze and qualification remain outstanding. The source observations below are static.

## Exact identities

- Source candidate: `1816a778529ff055816d8831abff618d0a873a84`, tree `6b55b5ef7ed3e02b49aeb269ee4f84248c9cde22`.
- Staging: `ce94310203642d2c61267ab0002bd4d0ad925c26`; candidate ahead 113, behind 0, 43 changed paths as returned by GitHub compare.
- Main: `f4332bf073b45ec8c9fda44ca98deff353cdb37f`.
- Historical #11 source: `e7d21759a6836473861189fe51fd1212460fdcb3`.
- SDK lock Git blob: `532d890ca21eae1466df2b15bb77bb67ef978cb9` (blob identity, not a runtime SDK attestation).
- Rust toolchain: 1.97.1.
- Existing authority: docs/plans/reconcile-11.md and docs/plans/accel-1-qualification-ledger.md. This packet supplements them; no gate changes.

## Q18 equivalence evidence

| Reservation | Existing row | Fresh evidence | Disposition |
|---|---|---|---|
| SB-01 / source UE-21 | UE-21 | All 16 located historical named figures.rs tests have a matching name among 30 current tests. 13 bodies textually identical; three adapted as below. Candidate and staging figures.rs share blob 42e49c51503dd9ad1c02f370bbff2b93c68dcdad. | Owner accepted equivalence; qualification pending |
| SB-06 / source UE-26 | UE-44 | Inert literal and raw-string resources, malformed probe and genuine tracked reader controls identical after ID and temp-path rename. | Owner accepted equivalence; qualification pending |
| SB-07 / source UE-27 | UE-45 | One::empty(true), Two::empty(false), and Other::empty refusal retained; adds unqualified empty refusal, library-root owner and reader-local shared crate-name controls. | Owner accepted equivalence; qualification pending |
| SB-40 / source UE-62 | D-1204-6 | Qortara Logic defines repository governance; existing CI-06/CI-08/CI-09/VR-01 enforce project evidence; no duplicate delivery policy. | Retired, do not reuse |

SB-01 detail: the three changed bodies are figures_a_rewrite_names_the_figure_and_a_second_changes_nothing_ue_21, figures_what_cannot_be_placed_is_refused_with_its_reason_ue_21 and figures_tracked_every_reading_the_source_shows_is_refused_ue_21. The first two use rewrite_undeclared (wrapper passes None for the declaration to rewrite_text and returns the same text/count/refusals); the latter two expand the column diagnostic. Current UE-21 explicitly permits column movement only under a declared not-behaviour rule, with a reason, recorded movement and continued line-movement refusal; it also extends lift/identity controls. The owner explicitly accepted this existing declaration policy on 2026-12-04; this is not a claim that the older blanket wording is identical.

Discrepancy: previous reconcile-11.md reports 17 historical source tests; this extraction found 16 named UE-21 functions in historical figures.rs. No missing named test was found among those 16. Resolve the count discrepancy and compare helper behaviour during executable acceptance; do not infer an unlocated test passed.

### Owner acceptance

Owner decision, 2026-12-04 (Q18): Authorize Q18 equivalence acceptance for SB-01 → UE-21, SB-06 → UE-44, and SB-07 → UE-45. For SB-01, accept the existing explicit column non-behavior declaration policy, retaining the documented reason, movement records, line-movement refusal and lifting identity safeguards. Reconcile the historical test-count discrepancy during consolidated qualification. Preserve all mandatory regression, SDK, frontier, conformance and independent review obligations. Do not duplicate the equivalent requirements in the SB/SC registry. Retain the historical denominator of 115 and preserve SB-40's authorized retirement.

Accounting: 110 registered SB/SC IDs + 3 accepted staging equivalents = 113/115 source requirements covered by registration or accepted equivalence (98.3%); 1 held SB-22, 1 retired SB-40. Historical integrated baseline remains 51/115. No equivalence is promoted to integrated qualification by this decision.

### SB-40 governance authority

Owner clarification (2026-12-04): Qortara Logic defines repository governance. UORust consumes Qortara Logic's governed-work routing, repository policy and lifecycle gates; it does not define a competing delivery-governance engine. The repository's accountable owner register, authorized decisions, host enforcement and project-specific CI/SDK/conformance obligations remain binding. CI-06/CI-08/CI-09/VR-01 are product evidence and enforcement contracts, not a second governance authority. SB-40 stays retired; no replacement delivery-policy engine or duplicate registry row is authorized. Any unique necessary governance capability belongs upstream in Qortara Logic through the authorized policy process, not in a parallel UORust authority. This clarification records the owner direction; it does not amend root GOVERNANCE.md, bypass its accountable-owner amendment rules, change Qortara runtime policy, or attest that host checks ran.

## SB-22 / source UE-44 (D-1204-29)

Historical implementation 3a18116f5116fa12175ad9ed8c37a8ecc4be5cd0 bundles multiple live values into a tuple. In the current candidate, lower.rs has no packet field; goto passes individual values; helper establishes the existing scope and decreases derives the next guard directly. The current helper also transports dictionaries, region boundaries, placed memory and backward state, so a verbatim historical transplant is unsafe.

Static equivalence argument: for P = ((x,y),payload), unpack(P) recovers x,y and payload. For each of the four existing natural order cases the old measure is respectively max(y-x,0), max(y+1-x,0), max(x+1-y,0), max(x-y,0). Applying the same measure to projections of P is extensionally identical; the same strict decrease condition follows for each equivalent next-state tuple. This argument is only about representation; it does not establish the actual translator, SDK term typing, overflow, proof attribution, or termination. Preserve actual guard/path/range hypotheses and SDK obligations.

The bounded reference fixture in this directory exhausts u8 x,y, both invariant Boolean payloads, four natural measures, and in-range unit steps in the correct direction. The same algorithm was evaluated in JavaScript: 524,288 measure comparisons, 262,140 transition checks, 522,240 detected swapped-projection cases. These are mathematical reference observations, not Rust, SDK, compiler, or UORust outcomes. The checked-in Python implementation is an authored reproducibility fixture; it has not been executed in the repository environment.

Port constraints:
- Directly derived natural measures only; exclude carried memory, backward state, invariant-guard fallback, dictionary slots and nested/continuation boundaries until independently covered. Preserve old path for excluded cases rather than changing acceptance.
- Keep live-local order and concrete types exact. Pack entry and recursive arguments consistently, preserve all payloads and fixed-width range facts, preserve actual SDK decrease/overflow obligations.
- Recompute the measure in the new representation, require exact old/new substitution equivalence, and check that the recursive term is the actual packed argument. Do not assume a textual rewrite proves semantic equality.
- Recover historical native_loop_state_preserves_invariants_in_evidence_ue_44 (the carried u8 + bool example); adapt to current proof API. Add swapped field, altered invariant, nondecreasing step, overflow and excluded-state controls. Preserve UE-17's admission and exact proof/CLI controls; do not copy historical generated verdicts.
- No SB-22 registration or expectation change until actual equivalence and unchanged obligations are established. The reference fixture does not clear the hold.

## Consolidated campaign preflight

1. Preserve the accepted Q18 equivalences, reconcile the historical test-count discrepancy during qualification, and resolve the SB-22 hold. Preserve SB-40 retirement. Review any remaining historical #45, provider and translator dependencies in existing ledger; do not conflate #11 coverage with complete product scope.
2. Capture exact head/tree, current main and staging, lock, actual SDK/toolchain/container identities. Reconcile any drift; no concurrent shared staging writer.
3. On the isolated cumulative candidate: cargo fmt --all -- --check, cargo check --workspace --all-targets --all-features --locked, targeted regressions and cargo test -p uorust --lib --locked twice, repository conformance, and clippy as defined by Justfile. Keep actual failures and repair source; no fabricated passes or blanket allowance. SDK-specific stale generated failures only as specifically recorded by the ledger.
4. Freeze S0 only after source and host gates. Follow the canonical ledger section 2: just generate (generator-owned changes only), exact S1 identity, pinned SDK just vv, strict UE-16/UE-18/VR-01 comparisons, certification plan and applicable certified output, final F requalification. Preserve historical verdict evidence and require exact rooted admission. No source relocation or transferable ratchet allowance.
5. Applicable amd64/arm64 certified gates, independent Codex review and accountable owner acceptance remain mandatory. Dedicated native Windows Q11 is deferred until after main admission, before release, per owner direction. One admission PR only after appropriate freeze/authorization; no merge or release implied. Record Q1–Q22 individually using existing ledger.

The current environment has no rustc, cargo, just or lexlean on PATH. No native or hosted qualification, source registration, main/staging mutation, exception, or release is claimed by this packet.

Owner direction (2026-12-04): dedicated native Windows Q11 qualification is not a condition of merging the consolidated candidate into main; execute it after main admission. This changes timing only. Keep #85 open until exact native Windows evidence passes; qualify the resulting main revision before release or a Windows support claim, and remedy failures through the normal governed PR process. All ordinary mandatory CI, SDK, ratchet, independent review and accountable-owner approval requirements remain in force. Record this scoped sequencing exception in the admission PR under GOVERNANCE.md; no merge, release, workflow dispatch or branch-protection bypass follows from this entry.
