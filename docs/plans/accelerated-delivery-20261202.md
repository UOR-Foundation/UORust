# Temporary accelerated delivery: backlog completion

Status: revised execution recommendation, 2026-12-02. Accelerated source development may proceed independently of Chain 21; adoption of the revised SDK cadence is subject to the owner's direction. This document does not grant a governance exception.
Planning base: `b73fb31d54cc09f7cb4e3db264ee0ff350395da4`.
Existing tracking issue: #82. Do not create a second tracking issue.

## Purpose and authority

Reduce requalification caused by sequential admissions, not the depth or
independence of verification. This is a temporary coordination model for
the existing backlog, not a new acceptance policy, release promise, or
architecture authority. GOVERNANCE.md, AGENTS.md, template.lock and
prismpm.lock remain controlling. Every main admission is an approved PR
with complete pinned-SDK just vv, all applicable hosted gates and review.
The architecture-owner register remains NOT_ESTABLISHED; this plan confers
no architecture approval. No release/tag, credential, automation write
authority, SDK re-pin or change of supported platform is authorized here.

## Entry and exit

Entry for accelerated source implementation no longer depends on Chain 21
completion. Read current main, locked template/SDK and open-item census;
create or reuse a controlled integration base and assign nonoverlapping
lanes. Chain 21 already has valuable qualified work: preserve receipts,
completed red/green controls and candidate history. Do not restart a
superseded serial qualification cycle merely to advance the chain.
Let an already-running near-complete check finish when it will retain
useful evidence and does not materially starve implementation. Cancel
or suspend redundant jobs only through the authorized coordinator,
after recording the disposition. Never infer successful acceptance.

Defer expensive full SDK generation and just vv during ordinary source
implementation; record unrun obligations explicitly. Use native focused
controls and model/scenario-first development. Schedule a bounded,
targeted SDK experiment only when a genuine proof/model/toolchain
uncertainty blocks a design decision and cannot be resolved otherwise.
Do not run repeated full gates in response to each source commit.
At a cohesive batch boundary, reconcile against actual main, run the
canonical generator and complete exact-head qualification once for the
integrated candidate. Repeat only for actual defects or changed inputs.
Avoid one repository-wide unbounded integration candidate; choose finite
capability batches. Neither admission to main nor publication may occur
without the unchanged acceptance requirements.

Pages, Bootstrap timeout and README health proceed in parallel with
other independent source lanes. Preserve the already-dispatched governed
template proposal and its immutable rendered bytes. No template or
dependency policy bypass. Prioritize removal of recurring expensive
qualification bottlenecks and obtain live health verification at
admission. 

Exit when the agreed finite batch is admitted and its post-main evidence
is verified, or when the owner stops the experiment. Archive the outcome
and reopen any incorrectly closed item. Resume normal CI Guard workflow.
Do not treat unresolved external dependencies or policy decisions as
complete. No automatic extension; a further batch needs an explicit
scope decision. Do not weaken the standard workflow to accelerate this one.

## Baseline and ceilings

Original owner-confirmed backlog: 8 open PRs / 16 open issues.
Verified current ceilings: 7 open PRs / 15 open issues after #93/#87. Every verified
decrease lowers the ceiling. Do not create parallel substitute PRs or
issues. Use existing PRs where their actual scope matches the delivery;
otherwise reserve a single integration PR slot within the current ceiling
after a real admission. Do not use a PR closure to make space before its
requirements are satisfied. Preserve original contributors' commits,
review threads, attribution and issue links. Goal: no unfinished PRs and
only #82 tracking ongoing development, subject to actual acceptance.
Unresolved finite items remain open, with exact blockers.

Current measured workspace baseline at planning base: lifted 353,
residue 899, foreign 95, effect 190, total unlifted 1184. The actual
admission base sets the next baseline. Require lifted not to decrease, residue and total unlifted not to
increase, plus existing per-kappa and certification protections. Foreign
and effect remain separately measured; no new independent caps are
adopted without an explicit justified decision. A count alone
does not establish semantic correctness. The owner-directed backlog
ratchet and delivery metrics are additional coordination measures.

## Execution topology

- One integration lead and one SDK writer. Separate source lanes have
  explicit owned paths, acceptance IDs, dependencies and a named integrator.
- Freeze an integration base while a cohesive batch is assembled.
  Use isolated branches/local worktrees. No direct pushes to main and
  no mutation of locked template policy. Integrate reviewed commits
  into one candidate. Stop on unresolved semantic conflicts.
- Model/scenario and failing control first. Each lane supplies source
  changes, focused tests, planted-defect evidence, limitations and exact
  source revision. Run focused tests early; do not mistake them for full
  admission. Where model-write or any other required command cannot run,
  mark it NOT_RUN and complete it before admission. Do not bypass R1-R6.
- One coordinated generator checkpoint on the integrated tree; additional
  checkpoints only when dependencies or failures genuinely require them.
  Use the canonical writer for generated outputs; never resolve them by
  inventing generated content. Prove generate is clean on the sealed head.
- Independent review of every material change, then exact integrated-head
  adversarial/Codex review and complete hosted acceptance, including
  CI-07 and all applicable acceptance obligations. Native domain-specific
  evidence is mandatory where required, not replaced by host mocks.
- If main moves, stop and rebind the candidate to current main; resolve
  conflicts and requalify the resulting head. One admission lead verifies
  exact head/base, review and checks, and records owner approval. Merge
  only through the authorized path. Verify post-main publication,
  installation and register evidence where applicable.
- Close each source PR only with a mapping to the admitted implementation,
  preserved substantive intent and qualification evidence; link the
  admitted revision. Close each issue only after its requested outcome is
  demonstrated. Do not close a broader issue because one subproblem lands.

## Candidate lanes (inventory, not admission authorization)

| Lane | Existing work | Required outcome |
| --- | --- | --- |
| H: health | Pages `43912e36b9b2fe058666ebf32f9ba2ac690f81d2`; template #109 revision `8d3a83b5c98874ed2bdf492637ab1f3668df0598`; README `557819784d06d0933bfdb78c9a3cad2ee6cff907` | Whole-site content/Lighthouse/responsive check and live Pages publication; governed 75-minute Bootstrap timeout with unchanged contract/SDK and actual post-main ARM result; README editorial and executed newcomer journey. Prioritize the governed Bootstrap proposal within the first consolidated batch. |
| A: current chain | #93/#87, #86/#85, #97 | Preserve existing evidence; finish only useful in-flight checks, do not repeat superseded serial SDK runs. Integrate remaining candidates in a finite qualified batch when ready. Close only fulfilled issues. #83 requires actual buzz projection, lexlean verify and prismpm check. |
| B: frontier and census | #65 prep `0a791719142b73a06317afdebce74165f3e008e4`; #22 prep `1fd210a32fd357d71ba4ee521c098afc8dc2b908` | All three independent workspace frontier measures on the source-generated pair; model/authority reconciliation; exact local/hosted census controls and independent terminal evidence. #65 is not a duplicate of CI-07. #22 may depend on #47 for actual delivery evidence. |
| C: Windows | #90 prep `ffd1c34f84ca7fd88796dc86dfd1548bd926dff3`, after #86 | Native registry embedding and projection parity, platform-safe membership, seeded-register permission failure atomicity, native Windows/Linux and register acceptance. #49 distribution and signing need separate owner decision. |
| D: legacy capabilities | #45, #15, #11 | Partition by normative requirement and actual contribution, retain independently passing work, resolve overlaps, demonstrate exported-model and native behavior, certify against current baseline. #12 requires real Solana projection/verification, not only fixture success. Do not discard a capability to reduce PR count. |
| E: release/operations | #58 `bacfc3fa8bf8994c319c32e20895f8b2eec2fa55`, #50 `30cf7f25330a4f97c6d19da8c203133b65d2f1b6`, #48 `013b3eaa5ebbbbad0b8b99926e4459b100bdab8f`, #47 | Source provenance, release qualification, channel truth, approved tag/environment and automated delivery authority, actual live release/install/landing evidence. Keep owner decision items open until resolved. |
| F: dependency boundaries | #4 prep `3dc4bcdd8fabbdcafafeb691b7ff81074a8c97cc`, LexLean #661; #84, #51 | Qualified compatible upstream SDK/authority; signed boundary proof and measurement, version compatibility, governed Qortara wording. No hand-edited locks or invented approval. |
| G: policy proposal | #96, #68 | #96 is separate from this experiment: no docs-only reduced acceptance route is activated. Resolve its requested outcome through authorized review. #68 remains open until outstanding handoff obligations have actual dispositions. |

Lanes are not instructions to start all simultaneously. The first finite
batch includes lane H; independent source work may proceed immediately
in the other lanes without awaiting Chain 21 or lane H admission. Owner
and integrator select finite cohesive qualification boundaries. Prefer B/C where
available, then independent slices of D/E; avoid shared model files and
generator ownership conflicts. F and G are blocked on external/policy
inputs where applicable. Revalidate every listed source against actual
base before integration; historical qualification is not current-head CI.

## Evidence ledger per batch

Record in #82 (one entry per checkpoint):
- batch ID, scope, integration base and head, SDK image, template revision,
  assigned paths/obligations, source PRs and issue acceptance map;
- focused commands, exact revisions, actual results and planted defects;
  classify NOT_RUN, BLOCKED, FAILED, PASSED separately;
- generation invocations and wall-clock durations, clean readback, count
  deltas, changed/removed/reclassified rows and protected identities;
- full gate runs, review receipts, admission authority, merge commit,
  post-main verification, issue/PR closure evidence;
- elapsed implementation time, SDK runs and minutes, repeated qualification
  minutes, admitted capabilities, net open PRs/issues, any escaped defect.
Compare the actual measured batch with the previous serial process; no
projected savings represented as measured results.

## Immediate handoff

Observed main: `9447f81e8dfd17f574a6569a423a13d0ab23b741`.
#93 admitted and #87 closed with reported end-to-end pinned-SDK evidence.
Backlog 7/15. #86 and #97 remain open. Claude reports newer local
reconciliations and cast-control results; verify remote heads before
admission. The governing template proposal is already dispatched
according to Claude's report. Do not start a duplicate.

Use current source work from lanes B, C and D, preserve attribution,
and allocate unique unadmitted capability IDs centrally. The SDK is a
qualification dependency, not a scheduling dependency for unrelated
source implementation. Report focused evidence and unrun gates honestly.
The original chain-first activation sequence is superseded by this
recommendation. No further serial precondition for independent source
development.
