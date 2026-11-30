# CI Guard application to UORust (#28)

This applies the CI Guard skill: Qortara-canonical `qortara-ci-guard`, read
at qortara-logic `6a539f0d`, whose methodology derives from Skillz `ci-guard`.
The skill's own component, `qortara_logic.correction_tools.assess_ci`, is
used for the deterministic check assessment.

**Reference point.**

| Field | Value |
| --- | --- |
| Repository | `UOR-Foundation/UORust` |
| `main` | `8ac55497` |
| Candidate | PR #78 at its exact head (see the PR's qualification comments) |
| CI provider | GitHub Actions |
| Delivered outcome | CI-03 crate artifact admission, CI-05 regeneration shadow, the C3 follow-through, measurement and protocol records |

**Inspected sources:**

- all 20 workflow files;
- the effective rules on `main` (`GET /rules/branches/main`);
- bootstrap, try-page, pages, generate and crates job and step histories;
- the 2026-11-17 to 11-30 run window;
- #66, #28 and #78.

**Not inspected:**

- billed minutes (only timestamp durations are available);
- runner image internals beyond logs;
- scheduled runs after 2026-11-28 13:44 UTC, because none ran. Every
  workflow is `active`, and the cause is not visible to the API.

## Gate baseline

The ruleset on `main` (27757277) requires a pull request: deletion and
non-fast-forward rules, 0 required approvals, extra approval for unattributed
changes, and **no required status checks**. So `bootstrap`'s full pinned-SDK
`just vv` runs on every PR and `main` push, but nothing in the ruleset makes a
red result block a merge; GOVERNANCE.md's owner-approval rule does that by
convention.

`assess_ci` on #78's head returns `NO_DETERMINISTIC_FINDINGS_NOT_ASSURED`.
Nothing required is red, stale or skipped, because nothing is required. The
same snapshot with `acceptance / ubuntu-24.04` and `…-arm` marked required
returns `CI-001 required-check-not-on-current-head REPAIR` for arm64: the PR
matrix never emits an arm64 check, so requiring it would block every PR.

`assess_ci` refuses GitHub's own check names (`acceptance / ubuntu-24.04`) as
"ambiguous or repeated", because its name rule is `[A-Za-z0-9_.:-]{1,120}`.
The names were passed as reversible slugs, with the mapping recorded. This is
reported upstream.

## Check matrix

| Check | Trigger / required? | Failure detected | Detection evidence | Observed result / head | Median (p90 where measured) | Unique coverage | Disposition |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `acceptance / ubuntu-24.04` (bootstrap) | PR, `main`, tag, merge group / not required | Any of the 9 `just vv` obligations failing in the pinned SDK | Planted defects for every gate (`TEMPLATE-VERIFICATION.md`); C3 and CI-03 plants refused locally | Success at #78's head; success on `main` `8ac55497` | Gate step 1,523 s (n=37); job 1,307–2,379 s | The only full acceptance on PRs | **KEEP**; **ESCALATE**: make it required |
| `acceptance / ubuntu-24.04-arm` | `main`, tag / not required | Native arm64 acceptance | Success on `8ac55497` (job 141579754088) | Not on PR heads | Gate 1,922 s (n=10) | Only arm64 coverage | **KEEP** on `main` and tags, as designed. **VERIFY**: post-merge arm64 failure has a recovery path but no merge block |
| Proof reuse (inside acceptance) | Same | A wrong or stale reused attestation | Key binds the SDK digest, Lean and inputs; `xtask proof-reuse` re-binds; unit-tested plants (`xtask/src/proof.rs`) | 49/49 hits, 0 misses (2026-11-20 to 11-30) | Not separable | Avoids a fresh `prismpm verify` | **KEEP**. **VERIFY**: no hosted miss has been observed, so the saving per hit is unmeasured |
| headless browser acceptance (try-page) | PR, `main` / not required | Browser, identity and frame regressions | Its own negative controls (PG-01 and others) | Success at #78's head | Job about 60–70 s; Chromium install median 27 s | Browser-only behaviour | **KEEP**. Chromium cache: **no adoption** (below) |
| devcontainer up and replay 22/22 (try-codespace) | PR, `main` / not required | Devcontainer and replay breakage | Replay of 22 cases | Success at #78's head | About 30–40 s | Devcontainer | **KEEP** |
| publish the try page | PR (skipped), `main` | Not a check on PRs | — | Skipped on PRs by design | — | — | **KEEP** |
| `generate` writers | `main` push, hourly schedule | Stale generated outputs, through `written.sh` in the gate | C3 `test-push.sh` (24 scenarios); hosted job 141579753755 red at its first refusal | Refused at GH013; red, exit 4 | 24.88 min (the post-C3 run) | Keeps outputs current; cannot land (#47) | **KEEP**; **ESCALATE** the delivery route (#47, parked) |
| crates merge (admission) | crates run | Cross-crate artifact forgery, stale or missing artifacts | CI-03, 41 tests and its plants | Not yet run on a host | Old fetch 2–5 s; jobs read about 10 s from a container | Per-crate containment | **REPAIR** (implemented in #78). **VERIFY** on a host |
| `pages` | `main` push | Site assembly, content standard, Lighthouse | Content check CS-01…11 | Red since `8ac55497`: CS-03 fold count, environment drift; the site output is byte-identical to `f128235`'s | — | Page deploy | **VERIFY**: environment drift, not a change regression. Outside this increment; recorded |
| `install` | `workflow_run` | Installers and release archives | — | Red on `f1282355` and `8ac55497`, unchanged by these PRs | — | Install paths | **ESCALATE**: pre-existing, release-adjacent (#48 parked) |

**Critical path.** For a PR it is bootstrap's amd64 acceptance: a gate of
about 25–35 minutes. The browser and devcontainer checks finish in about a
minute alongside it.

**Runner cost, measured.** All 10 post-merge runs on `8ac55497` totalled
132.65 runner-minutes. Bootstrap was 72.87, both architectures.

## Proposals

| # | Evidence | Exact edit | Benefit / confidence | Risk | Negative test | Rollback | Owner | Acceptance | State |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | Ruleset has no required checks; `assess_ci` reports not assured | Add `acceptance / ubuntu-24.04` as a required status check on `main` | Merge enforcement of full `just vv`; high confidence | A red gate blocks its own repair, so the self-blocked path below applies | A PR with a planted failing suite cannot merge | Remove the requirement | afflom (settings) | A PR with a red acceptance shows "required" and cannot merge | PREPARED: the exact ruleset payload is ready; applying it is an administrator action (this environment's GitHub proxy refuses ruleset writes) |
| 2 | C3 measured: 1 attempt and 24.88 min against 4–5 attempts and 73–77 min | — (merged, #77) | About 42 min avoided per refused run, projected | — | `test-push.sh` plants; hosted refusal observed | Revert #77 | — | Observed red at the first refusal | MERGED, OUTCOME_OBSERVED |
| 3 | Cross-crate artifact forgery reachable through `merge-multiple` | #78 CI-03 | Containment, a correctness gain; cost about +10 s per merge | The hosted path is unexercised | 41 tests and every plant | Revert #78 | administrative authorization (merge) | The first crates merge admits every built shard and refuses none wrongly | MERGED (`41525ff0`), OUTCOME_OBSERVED: 256/256 admitted, 0 refused, 0 absent |
| 4 | Directive: shadow before any suppression | #78 CI-05 shadow steps in `generate.yml` | Evidence only: no saving until #47 lets outputs land, and every prediction is FULL now | It adds about 2 API calls and one artifact per run | 40 tests and plants; nothing reads the prediction | Revert the steps | administrative authorization (merge) | Hosted receipts appear; false eligibles counted | MERGED (`41525ff0`), DEPLOYED: receipts written on two runs; prior-receipt evidence printed from the closeout change |
| 5 | Chromium: 75% of the install is required apt dependencies | None | No net benefit | — | — | — | — | — | **Not adopted** (evidence-supported) |
| 6 | The reclaim costs a median 91 s per amd64 job; shards run the SDK without it | Drop the `rm -rf` in `bootstrap.yml` | About 92 s per amd64 job, projected | Disk headroom before the reclaim is unmeasured | A planted large-disk fixture | Restore the step | afflom, through #69 (locked) | Acceptance passes with no `No space left` failures over a sample | **BLOCKED** by #69 |
| 7 | The draft-PR full gate | Draft suppression in `bootstrap.yml` | Avoids a full gate on drafts | Must keep a truthful status | Template PR #102's controls | Restore | afflom, through #69 (locked) | — | **BLOCKED** by #69 |
| 8 | 258 crates jobs; setup is 38% of their seconds | Two-crate shards | 248 runner-minutes per run, projected and not measured | Two untrusted builds share a runner, undoing CI-03's containment between them | Protocol controls 1–5 | Singleton shards | afflom | Protocol thresholds | PROPOSED; experiment unauthorized |

## Post-merge outcomes

These are the hosted runs the merges triggered by themselves. Nothing was
dispatched.

| Obligation | Run | Result |
| --- | --- | --- |
| amd64 and arm64 acceptance on `main` `41525ff0` | bootstrap 46453294287 | Both succeeded (15:41–16:20 UTC) |
| CI-03 crate admission | crates 46453294273, merge job 142130204335 | 256 shard jobs, all with lift and upload successful. Admission: **256 admitted, 0 refused, 0 absent**; the sentinel layout was as designed; the verdict passed; the receipt was kept (110,393 bytes). Rollback was not needed. |
| CI-03 overhead | the same merge job | Download 4 s, jobs read 11 s, admission 3 s: about +14 s against the old merge. The merge job took 45 s in all (before: 25–43 s). |
| CI-05 regeneration shadow | generate 46453294368 and 46474127093 | Both predicted `FULL`, since a push is `FULL` by event, and recorded `CHANGED`. Receipts were kept (764 and 766 bytes). The observe line did not show the prior receipt's evidence, so the closeout change prints it on every run. |
| Writers' delivery | the same generate and crates runs | Refused at GH013, exit 4, nothing landed, no writer repeated. This is the #47 limitation, not a regression. |
| Dependency updates (#79, `276c09fd`) | install 46474126774 | `Nix flake` (on `install-nix-action` v32.0.0), `cargo install`, `cargo binstall` and both Homebrew jobs succeeded. The packaging and release-archive jobs were red as before, which is the existing state (#58, #49, #50, #32). |
| `pages` | 46453294280 | Red with the same five CS-03 faults as before #78: environment drift, not a regression. |

**Economics.** Two outcomes are measured:
- C3: a refused generate run takes 1 writer attempt in 24.88 min, against 4–5 attempts in 73–77 min.
- CI-03: about 14 s per crates merge.

The shadow saves nothing yet, by design: nothing is skipped, and until #47
every run changes outputs. No before-and-after cohort of comparable
scheduled runs exists, because scheduled runs have not fired since
2026-11-28 13:44 UTC and the cause is not visible to the API.

## Rollback

| Change | Rollback | Trigger |
| --- | --- | --- |
| C3 (#77) | Revert `8ac55497` | A refused push reads as landed, or a landed push reads as refused |
| CI-03 (#78) | Revert the CI-03 commits of `41525ff0` (`admit_crates.py`, the rendered merge job) | A successful shard's artifact refused, or a refused artifact landed |
| CI-05 (#78 and the closeout) | Revert the three shadow steps in `generate.yml` | Any shadow step changes what the writers do, or fails the job |
| Required status (proposal 1) | Remove the `required_status_checks` rule from ruleset 27757277 | A repair PR is self-blocked and the bypass path is not acceptable |

## Findings recorded and deferred

These are not needed by an existing completion criterion:

- `gated.yml` polls for bootstrap with about 13,329 s in its poll and
  dispatch step over 7 historical jobs. That is release-adjacent (#48).
- `translator-pin` reruns after every generate run.
- The `release` workflow-name collision.

## Self-blocked CI

If proposal 1 is adopted, a PR that repairs a red acceptance needs the
owner's scoped path. That is an owner-approved substitute verification with
a recorded restoration, never a bypass of the ruleset.

## Residual risk

- Acceptance is not merge-enforced by the ruleset until an administrator applies proposal 1.
- arm64 is verified only after merge.
- CI-05's prior-receipt read is observable only from the closeout change on, and no scheduled run has yet exercised an eligible prediction.
- Producer authentication of crate artifacts is containment only.
- Generated outputs cannot land until #47 is decided.
- `pages` and `install` are red for reasons outside this increment.
