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


## E2: evaluator work admission and integration clearance

Executed source census at main `ebfb8d94ffa3aff4d3ec25e93ca99a9d7570020c`. The two exact module blobs below account for all ten distinct blocked evaluator bodies and all fourteen construct incidences in the core summary. Four bodies are already translated, six remain residue. Thus solving these evaluator gaps must not be credited as ten additional translations.

| Function path (impl span abbreviated) | Full kappa | Instantiation | Translation status | Blocker family |
|---|---|---|---|---|
| `core::ptr::const_ptr::<impl>::mask` | `0b37bc385f90826a7812f8ff70f731620a8184752f3606b3110d32226220c472` | T=u32 | residue | intrinsic ptr_mask |
| `core::ptr::const_ptr::<impl>::offset_from` | `31dcd149cc53afd912f68d2e7fd4a761e3bc6156d4615a1b9d312f642e9a5416` | T=u32 | residue | intrinsic ptr_offset_from, ptr_offset_from_unsigned |
| `core::ptr::const_ptr::<impl>::offset_from_unsigned` | `d1f5939bdc9df64a0ba5c2d0ce24141163fd70fa79be62020f4255eefff01931` | T=u32 | residue | intrinsic ptr_offset_from, ptr_offset_from_unsigned |
| `core::ptr::metadata::DynMetadata::align_of` | `f54c3b566015ee69cb1b98c2025962e3010d9b57047e3634431d0c1e68dee4b4` | Dyn=u32 | residue | intrinsic vtable_size, vtable_align |
| `core::ptr::metadata::DynMetadata::size_of` | `04ef8bf211127385fd173a041940eff44f621e75723943482156a2c4e9ee2a26` | Dyn=u32 | residue | intrinsic vtable_size, vtable_align |
| `core::ptr::metadata::from_raw_parts` | `0ce2f769c53aec76c80a2f8d708b34106e0af03c9ff6d9bc190cc914551a66c9` | T=u32 | translated | intrinsic aggregate_raw_ptr; intrinsic aggregate_raw_ptr |
| `core::ptr::metadata::from_raw_parts_mut` | `ded4570080f5b7cf8bb0b8a683d82a3ded26625e8a23b1bc8d91c981d0f8b5a6` | T=u32 | translated | intrinsic aggregate_raw_ptr; intrinsic aggregate_raw_ptr |
| `core::ptr::mut_ptr::<impl>::mask` | `93a850e0bd414413ff363c839d9860f9fe21d9088e139b6a66945e77268d248c` | T=u32 | residue | intrinsic ptr_mask |
| `core::get_offset_len_mut_noubcheck` | `1ed6a0cdc9e46d476e0dc6997517cb555e2b8ad26fb593d9ae172f4d835606f6` | T=u32 | translated | intrinsic aggregate_raw_ptr; intrinsic aggregate_raw_ptr |
| `core::get_offset_len_noubcheck` | `53bde296971560038d6348e2ec93ecb951d6b307aad39c09bc42daf25da4983c` | T=u32 | translated | intrinsic aggregate_raw_ptr; intrinsic aggregate_raw_ptr |

Sources: core/ptr.toml `6ceb02852ed3d5d52fe9b4f788cdc8a1ce320805`; core/slice.toml `b716639907602a621a9520625d19e2a4bf3e8b32`; full paths and individual causes are retained in those immutable blobs. Four aggregate_raw_ptr rows each carry both subrange and metadata blockers. No claim that these records cover every generic instance or every execution.

### Dependency and collision clearance

Direct comparison of complete definitions in Mir.lex.tex at main, maintainer PR #11 `e7d21759a6836473861189fe51fd1212460fdcb3` and maintainer PR #45 `d0b3fca8124e82de858ca8d3b07469113406bbf9`: Value and maskPointer are text-identical across all three; pointerOffset, sliceFromParts and vtableEntry differ only in parameter-list formatting in both candidates (full definition comparison after whitespace normalization matches, and exact changed lines are parameter wrapping). All five definitions therefore have unchanged inspected semantics. Both candidates also retain the identical core embedding counts and five blocker families. Both PRs also change embed.rs, certify.rs, model/ids.toml and engine.feature. The overlapping files still require coordinated integration, but neither candidate closes these ten evaluator blockers in its committed census; they are not a prerequisite to beginning independent fixture design. No active lane/ branches were returned by search; search is not a reliable assertion that no other writer exists.

**First delivery action:** ask the accountable owner to choose the authoritative integration order or nominate a single evaluator writer, and coordinate with the contributors to #11/#45. Do not fork a third overlapping production implementation. Native evidence preparation and model/contract review can proceed independently, and a bounded implementation on current main need not await wholesale integration of both PRs if the owner confirms writer separation and current lane authority. Re-read integrated source, regenerate the exact blocker census via the approved lane, and retain all surviving kappa identities before implementation. Do not depend on merging both old PRs wholesale if the owner approves a smaller compatible slice.

### E2 acceptance packages (proposed, existing UE-19 / UE-17 obligations)

| Package | Test before implementation | Positive and negative evidence |
|---|---|---|
| E2a raw pointer metadata and slices | Use existing MIR fixtures plus compiler-derived layout/provenance. Show a legitimate non-full subrange currently refuses. Establish fat pointer representation, metadata kind, allocation identity, offset, extent and permitted construction vs permitted dereference. | Empty/full/interior and one-past cases as Rust permits; const/mut parity; invalid metadata kind, overflow and out-of-allocation dereference; preserve provenance; distinguish undefined/unsupported from UB. No invented addresses or blanket metadata acceptance. |
| E2b pointer masking | Prove pinned intrinsic semantics, including mask all-ones and address-changing masks; Value.pointer currently carries frame/base/place steps, not a concrete allocation address. | Native oracle only for defined operations; address-independent identity and known alignment where evidence supports it; refuse unknown address bits, never forge provenance or assume arbitrary alignment. |
| E2c pointer difference | Use same allocation with known element size and offsets, including signed/unsigned result. | Positive and negative distance, same pointer, one-past where permitted; distinct allocation, ZST, misaligned distance, width/overflow and unsigned backward cases with typed refusal or UB as specified. |
| E2d vtable metadata | Derive concrete vtable identity and layout from pinned compiler evidence, rather than interpreting arbitrary metadata as a vtable. | Native trait-object size/alignment with matched concrete types, ZST and alignment cases; unknown or mismatched metadata and unsupported compiler layout refuse. |

Do not implement these as four independent competing changes to Value or layout machinery. Start with one accepted bounded representation and fixture contract, then extend in dependency order after inspection of #11/#45. Capture source, target/ABI, instantiation, compiler and exact evaluator identity. Run positive and negative LexLean controls, native differential on defined inputs only, regenerate core/std evidence through LANES.md, retain same-kappa nonregression and full pinned-SDK acceptance. A smaller first slice (maskPointer all-ones/known-bit reasoning) is only viable after collision and semantic review; no promise of coverage gain from masking alone.

E2 census complete; integration decision and native implementation not yet admitted.

## E1 and E2a development preparation checkpoint

Claude's [E1 checkpoint 1](https://github.com/UOR-Foundation/UORust/issues/82#issuecomment-7300302284) reports amd64 binary bytes match the locked SDK artifact, but binary-to-source provenance is not established and compiler-semantics identities differ. It reconciles the 675→674 change to removal of the residue method_nat_checked_div, not certification regression. ENTRY names core_shard, which is not a source function; shard is a candidate, not confirmed from actual MIR. All six LLB6005 roots appear to reach Ty::mentions, the chosen representative; actual native reproduction is queued. These are reported results, not independently repeated native tests. Do not restart that job.

### E2a fixture prepared

[Standalone native reference cases](fixtures/e2a-raw-slice.rs), exact fixture commit a0f542eb2c059b2e1c49d5f3387383ab32d0f576, blob 85903e935ed1ced75deed198f00e988ee8177742. Ten named tests with explicit expected native outcomes, not yet compiled or executed. It is outside production and conformance; the fixture must not become a second proof authority.

The stable Rust API contracts distinguish raw construction from reference formation: [core::ptr::slice_from_raw_parts](https://doc.rust-lang.org/core/ptr/fn.slice_from_raw_parts.html), [core::ptr::slice_from_raw_parts_mut](https://doc.rust-lang.org/core/ptr/fn.slice_from_raw_parts_mut.html), [raw pointer len](https://doc.rust-lang.org/core/primitive.pointer.html), [core::slice::from_raw_parts](https://doc.rust-lang.org/core/slice/raw/fn.from_raw_parts.html). Verify these against pinned rust-src 1.97.1 during native qualification. In particular a null/overlong raw slice can be constructed and inspected without creating a reference; element count is not byte count. Do not reject raw construction merely because dereference would be invalid, and do not accidentally run undefined behavior as a native oracle.

| Test | Expected | Boundary |
|---|---|---|
| full | 4,44 | existing full-array positive |
| prefix | 2,22 | shorter extent |
| interior | 2,22,33 | offset and length |
| empty_at_end | 0,true | aligned non-null one-past, empty reference |
| mutable_interior | 2,[11,91,92,44] | write-through, unchanged adjacent elements |
| different_element_width | 1,303 | u16 element count not bytes |
| null_metadata_only | 3,true | raw construction, no access |
| overlong_metadata_only | 5,true | raw construction, no access |
| huge_metadata_only | true | maximum usize metadata, no arithmetic or access |
| mutable_null_metadata_only | 0,true | raw construction, no access |

Run from a scratch directory on an approved native host using the pinned rustc, with exact host and compiler identity. Build the standalone fixture with `rustc --edition=2021 --test e2a-raw-slice.rs -o e2a-oracle`, execute `./e2a-oracle --test-threads=1`, and repeat with `-C opt-level=3` using a distinct binary. Record actual test inventory, exit codes, compiler/target, source and binary digests. This does not run the repository MIR writer; follow LANES.md to acquire existing compiler dumps and integrate evaluator fixtures. Native rustc is absent in ChatGPT's environment. No native acceptance or observed current failure claimed.

Evaluator-only negative controls to author before implementation: invalid metadata kind when type evidence demands length; missing allocation identity; dereference of null or overlong raw slice; misalignment; byte extent beyond isize::MAX; wrapped extent; access beyond view but within backing allocation; mutation through a shared view; expired allocation. Do not execute these as UB native tests. Preserve distinction between model unsupported/undefined and Rust UB; do not classify unknown provenance as proven UB. Confirm pointer representation carries metadata separately from location and preserves view through reads, writes, casts, calls and reborrows. Existing wholeArrayPointer only accepts exact tuple length, sliceFromParts returns unchanged pointer for unit metadata; no proof that current functions support the required subranges. No new capability claim, source gate or generated register changed.

Next: native fixture qualification outside serialized SDK job where the pinned compiler is available; owner/writer coordination D5; then source-model/scenario and failing evaluator controls under UE-19 before any production change. No need to merge #11/#45 wholesale to qualify the fixture.

## E2a native qualification and E2c preparation

[Native E2a evidence](https://github.com/UOR-Foundation/UORust/issues/82#issuecomment-7300462350): Claude reports 10/10 at each of opt-level=0 and 3, twice each, with two planted expectation defects detected. Exact fixture blob 85903e935ed1ced75deed198f00e988ee8177742; host rustc and driver match pinned SDK bytes. E2a native reference qualification is complete as reported, evaluator control/implementation remains blocked on D5 writer coordination. No native oracle equivalence claim.

E2c independent reference preparation: [pointer distance fixture](fixtures/e2c-pointer-distance.rs), commit `b7a680c43417a84bac391344c2e4666554de6a2c`, blob `b3edca59b0b2fa105091ebc1efce50131214643b`. Nine named tests and explicit expected observations. Not compiled or run here. Native calls are intended to be defined, with nonzero sized pointees, same live allocation and valid in-bounds/one-past endpoints. Confirm the raw field provenance case with the pinned compiler/API and allocation model; if not justified, narrow that case rather than run a questionable oracle.

| Reference case | Expected |
|---|---|
| signed_forward | 3 |
| signed_backward | -3 |
| unsigned_forward | 3 |
| zero_distance | 0,0 |
| one_past | 4,-4,4 |
| element_and_byte_distance | 3,6,6 |
| mutable_distance | 2,2 |
| nested_array | 1,2 |
| fields_in_one_allocation | 1,1 |

Pinned Rust API authority to confirm: core pointer `offset_from`, `offset_from_unsigned`, `byte_offset_from`, `byte_offset_from_unsigned` ([documentation](https://doc.rust-lang.org/core/primitive.pointer.html)). Signed differences may be negative, unsigned differences may not; byte extent must be representable in isize, element distance is exact division by element size, ZST wrapper behavior is panic. Equal-address exception in the Rust API needs explicit modeling; do not blanket classify different or unknown provenance as UB. The positive fixture deliberately uses identical live pointers for zero distance.

Static implementation findings at main ebfb8d94: Mir.lex.tex pointerOffset (2466) compares frame/base and prefix of place steps and subtracts their last indices; finalStep (2387) returns 0 for an empty list. No explicit byte layout, element-size division, isize bound or allocation-extent check occurs in that definition. It is not yet proven that callers enforce those missing premises. offsetPointer (2054) modifies the last step and checks negative underflow, but the shared intrinsic dispatch (2106) treats offset and arith_offset identically. Establish caller invariants before concluding a reachable incorrect result; distinguish in-bounds offset from wrapping address arithmetic. Do not make step indices into byte offsets by assumption.

Before E2c implementation, add evaluator-only controls for distinct allocations with nonzero address difference, unknown provenance, nonintegral element distance, endpoints beyond one-past, isize byte-distance overflow, unsigned negative distance, empty/non-array place paths, byte vs element cast and stale allocation. Distinguish wrapper ZST panic from underlying intrinsic precondition. Use synthetic model states or typed refusal cases, never native UB. Preserve shared pointer representation dependencies with E2a, derive offsets and element size from source-bound layout, not the ordinal of a field. Requalify same-kappa core register and native differential under UE-19. No claim of 2 new translations.

Native reference run: pinned rustc --edition=2021 --test, ordinary and -C opt-level=3, two repetitions each, exact compiler/target and source/binary hashes, planted sign or element-vs-byte expectation. This can run outside serialized SDK queue as with E2a, but avoid redundant jobs and do not preempt active qualification. Production changes remain subject to LANES.md and D5. 

## E2b and E2d: reference preparation complete for all four evaluator packages

| Package | Source commit | Git blob | Named tests | Qualification |
|---|---|---|---:|---|
| E2a raw slice | a0f542eb2c059b2e1c49d5f3387383ab32d0f576 | 85903e935ed1ced75deed198f00e988ee8177742 | 10 | Claude native O0/O3, two runs each, 2 plants caught |
| E2b mask | 2edd71baf980fe8efaea3d077c840691a0d4c5cd | 06a2b151ec65b53be9942c5b0a168611e23fd758 | 8 | Source prepared, native pending |
| E2c distance | b7a680c43417a84bac391344c2e4666554de6a2c | b3edca59b0b2fa105091ebc1efce50131214643b | 9 | Source prepared, native pending |
| E2d dynamic layout | 77b0c7c71738f8cf870685023b6c5f6d6480cf4d | 602439c88fb0e1196bd8a75ebc3e893e01bf69d4 | 8 | Source prepared, native pending |

35 named tests, 10 natively qualified as reported, 25 awaiting execution. These are reference fixtures, not production evaluator controls. No additional native runs observed since E2a. Exact source readbacks verified for the new files.

### E2b pointer masking

[Fixture](fixtures/e2b-pointer-mask.rs) uses stable `map_addr(|a| a & mask)`, the documented semantics of experimental `ptr::mask` ([Rust pointer API](https://doc.rust-lang.org/core/primitive.pointer.html)). Confirm equivalence against pinned rust-src 1.97.1; do not enable unstable features or set RUSTC_BOOTSTRAP simply to run a reference fixture. Tests cover full-width identity, explicit alignment, tagged roundtrip, mutable write-through after restoration, masking to null, known provenance-free integer address (no access), aligned interior element, and retained fat-pointer metadata. No invented concrete allocation addresses, nor dereference of invalid intermediate pointers.

Main Mir.lex.tex:2072 maskPointer accepts all-ones masks for location-backed pointers, and integer values via bitsAnd. The location representation holds frame/base/steps, not a concrete address; mask width is taken from the operand. Determine caller guarantees of pointer-width unsigned metadata and valid typed operands before changing it. Proposed evaluator negatives: wrong width, wrong metadata kind, unknown alignment/cleared bits, address-only pointer access, invalid dereference after tag/mask, stale allocation, loss of slice metadata, loss of provenance on restoration. Unknown address bits are unsupported unless independently resolved; not proven UB. Keep integer arithmetic and provenance separate. A known alignment can justify some address-independent identities, not arbitrary address transformations.

### E2d vtable size and alignment

[Fixture](fixtures/e2d-vtable-layout.rs) uses ordinary safe coercion to a trait object and `size_of_val`/`align_of_val` ([size](https://doc.rust-lang.org/core/mem/fn.size_of_val.html), [alignment](https://doc.rust-lang.org/core/mem/fn.align_of_val.html)). Eight named cases: u8, padded aligned value, empty type, aligned empty type, C-layout pair, dynamic selection of concrete type, mutable coercion, boxed aligned empty. Marker method values also distinguish actual concrete object identity. No vtable pointer comparison, assumed physical slot layout, unsafe fabrication or transmute. These are API-level semantic references, not direct intrinsic or ABI proof.

Main Mir.lex.tex:2525 vtableEntry reads a pointer-located tuple and returns nthValue; evalIntrinsic selects indices 1/2 for size/alignment. There is no explicit vtable identity check in that function. Inspect producers/caller invariants and compiler-derived metadata before treating it as a reachable defect. Required model-only negatives: arbitrary tuple or unknown metadata substituted for compiler-admitted vtable, trait/concrete-type mismatch, stale compiler/target layout, wrong size/align slot type or invalid alignment, ZST incorrectly treated as nonzero size, metadata swapped across dynamically selected objects. The model must establish valid compiler-derived layout metadata, not assume tuple structure proves it. Use pinned compiler evidence and exact target layout; do not canonize an unverified physical ABI.

### Consolidated next admission step

Qualify E2b/E2c/E2d together on the native compiler already verified in E2a, without a new SDK queue slot. Run each standalone test file with edition 2021, opt-level 0 and 3, twice per level; capture exact file/blob, source digest, compiler and driver digests, host/target, flags, binary hashes, named test inventory, exits and non-vacuity plants. Use scratch outputs; no repository MIR writer or hosted CI. For E2c validate same-allocation field provenance before execution. Treat a failed fixture, compiler mismatch or unresolved definedness as a blocker and repair the reference, not a passing outcome. Reuse E2a receipts rather than rerunning them.

Proposed implementation sequence after D5: one shared allocation/metadata representation contract, E2a and E2c extent/provenance machinery, E2b known-bit/address semantics, E2d compiler-derived dynamic layout. This is a proposal, not an approved architecture or permission to edit production. Writer must read latest ranked core/std queues and coordinate with current lanes; prioritize the largest still-blocking construct under LANES.md. Add model/scenario and failing evaluator controls before implementation. Preserve existing proof gates. No more reference fixture expansion is necessary unless native/evaluator evidence reveals a concrete missing case; shift effort to qualification and admitted implementation. The ten blocked core bodies remain unresolved.

## E2 native qualification checkpoint and E2d control-strength correction

[Native receipt for E2b/c/d](https://github.com/UOR-Foundation/UORust/issues/82#issuecomment-7300693498) at plan e75e7dd3: all 25 named tests passed twice at O0 and twice at O3, every exit 0, no warnings. Together with the earlier E2a receipt this is 35/35 historical reference cases, 140 successful individual test executions, not evaluator qualification. Compiler identity and host/target, exact source and binary hashes and inventories are recorded in those receipts. Pinned rust-src confirms map_addr equivalence with mask, provenance preservation and metadata retention; also confirms E2c same-allocation field projections are within the specified contract.

The E2d Pair alignment plant survived the original self-derived static layout expectation. Corrected at fixture commit 7ba7e8ee0590372fe6bdb44343cdff0cdc59d28f, blob c5ed96caa32b52594e430db1b4ca2baa766e8559: independently assert the static (4,2) and dynamic (4,2,19) literal observations on the qualified x86_64-unknown-linux-gnu target. This retains the original static/dynamic agreement obligation and additionally detects changed layout. Do not generalize these ABI literals to unqualified targets. The changed E2d fixture needs native O0/O3 rerun (two repeats each) and the exact repr(C, align(8)) Pair plant must fail only pair_ue_19; no UB. Exact source readback verified, execution not claimed. E2a/b/c sources unchanged; retain their receipts. E2d prior 8/8 remains historical evidence only, 27 unchanged cases qualified, 8 at changed source awaiting rerun. No need to rerun the entire four-package reference suite.

Plant accounting correction: the native receipt lists seven successful plant configurations, one of which (Wide align(8)) fails three named tests, not one. One additional Pair plant survived; one earlier invalid UB plant was discarded and is not evidence. After correction, require independent detection of that eighth valid plant. Do not execute model-only UB controls on native hardware.

D5 remains outstanding; all preparatory native reference work is sufficient for implementation once the corrected E2d receipt and writer coordination arrive. Preserve C9 and existing serialized SDK work; E1 remains queued. No additional production source, register, workflow, approval or release changes.

## 2026-12-01 parallel execution checkpoint (supersedes E0 denominator uncertainty)

Agent 4's [census reconciliation](census-reconciliation-20261201.md), integrated without rewriting its four commits at `3ebdc56068402604f3ccf416a1cd2f6bc79b042a`, resolves the baseline denominator discrepancy: translation counts rows, embedding counts distinct κ, as `mir/core.rs::summarize_register` explicitly documents. 32 extra core rows across 16 shared-κ groups; seven extra std rows across two groups. Every distinct κ is stamped; no missing embedding bodies in these committed observations. Core translation 10,616/15,961 distinct κ (5,345 residue); std 75/4,199 (4,124 residue). Keep row counts as separate metrics. Corrected utility and 17 controls are retained, with two successful runs against baseline reported by Agent 4. The baseline is historical (core/std last regenerated Nov 16); new native measurements remain necessary before final acceptance. P1 denominator reconciliation complete for this exact baseline, not all P1 requirements.

E1 candidate `872bd9e1`: inspected manifest blob `b6ea84f61bbf29fcda267b2ca32edfc9ccddc1f4` contains 175 root rows, eight refusals and share translator=674. Source fix binds cached refusals to closure identity including the compiler's full stated identity, target descriptor and dependencies. Reported production build/replay recovered eight roots; final ratchet, exact-head pinned vv and admission outstanding. Current main remains 167. Reachability remains unknown. See #82 comment 7321623011.

E2 controls `108e0381`: four intentionally failing evaluator census tests, provisional IDs, 29 semantic theorems written but verification pending. Not production implementation. Critical safeguards: do not eliminate intrinsic gap markers merely by relabeling unsupported outcomes; bind completeness to defined input domain and actual verified semantic controls. A same-address exception to offset_from must be respected; unknown address equality is not proof of distinct addresses. Pointee type alignment alone is not evidence of actual pointer alignment after casts or raw-pointer construction. Require compiler/source-bound native reference and model-only negatives, proof that each positive case actually evaluates, and explicit documented remaining unsupported cases. D5 owner designation remains open. #45 is not a prerequisite.

#86 exact head `f3a702b9`: SDK vv receipt and all hosted checks successful, with workspace ceilings held. Native Windows embedding remains unestablished. Six qualified PRs await owner approval; no merges inferred. Parallel work does not amend acceptance authority or original commissioning scope.
