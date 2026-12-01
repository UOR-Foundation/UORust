# UORust completion contract and execution plan

Status: PROPOSED, owner acceptance NOT_ESTABLISHED. Baseline: `ebfb8d94ffa3aff4d3ec25e93ca99a9d7570020c` (2026-11-30 Eastern).
Coordination: [Wayfinder #82](https://github.com/UOR-Foundation/UORust/issues/82).
This is a project-owned planning and evidence map, not another normative model, a release authorization, or a change to the template contract. Existing rules in [AGENTS.md](../../AGENTS.md), [GOVERNANCE.md](../../GOVERNANCE.md), [LANES.md](../../LANES.md) and [VERIFICATION.md](../../VERIFICATION.md) remain authoritative. The accountable owner afflom accepts or rejects scope, architecture and policy changes through the prescribed review route.

## Why

Backlog closure, green CI, a complete core translation census, and a fully certified translator are different outcomes. Establish the requested end state, measure the distance without conflating those outcomes, and execute work that closes the measured gaps. Do not infer a legal or commissioning obligation from repository policy alone.

## Established requirements and unresolved scope

| Requirement | Authority | Current disposition |
|---|---|---|
| Development admission | AGENTS R1–R6; GOVERNANCE; Justfile vv; template-contract.json | Model-first, typed refusal, locked dependencies, planted defects, exact pinned-SDK acceptance and accountable-owner approval |
| First major release | app/src/Engine.lex.tex:574–650, 767–774; model/cadence.toml; scripts/self-model/cadence.py | Green observation, growth in translated or cadence-certified count, coreBodies <= translated; not a universal correctness or self-certification claim |
| Every product function lifted | model/ids.toml UE-16; app/src/Quality.lex.tex:201,285; scripts/self-model/facets.py:668–670; crates/conformance/src/meta.rs:188–203 | Zero unlifted is an open quality target, not a present merge gate; preserve same-kappa nonregression |
| MIR translation | UE-17, lift-verdicts.toml | Proof of the translation digest before admission; explicit residue on unsupported types/kinds |
| MIR embedding and evaluation | UE-19; LANES.md; crates/uorust/assets/embed/src/Mir.lex.tex | Separate embedding, evaluator and translation populations; generalized machine-level remedies |
| Translator bootstrap | UE-18; crates/certified/manifest.toml; certify.rs; Justfile certified-gate | Kernel-checked exports, exact root/closure identities, certified/handwritten agreement across amd64 and arm64 twice each, non-growth of uncertified scope |
| Product delivery and integrity | Release.lex.tex, Security.lex.tex, Compliance.lex.tex, install/release workflows | Exact qualified tag, real supported install routes and verifiable provenance; Windows is currently optional in release model |
| Ultimate contracted deliverable | Original commissioning agreement / statement of work / accountable-owner decision | NOT_ESTABLISHED by inspected repository; obtain original authority before declaring a complete contractual end state |

No new acceptance threshold is imposed here. In particular do not assume 100% of all Rust programs, all crates.io packages, all target configurations, or no external trusted component is an achievable or requested promise. General termination and equivalence of arbitrary programs are not decidable.

## Proposed architecture-owner map

The canonical [architecture index](../../ARCHITECTURE_INDEX.md) delegates to [docs/README.md](../README.md), which currently states NOT_ESTABLISHED. The formal architecture already has five stakeholder groups and seven concerns, with OPM/UML design views. Register the following scoped boundaries only after owner acceptance; nominate owners rather than inventing assignments. The map links authoritative sources, not copied model claims.

| Boundary | Existing sources | Contract to resolve |
|---|---|---|
| Ingestion and identity | ingest.rs, facts.rs, Kappa.lex.tex | Read-only subject, complete inventory, source/toolchain/config identity |
| Routing and projection | model/routes.toml, Routes.lex.tex, admit.rs, project.rs | Exactly one admitted route or typed refusal; deterministic source-linked projection |
| Semantic translation | lift.rs, src/mir/, lift-verdicts.toml | Typed AST/MIR lowering, proof eligibility, generic and cfg scope |
| Execution and memory | assets/embed/src/Mir.lex.tex, embed.rs, layouts.rs | Fuel, frames, layouts, intrinsics, memory provenance, effects, panic and termination |
| Certification and bootstrap | certify.rs, certify/profile.rs, crates/certified/ | Root/closure identity, production replay, reachability and residual trusted surface |
| Verification and evidence | model/ids.toml, features/suites/, prism-factory/graph.toml, Justfile | Normative gates, independent oracles, no vacuous or stale evidence |
| Delivery | Engine.lex.tex, Cadence.lex.tex, Release.lex.tex, release workflows | Source-bound release, installation, supported platforms and custody |
| Governance and security | GOVERNANCE.md, AGENTS.md, Security.lex.tex, Compliance.lex.tex | Decision authority, untrusted inputs, credentials and risk acceptance |

For each boundary: named accountable owner, stakeholder concerns, interfaces and contracts, invariants, dependency/trust boundaries, failure and recovery behavior, traceable requirements, evidence and decision history. Update the existing formal source/generator where architectural behavior changes; do not edit generated facets by hand. Explicitly define whether ingestion's read-only constraint and compiler capture apply to separate execution modes.

## Executed checkpoint E0: independent metric reconciliation

Source snapshot at the baseline above (committed observations, not regenerated native measurements):

| Population | Observed | Remaining / qualification |
|---|---:|---|
| core MIR translated | 10,647 / 15,993 | 5,346; pinned rust-src 1.97.1, type parameters u32 |
| core embedding | 15,961 / 15,961 | Different denominator; 32 bodies separate from translation census require inventory reconciliation |
| core evaluator | 15,951 / 15,961 | 10 blocked; construct counts overlap |
| std MIR translated | 82 / 4,206 | 4,124; same pinned instantiation |
| std evaluator | 4,199 / 4,199 | Not equivalent to native std translation; 7-body denominator difference |
| Workspace lift | 348 / 1,534 | 901 residue + 95 foreign + 190 effect = 1,186 unlifted |
| Current translator scope (register rows matching certify::SCOPE) | 183 lifted / 674 total | 491 not lifted |
| Exported translator roots (current manifest) | 167 | All 167 match current lifted function name AND kappa; 16 lifted roots absent |
| Current translator rows without matching exported root | 507 / 674 | 491 unlifted + 16 lifted but not exported; not runtime coverage |
| Manifest historical share | 167 / 675 | Denominator differs by one from current frontier; regenerate and reconcile, do not hand-edit |
| Reachability | 0 / 0 reported | NOT_ESTABLISHED; not zero real reachable code |

Evidence blobs: frontier.toml `83410f8d5a0438a7ab1315aa53e58824a1d635f2`; crates/certified/manifest.toml `29d8e49750db4cbd480240229a03082734de26ab`; core frontier `1ec4168a2ed4456a44127cc1570047ac360a14fe`; std frontier `f7d8683d47ab23bd0930d8fca56c8deaf9e567ee`; cadence.py `f2ec95bd41fc1382ebeeabe6f309dcf850cfb506`. Function-row inventory and root join independently inspected by exact kappa and function path; no duplicate kappa among lifted translator roots or exported roots. This establishes committed row agreement, not a new replay of the production bundle.

### E1: real certification work, not a metric rename

The release cadence observes 183 lifted translator functions under its field named certified; the manifest contains 167 exported roots. The historical v0.4.0 observation of 183 is consistent with cadence's current lifting definition, not evidence of a loss of 16 production exports. Keep the existing cadence semantics until the owner accepts a revised contract and migration of historical measurements. Do not retrospectively rewrite releases.

The 16 currently lifted functions without matching exported root:
- uorust::lift::{Acc::saw, Ty::mentions, Types::tuple, advance, default_entry, hex_of, is_empty_vec, is_rest, nested_ok, positive, range_bounds, slice_head, tail_type, update_target, walk}
- uorust::mir::lower::threaded_result

The committed manifest has exactly 16 refused rows, and all 16 join to these missing roots by kappa. Recorded historical refusal families:

| Family | Roots | Next diagnostic |
|---|---:|---|
| LLV7015 certificate B kernel application mismatch | 8 | is_empty_vec, default_entry, tail_type, hex_of, advance, is_rest, slice_head, range_bounds; test one representative against current pinned SDK first |
| LLB6005 lowering/calculus disagreement on self-call loop | 6 | Acc::saw, positive, nested_ok, Types::tuple, threaded_result, Ty::mentions; minimize one reproducer, then test family |
| LLS8002 certificate A exceeds max_file_bytes | 1 | update_target; configured 4,194,304 bytes, lower bound 5,433,320 bytes / 12,055 nodes; evaluate bounded proof restructuring, not automatic limit relaxation |
| Function-parameter production eligibility | 1 | walk; preserve refusal until supported higher-order closure or semantics-preserving first-order representation is verified |

The manifest is historical evidence, not a fresh reproduction. LexLean [#310](https://github.com/UOR-Foundation/lexlean/issues/310) documents a related LLV7015 match-binder defect, closed via [#393](https://github.com/UOR-Foundation/lexlean/pull/393), release/v0.4 merge 55be5514cf4fe377c186059260d7666c7c9c2304. Its closure cites 45/45 gate jobs and reproducibility, SP32/SP33 controls. Exact provider ancestry comparison confirms the recorded patched SDK LexLean source cce7271be1d21db322ca57456ea1e973302d7c63 contains that merge (249 ahead, 0 behind). This is source ancestry, not proof of actual binary provenance or that all eight refusals share the same root cause. Check the current SDK binary/semantics identity and reproduce a representative first, before any SDK re-pin or new upstream issue. LexLean #279 is a different LLB6005 failure (fallible tail call), not established as a fix for the six loop-classification cases. UORust #83 is a different size boundary (projection facet rather than certificate A); coordinate research without conflating them.

E1 historical classification is complete; fresh native diagnosis is pending. Use current self-projection, descriptors, kept bundles, root identities, export/diagnostic receipts and exact source-bound compiler evidence to classify each (stale, not attempted, budget-deferred, refused with reason, eligible and built). Reuse the existing certified-plan/export/diagnose/sync machinery, not a new proof path. Compare root closures and adapter eligibility; never assume successful export merely from lifted status. Recompute current translator denominator and reachable graph from exact dumps. Profile::share (certify.rs:3521) returns an empty set if entry/dumps absent; reachable_from (3555) also yields empty if entry lookup misses. Distinguish unknown from measured empty; test missing dumps, missing entry, valid nonempty closure, unresolved calls and stale identities. Do not claim all indirect calls resolved without evidence. If behavior needs changing, register model/scenario/failing tests first; coordinate with owner and #67/#65.

## Execution order and exit criteria

| Phase | Action | Exit evidence |
|---|---|---|
| P0 authority | Recover original request and ask owner to settle scope and architecture ownership | Accepted revision-bound requirements, explicit exclusions, no inferred approval |
| P1 evidence | E0 completed; E1 diagnose 16 roots, denominator and reachability; reconcile translation vs embedding inventories | Exact source/SDK-bound receipts, resolved count semantics, nonvacuous reachability or typed unknown |
| P2 core evaluator and translation | Run LANES.md priority queue on refreshed authoritative registers; separate evaluator and translation/bridge work | Reduced measured residue with no previous lifted regressions, independent semantic controls, current generated registers |
| P3 bootstrap | Qualify eligible root exports, adapters and certified-versus-handwritten equivalence; characterize trust boundary | Replayed verified bundles, matching root identities and closure; amd64/arm64 twice each; ratchet holds |
| P4 architecture acceptance | Register approved boundary owners and decisions, extend existing formal models where required | Owner acceptance, complete traceability, generated model and negative gates |
| P5 product delivery | Resolve #47/#22/#48/#49/#50/#58, SDK #84/#69 and active admission #81/#70/#86/#87/#83/#67; integrate contributor PRs with consent | Exact accepted source and real artifacts, clean supported installation and independent provenance |
| P6 completion qualification | Evaluate all accepted criteria against one immutable candidate; distinguish 1.0 and ultimate closure | Owner-approved evidence matrix; all required criteria met, explicit nonclaims and authorized exceptions, actual release receipts |

P0 and P1 are active in parallel. P2/P3 begin on compatible nonoverlapping lanes as current native jobs finish; P5 is already in progress. No speculative hosted runs, no new native work ahead of the existing queue, no changes to contributor branches without coordination. CI Guard #28 remains the efficiency method, not an alternative correctness oracle.

### Current frontier prioritization

From the same committed core register, evaluator construct queue: aggregate_raw_ptr subrange (4), aggregate_raw_ptr metadata (4), ptr_mask (2), ptr_offset_from / unsigned (2), vtable_size / align (2). Counts overlap: 10 blocked bodies total, not 14. The separate translation cause queue begins with mut fmt::Formatter (274), Iterator::fold associated Item (136), Self::Item (92), impl FnMut (76), mut u32 (73). These are recorded blockers, not guaranteed marginal gains. Use current register and inspect active lanes before claiming a work package. The bridge has 381 bridged / 10,235 pending in core; distinguish bridge eligibility/closure from translation. Prioritize shared semantic machinery and differential tests, never per-body exceptions.

## Owner decisions needed

1. Is the contractual deliverable first major release, fully self-certifying translator, a bounded complete Rust-to-LexLean system, or something else? Obtain the actual commissioning document if one exists.
2. Define corpus (core/std/alloc, selected registry crates), exact toolchain, generic instantiations, cfg/features, ABI/OS, optimization, unsafe, effects, concurrency, termination and allowed trusted computing base. Specify the proof obligation for each population.
3. Define what qualifies as completed translation, evaluation, differential equivalence, kernel-checked production export and runtime certification. Decide whether cadence metric needs migration, including denominator/freshness requirements.
4. Decide whether zero unlifted product functions is an ultimate goal or enforceable release condition, and how foreign/effect/refused rows are treated.
5. Accept boundary owners and evidence requirements; settle supported release targets and authority exceptions already tracked in #68.
6. Establish final acceptance evidence, acceptance authority, and whether any external contractual timeline or deliverable applies.

## Execution discipline

Read current main and active work before every slice; never hand-edit generated evidence. Every admitted capability follows model ID, behavioral scenario, failing test, implementation, planted defect, full pinned SDK vv, accountable-owner review and exact revision evidence. Respect LANES.md, template byte locks and the existing factory receipt identity. Qortara governed lifecycle evidence remains required as applicable; unavailable gates are blockers rather than manufactured passes. Preserve all existing proof and ratchet constraints. Document measured results separately from plans and historical observations.

No production policy or workflow changes in this planning increment. E0 is completed as read-only inspection; E1 native diagnosis and owner decisions are outstanding.
