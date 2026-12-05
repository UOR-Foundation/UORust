# Consolidated admission

PR preparation packet, 2026-12-04. Status: NOT READY FOR MERGE, NOT QUALIFIED, PR NOT OPENED. The document is a submission draft and a checklist, not a gate receipt. Bind actual head/tree and fresh main base at submission. Qortara Logic defines repository governance.

## Proposed pull request

Title: reserved for final submission by owner

Base: main
Head: wip/chatgpt-accel1-sb22-preflight

### Why

Consolidate the accelerated development candidates and the integrated staging foundation into a single coordinated admission campaign rather than repeated isolated full-suite runs. Use GitHub Actions for the pinned SDK, compilation, formal proof and prospective merge ratchet; retain all mandatory gates and exact-head independent review.

### What

- 51 historical integrated SB/SC requirements + 59 registered additional candidates = 110. Three accepted equivalents SB-01→UE-21, SB-06→UE-44, SB-07→UE-45 = 113/115 source coverage; held SB-22 included as isolated proof candidate but not registered or accepted; SB-40 retired, no competing governance authority. Active scope 114; historical denominator stays 115.
- UT-02 (#45) included outside the SB/SC denominator under D-1204-30; port of aa1e352b116194737a259856315055640628a268 with exact source contexts, existing named test coverage, complete source digest inventory. Qualification and measured ratchet conditions remain open. No new exception.
- SB-44 diagnostic source signatures and generic schema identities use crate-root names, preserving exact Rust types; verify previous lift losses against fresh SDK register.
- Source identities at preparation: main f4332bf073b45ec8c9fda44ca98deff353cdb37f; staging ce94310203642d2c61267ab0002bd4d0ad925c26; prior combined source e9aed2059914b2ce1c4e80a4ea1c7390e692ac63. Prior combined is 121 ahead/0 behind staging, 528 ahead/0 behind main. Recompute at submission.
- Prior branch audit: 12 of 17 ChatGPT implementation branches tested have their tips as ancestors. Divergent SB-43 final control hunks already present; SB-44 root qualifications applied in this successor; SB-46 and SB-52 have adapted rooted and historical implementations in cumulative, not byte-identical to diagnostic branches; SB-80 primitive-owner alternate still requires proof-custody reconciliation. Two surgical branches and three C47 development tips are ancestors. Do not merge obsolete branches wholesale or imply all divergent handoffs are verified equivalent. #11 and #45 are open and must not be closed before their actual scope/acceptance reconciliation.

### Required before admission

- [ ] Reconcile SB-22 exact semantic equivalence and unchanged proof obligations, then register normally if accepted. Retain old UE-17 controls, no copied verdicts.
- [ ] Reconcile SB-25/SB-36/SB-80 against D-1204-31 and existing `mir::int::helper` proof; no waiver. D45-3 sized-stack and D45-6r closed kappa implementation and named controls are located in the combined source; actual qualification remains required. Reconcile #68 finite implementation/provider dependencies. Historical ledgers contain stale status; use recorded decisions plus current exact evidence. Do not treat open scope or provider obligations as complete.
- [ ] Qortara native governance checks and receipts (runtime available, owner-confirmed); repository root architecture owner coverage currently NOT_ESTABLISHED, no inferred authority. Apply real runtime policy; no fabricated native receipts.
- [ ] Canonical generator outputs: current model has 111 SB/SC + UT-02 entries; 58 of these are absent from checked-in CONFORMANCE.md. Missing entries: UT-02, SB-45, SB-47, SB-49, SB-82, SB-64, SB-65, SB-67, SB-81, SB-50, SB-69, SB-75, SB-30, SB-31, SB-46, SB-73, SB-74, SB-76, SB-52, SB-36, SB-80, SB-89, SB-86, SB-96, SB-62, SB-94, SB-48, SB-34, SB-51, SB-53, SB-54, SB-66, SB-70, SB-71, SB-77, SB-72, SB-60, SB-61, SB-93, SB-25, SB-26, SB-29, SC-01, SB-83, SB-90, SB-84, SB-85, SB-95, SB-92, SB-91, SB-97, SB-98, SB-99, SC-08, SC-02, SC-12, SC-07, SC-13. This is a known stale-output blocker, not a reason to hand edit generated files or waive gates. Run generation on isolated branch with approved allocation, bind exact generated successor, resolve errors. SDK image locked; use canonical scripts/ci/sdk.sh and generation workflow. No shared staging/main write.
- [ ] Execute targeted SB-22 positive/adversarial tests and full host checks including twice library suite, fmt, clippy, conformance. Run complete `just vv`, strict UE-16/UE-18/VR-01 and current-main comparison, certified planning/export and applicable AMD64/ARM64 gates at bound revision; preserve Q1–Q22 and re-run invalidated evidence on changes. PR automatic bootstrap runs AMD64; PR certified workflow runs only prospective merge ratchet, NOT generation or certified export; these require approved isolated execution. Do not plan for a known red initial PR as if it will merge unaided.
- [ ] Final PR head must have no CI-skip directive. Re-read branch protection/required checks and current main; no prior PR head is an approval. One admission PR, no 59 separate PRs; remediation commits stay on the same branch. If policy requires integration/accel-1 as admission source, explicitly authorize its fast-forward to the accepted candidate before opening; do not write it implicitly.
- [ ] Independent Codex review and eligible accountable-owner approval, no auto-merge or branch bypass without applicable authority. Record Q11 sequencing exception in PR.
- [ ] Release containment: both main and candidate workspace version are 0.4.0 and v0.4.0 exists; nevertheless release-bump.yml observes green main and can bump version, and release-tag.yml can tag and dispatch release when that new version has no tag. Before merging, establish an authorized effective release hold/approval arrangement so dedicated Windows Q11 can run on resulting main before release; do not silently disable or alter existing release policy. #85 remains open until actual native evidence. Post-main ARM/Pages, Q9/Q10/Q14, Q21/Q22 and applicable release/install verification remain separate obligations.

No PR opened, no hosted dispatch, no generated-output edit, no merge or release. Existing mandatory qualification sequence in accel-1-qualification-ledger.md and accel-1-sb22-preflight.md prevails; this packet does not grant approval. 

### Static readiness delta (2026-12-04)

The current D45-3 test used an unconditional Unix symlink; the immutable fixture is now copied without symlink privileges, preserving cross-platform test execution. The SB-22 direct emitter positive case now uses actual scoped tuple projections and a strict old-state guard rather than free stand-in names. No Rust or SDK execution claimed. Integer-helper source function is identical to main and staging; its proof context changed, so fresh actual proof and unchanged frontier obligations under D-1204-31 remain mandatory. The Qortara connector host-capability projection (request 33f0e233-0f42-47df-9341-846a556ea72a) reports native runtime available from owner-confirmed input; it explicitly does not authenticate host execution or authorize writes. Retain native governance receipts separately.

## Documentation and Pages

See docs/plans/documentation-pages-readiness.md for exact source custody and README Architect Gold UPLIFT/VERIFY preparation. The Pages fix is included; source and public documentation must be verified against the final generated revision. Preserve template-owned governance and upstream component documentation. Do not claim deployed Pages or Gold acceptance without actual evidence. The PR title is reserved for submission and must not appear in preparation records.

## Exact CI routing and admission hazards (2026-12-04)

Inspected at 451d4a524e6695154fd223ed280a6d3b1da18d12, main f4332bf073b45ec8c9fda44ca98deff353cdb37f. This is static route evidence, not a run receipt. Preserve the one-PR strategy; do not dispatch or open the PR under this preparation record.

| Stage | Existing route | Stop / evidence condition |
|---|---|---|
| Source preflight | Authorized pinned SDK host, targeted SB-22 and integer-helper proofs, native Qortara receipts | No registration or source freeze before D-1204-29/31 are satisfied |
| Regenerate | `scripts/ci/sdk.sh 'just generate'` or authorized non-main `generate.yml` dispatch with `export=true` | Bind actual main/head/tree; capture generated diff and successor; no hand-written generated output |
| Certified export if needed | `certified.yml` with `land_branch=true` on isolated branch; branch land dispatches generation again | Exact plan, shard/artifact custody, certified sync, rebind successor; no copied verdicts or relaxed ratchet |
| Full SDK acceptance | `bootstrap.yml` workflow_dispatch on bound candidate, AMD64 and ARM64; executes `just vv` | Both architectures green; retain strict base-bound UE-16/UE-18/VR-01 separately |
| Certified differential/fixpoint | `just certified-gate target/certified-gate` twice per architecture on authorized exact-revision SDK hosts | Branch export does NOT run main-only certified gate/agree; collect actual four results and matching kappa before claiming Q6 |
| Product Pages preview | Run existing build/identity/content/Lighthouse/screens steps in an isolated nonpublishing host | `pages.yml` dispatch itself can deploy from a non-main branch; do not dispatch it for preview. PR try-page is not the full product Pages gate |
| One admission PR | Automatic AMD64 bootstrap, certified pr-ratchet, package smoke and browser/codespace checks | Require exact prospective merge and all applicable governance gates, current base, independent review, accountable-owner approval |
| Main / release | Main AMD64/ARM64, actual Pages, Q9/Q10/Q14, Q11 Windows, C47/provider evidence | Establish release hold before admission; no release until Windows and applicable release gates pass |

### Stop conditions newly confirmed from the workflow source

1. **Generation branch push risk.** The candidate changes eight workflow files relative to main. `merge-main.sh` constructs a first-parent-main merge; `push-branch.sh` explicitly diagnoses a possible GitHub workflow-token refusal for that shape. A generator run can finish expensive SDK work and still fail to publish its successor. Do not split the admission into a preliminary workflow PR or grant a broader workflow token without owner authority. Prefer an authorized isolated SDK checkout with an authenticated, lease-checked successor push on the same candidate branch; verify generated paths and actual head. If the hosted route is chosen, confirm write authorization for this exact shape before allocation; on refusal preserve evidence, do not rerun blindly. Its automatic export trigger is based on UE-18 uncertified growth, not every outstanding proof obligation. A moved branch can exit without landing; a green workflow alone does not prove successor custody.
2. **Provider checks are weaker than the complete governance contract.** Active repository ruleset 27757277 (Default Main) requires strict current-base status `acceptance / ubuntu-24.04`; required approving review count is zero, code-owner review is false, and admin/role/team bypass entries exist. The ruleset does not itself enforce the independent review, owner acceptance, certified ratchet, ARM/certified or native governance evidence in this packet. Do not enable auto-merge based only on the enforced provider check; verify all applicable gates explicitly. No ruleset change requested or made. Other provider settings and inherited policy remain unverified.
3. **Pages publication hazard.** `pages.yml` runs on main push or manual dispatch; its build is conditioned on repository identity, not main ref, and deploy depends only on build. The separate `try-page.yml` PR browser acceptance is not full product Pages validation. Preview with the existing steps in a nonpublishing SDK/browser context; verify actual deployment separately after main. Do not call the production workflow as a preview or edit the trust root to obtain one.
4. **Release containment remains open.** The observed repository ruleset list contains only Default Main; it does not establish protected tag/release controls or a release hold. `release-bump.yml` observes green main and `release-tag.yml` can tag a new version. Verify an authorized effective hold, including scheduled and manual paths, before the admission merge; do not assume an existing version tag protects a later cadence bump. Provider controls and C48 remain open.

Observed open PRs at this inspection: #11 and #45, neither uses the candidate branch. Retain both until their actual scope is reconciled and admitted. #68 C47/C48/C49/C50/C51/C58/C84/C96 remain separately evidence-bound; no administrative closure or claim that all are source-only premerge blockers. Preserve the issue's distinction between critical admission obligations and separately authorized distribution/provider outcomes. Qortara runtime availability is owner-confirmed; no native receipt has been obtained in this round. No Rust/SDK, certified, Pages or provider delivery evidence generated here.
