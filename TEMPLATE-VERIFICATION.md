# Template repository verification

This repository's `just vv` instantiates the universal verification policy in
`VERIFICATION.md` for the template itself, which is a Prism application: the
template contract checker in `app/`.

| `just` recipe | Enforces | ID classes |
| --- | --- | --- |
| `just fmt-check` | the diff is reviewable | --- |
| `just model` | R1, R4, R5 and the bootstrap trust root, in one `xtask validate` | `CM-01` |
| `just template-check` | immutable SDK selection and template drift, checked by the SDK | --- |
| `just lint` | Clippy at `-D warnings`, every target, every optional feature | --- |
| `just test` | the workspace suite, including the R3 meta-gate | `CM-02`, `CM-03` |
| `just deny` | R6 over the dependency graph | --- |
| `just app` | the Prism application: LexLean format and lock, then `prismpm verify`, which builds the holo and checks it | `SM-01`, `SM-02` |

Each check runs once per `just vv`. `just bdd` runs only the meta-gate while a
scenario is being written; `just test` already includes it.

The register holds UORust's claims (`SM-01` to `SM-04` for its own model,
and the engine's rows), so the meta-gate checks real rows, real scenarios and
real tests. It becomes an error as soon as an ID, scenario, or test is added
without the other two.

## Planted defects

| Gate | Planted defect | Result |
| --- | --- | --- |
| `check-model` | `CONFORMANCE.md` disagrees with the register | rejected |
| `audit-deferral` | a deferral marker in a crate and in the gate's own source | both rejected |
| honesty meta-gate | an ID with no test | rejected |
| `self-model-check` | a hand edit of a generated module (a stakeholder renamed in `app/src/Architecture.lex.tex`) | rejected |
| `self_model_sm_01` | a route dropped from `app/src/Routes.lex.tex`, or a vector of `model/routes.toml` missing from the application | both rejected |
| `prismpm verify` | an acceptance vector set without the exact guest-allocation boundary | rejected (PP2009) |
| UE-18 ratchet (`the_hand_written_translator_only_shrinks_ue_18`, `just ratchet`, the pre-commit hook) | a register with one more uncertified translator function than its parent's (`a_grown_translator_is_refused_ue_18`; in `certify`, a new residue function and a certified function whose κ changed) | rejected, naming `uorust::mir::lower::planted: residue (mir): mir::Rvalue::Use` |
| UE-18 differential and fixpoint (`certify agree`, `just certified-gate`) | a hand-written output one byte apart from the certified one's (`the_differential_refuses_one_byte_apart`) | rejected, naming both κ |
| UE-18 certified sources (`certify sync`) | a package source whose SHA-256 is not the one the bundle's result records | rejected |
| UE-18 certified dispatch (`certified!`, `--cfg=uorust_lift`) | a hand-written body whose certified dispatch the lift reads (`the_lift_reads_no_certified_dispatch`) | rejected: the dispatch statement is left out of the lifted syntax |
| `audit-bootstrap` | a floating/copied action, mutable SDK tag, changed universal file, narrowed boundary, shallow/credential-retaining checkout, copied project renderer, omitted standards lock, acceptance bypass, deploy-job signing privilege, incomplete release lifecycle, or a bootstrap that drops a native architecture from main or tags, cancels or replaces a main run, or skips runs by path, condition or matrix exclusion | all rejected |

`audit-deferral` reads every crate and `xtask`, including itself. Its token
construction therefore cannot exempt the very gate in which a deferral could
otherwise be hidden.

## One pull-request run, complete native coverage on main and tags

Every instance inherits this bootstrap. Before this change, each pull request
and each main push ran the complete `just vv` on both native runners, and
nothing cancelled a superseded pull-request run. Those runner minutes are
shared across the organization (UOR-Foundation/PrismPM#187). Repeating a
deterministic gate on the same inputs adds time, not evidence
(UOR-Foundation/PrismPM#210, UOR-Foundation/prism-code#25).

A pull request now runs the complete gate once, natively on amd64, and a newer
push to the same pull request cancels its older run. Every main push and every
tag runs the complete gate on both native architectures. Each non-pull-request
run has a concurrency group of its own. GitHub keeps at most one pending run
per group, so a shared main group would replace a queued commit's run before
it produced a verdict. The pull request's arm64 evidence therefore arrives on
the merge commit, before any tag of it publishes.

`native_coverage_is_complete`, part of `audit-bootstrap`, keeps that saving
sound. It requires the main and tag triggers, one of exactly two runner
matrices, and either no concurrency or exactly the pull-request-only
cancellation. The two admissible matrices are both architectures on every
event, or amd64 on pull requests and both elsewhere. The gate also rejects job
conditions, `continue-on-error`, matrix inclusions or exclusions, and path,
branch or tag filters.

The new test, `dropped_native_coverage_plant_is_rejected`, failed against the
previous workflow bytes: `assertion failed: native_coverage_is_complete(bootstrap)`.
It passes against the changed workflow, and rejects eight planted defects:
- arm64 removed from main and tags;
- the two matrix legs swapped;
- the tag trigger removed;
- unconditional cancellation;
- one shared main group;
- a `paths-ignore` filter;
- a job condition that skips arm64;
- a matrix exclusion of arm64.

Running both architectures on every event without concurrency stays
admissible, because it is stronger than the policy.

All 15 `xtask` tests, including both invoked Node cases, passed with the pinned
Rust 1.97.1 on `x86_64-pc-windows-gnu`, locked. Formatting passed, and
all-target Clippy with warnings denied passed for `xtask`. These ran outside
the SDK image, because no Docker host was available. Workspace Clippy on that
target also reports `result_large_err` in `repo-model` on unchanged `main`; it
is not part of this change. The change's own pull-request run on GitHub
evaluated both expressions and started exactly one job,
`acceptance / ubuntu-24.04`. That job then stopped before the gate, as every
template run does, because the template commits no `prismpm.lock`. The main,
tag and cancellation behavior have not yet run on a hosted runner.

## Platform-indexed SDK bootstrap

The `/2` SDK lock renderer delegates index and inventory validation to the
SDK-owned `platform-lock.mjs` helper. Transport extracts inventory and standards
files from each exact `linux/amd64` and `linux/arm64` image child using Docker
without executing the foreign architecture. The template native audit compares
the detected platform's complete inventory and bytes; the legacy `/1` branch
keeps its original exact comparison.

All 10 template `xtask` tests and all-target Clippy passed, locked and offline,
inside the existing PrismPM SDK as UID 1000. The new negative test rejects a
swapped native inventory, missing platform, and legacy architecture drift.
Shell and Node syntax checks passed. An isolated ignored Cargo target was used
because older root-owned fingerprints prevented reuse of the default target;
those unrelated artifacts were not changed. These focused tests do not claim
the template's full `just vv` has accepted an unpublished candidate SDK. A real
immutable multi-platform candidate and policy-input commit are still required
before generating and committing the new locks.

The initial standards binding adds two executable Node cases, also invoked
by the ordinary `xtask` test suite: absent and matching locks preserve the
exact supplied bytes; a differing existing lock is rejected without changing
it. The complete 11-test `xtask` suite, all-target Clippy and shell/Node syntax
checks passed inside the SDK as UID 1000. This is byte-binding evidence, not a
claim that the project has adopted or conforms to every referenced standard.

## Private Buildx state with read-only credentials

Foundry bootstrap run `35104180230` failed on both runner architectures before
the repository gate: Buildx tried to create `.docker/buildx` inside the
read-only credentials mount. The exact amd64 SDK candidate
`ghcr.io/uor-foundation/prismpm-sdk-candidate@sha256:c2e0e50437e13d9b2e382d3af4ae7a962b469721b9b80f14f215d9254e8ed78f`
reproduced `mkdir /tmp/prismpm-home/.docker/buildx: read-only file system`
under UID 1000, with network disabled, an empty test-only credentials file
mounted read-only, the socket's group, and the same private `/tmp` tmpfs.
No owner credentials were read or mounted.

With `BUILDX_CONFIG=/tmp/prismpm-buildx` and `umask 077`, actual `docker buildx
version` and `docker buildx inspect --bootstrap` passed. The state directory
was mode 0700, credentials stayed read-only and byte-identical, and no state
was created inside the credential directory. The default Docker driver was
inspected; no builder was created, selected, or removed. The disposable
container's state vanished when it exited. This is native amd64 execution,
not a claim that the updated hosted ARM job has already passed.

The native guard's planted missing-state regression failed before the fix.
It now rejects missing/duplicate configuration, paths inside either the
credentials directory or its parent, missing tmpfs and permissive creation.
An additional real-workflow mutation pair reproduced that the initial guard
accepted an appended `umask 022` before Buildx and a `umask 077` moved after
inspection. Both now fail: the scoped container-script check requires exactly
one umask directive, exactly 077, before its first Buildx command. The final
12-test xtask suite, both invoked Node tests, formatting and Clippy passed
again; the actual Docker workflow was already correct and remained unchanged.
All 20 workspace Rust tests (including all 12 xtask tests), both invoked
Node tests, locked offline Clippy, all-features/all-target checks, formatting,
model comparison and YAML/embedded-shell syntax passed under that exact SDK.
The YAML check used the SDK's existing `js-yaml`; no tooling was installed.
Raw RED/GREEN logs are retained under `target/template-buildx-*`.

The template remains unbound: these component checks do not replace its
required complete `just vv`, accept a production SDK, or waive universal
policy. Downstream repositories must receive the changed workflow and policy
through their normal reviewed template update.

## SDK-owned dependency maintenance

Dependabot uses canonical JSON-form YAML, checked structurally by
`audit-dependency-updates` within `audit-bootstrap`. Duplicate keys, malformed
values, missing or broader exclusions, and disabled maintenance are rejected.
Only the SHA-pinned `UOR-Foundation/PrismPM/action` and byte-bound
`.github/workflows/bootstrap.yml` use the reviewed SDK/template update flow.
Other Actions and Cargo dependencies retain their weekly schedules and groups;
both now request Conventional Commit prefixes.

GitHub documents [dependency ignores and path exclusions](https://docs.github.com/en/code-security/reference/supply-chain-security/dependabot-options-reference).
The upstream [SHA-pinned subpath parser](https://github.com/dependabot/dependabot-core/blob/dc25739e082c6d97399b476ad4eb06b5559895e7/github_actions/lib/dependabot/github_actions/file_parser.rb#L148)
confirms the exact action dependency name. The existing SDK's `js-yaml` 4.3.2
independently parsed the configuration and preserved the prior schedules and
groups; this inspection is not a new SDK API or general YAML conformance claim.

The previous configuration failed the new gate. A canonical broad `*` ignore
also failed the actual command; restoring the exact action passed. Negative
tests cover omitted/wrong/extra exclusions, disabled or duplicate ecosystems,
removed Cargo coverage, altered scheduling, and duplicate JSON keys.
The byte-wise SHA formatter preserves exact empty-string and `abc` digests
with unchanged sha2 0.10.9; the same correction fixes sha2 0.11 compilation in
the separately verified Foundry dependency update. No dependency was changed
here. Logs are retained under `target/template-dependabot-*` and
`target/template-maintenance-*`.

In the exact native AMD64 SDK above, all 22 workspace Rust tests and both
invoked Node tests, formatting, Clippy, all-feature/all-target compilation,
model/limit/deferral audits and dependency checks passed. Full `just vv`
passes the new policy check, then rejects the template's existing absent
`prismpm.lock`. No universal policy bytes changed or release gate was waived.

## Each check once, and the R3 scaffold

`just vv` used to run `check-model` and `audit-bootstrap` twice (once in
`template-check`, again inside `xtask validate`), the `repo-conformance` tests
twice (`test`, then `bdd`), and the workspace through two compilers that differ
only in features (`lint` at the default features, then `features`, a
`cargo check --all-features`). Repeating a deterministic check on the same
inputs adds time, not evidence. Now `model` is the one `xtask validate`,
`template-check` is only the SDK's two checks, `lint` is Clippy with
`--all-features` (so an optional feature is still compiled, with its tests, and
now also linted), and `test` compiles the default features. Every Cargo
invocation passes `--locked`, so no part of the gate can resolve a dependency
the lock does not name (R6). The `cargo vv` alias, which ran `xtask validate`
and so was not the gate its name claimed, is removed.

`cargo xtask new-capability <ID> <level> <suite> <statement>` (`just
new-capability`) writes the register row, the tagged scenario and a test named
`<suite>_<id>` that fails until the capability is built, then regenerates
`CONFORMANCE.md`. Its tests run the honesty meta-gate on a scratch copy of the
register: two scaffolded capabilities leave it clean, and a lowercase ID, a
missing hyphen or number, an unknown level, an uppercase or path-escaping
suite, an empty or two-line statement, too few arguments and a duplicate ID
are all refused with the register byte-identical and no suite file written.

On a copy of this repository, `just new-capability CX-01 build parsing ...`
produced files that passed `cargo fmt --check` and all-feature Clippy, and
`cargo test` then failed exactly at `parsing_cx_01`, as R3 requires. The 18
`xtask` tests, all-target all-feature Clippy, formatting and `audit-deferral`
passed with the pinned Rust 1.97.1 on `x86_64-unknown-linux-gnu`, locked,
outside the SDK image; the SDK checks run in the pull request's bootstrap job.

## UORust's route table

`app/` is UORust's own Prism model. Its application, modeled in
`app/src/Routes.lex.tex` on the `prismpm/text-application/3` profile with a
workbench (`app/src/Guide.lex.tex`, `app/src/Frame.lex.tex`), is the route
table of `model/routes.toml`: a request is one Rust fact's kinds, one per line,
and the answer is the one route they all name, `refused unknown-fact`,
`refused ambiguous`, or `error` for an empty, oversized, non-UTF-8 or
blank-line request. The theorems `routeTableIsTotal`, `routeFactsAreDistinct`,
`routeTableRefusesAmbiguity` and `routeIndexesArePositions` are decided over
the whole table. `self_model_sm_01` and `self_model_sm_02` read the model as
text and hold the table, `routeOf`, the acceptance vectors and the theorem
statements to `model/routes.toml`.

Constraints met on the way, each a refusal of the pinned SDK: a request of
exactly `guestAllocationMaximum` bytes must be a vector (PP2009); a text/3
command line needs an outcome named `error`, and the workbench purpose must
equal its description; generated code refuses a `List` used as an
intermediate value and a static list constant on the runtime path, so the
table is answered by an `if` chain (`routeOf`) and the list (`routes`) serves
the theorems; generated Rust has one namespace, so no two definitions share a
name across modules; and every definition states its exact axioms.

Locally, in the locked SDK: `lexlean verify --all` verifies all 19 modules,
including every decide theorem, and `prismpm --project app check` passes with
every facet (PP2012, PP2014 to PP2022, PP2101). `prismpm --project app verify`
builds and replays the holo and then stops in the SDK's pinned Hologram
oracle (`PP5301: attached portable View asset closure/order is not
canonical`): the oracle expects a View of exactly `app.css`, `app.js` and
`index.html`, and the SDK's own build attaches the brand files beside them.

## Prism accounts: the remembered passkey

The sign-in page (`identity/id.mjs`) remembers which passkey this device last
signed in with, so the browser asks for that one and skips its chooser, and
it names the device's authenticator ("Secured by Windows Hello"). The hint
must never decide that a device has no passkey: if it could, someone with an
account whose remembered passkey was removed would be sent to Create account
and end up with a second account.

| Gate | Planted defect | Result |
| --- | --- | --- |
| `npm run test:identity`, "a remembered passkey that is gone asks for any passkey, never straight to a new account" | the branch that forgets a remembered passkey which did not answer, removed from `run()` | rejected: `locator.waitFor: Timeout 10000ms exceeded` waiting for `#go-label` to read `Sign in`; restored, 20 of 20 pass |
| `npm run test:identity`, "a click the bar is redrawn under still opens the panel" | the frame before this fix, which opened the panel it was clicked on even after the bar was redrawn (found on holo-search: a first click right after load did nothing) | rejected: `not ok 2`, waiting for `#account-panel:popover-open`; fixed, 21 of 21 pass |
| same test, after the account panel became a centred dialog and the button reads "Continue with Windows Hello" | the same branch removed again | rejected: the button read `Create account` where `Continue with Windows Hello` was required; restored, 21 of 21 pass |

## The workspace page

The standard page became the workspace: a header row, the app's surface
beside a rail for its result, actions and history, and a spec that opens
beside the window (the frame's window and bar narrow by `--prism-aside`)
and loads only when opened. Plain dark replaced immersive as the default
theme. The page gates were run on three apps built with these files, as
`frame-sync.mjs --pin` gives them (Leap year, Luhn check, Legal chess, each
with its own holo and LexLean source):

| Gate | Result |
| --- | --- |
| `node bootstrap/screens.mjs site screens`, six size classes in three themes, the spec open and closed | every class passes in every theme, all three apps |
| `lhci autorun`, three runs each | 100 in all four categories, CLS 0, LCP about 1.21 s; 105 KiB (Leap year, Luhn) and 122,701 of 122,880 bytes (Legal chess, whose live page was already within 1 KiB of the budget) |
| `npm run test:identity`, `npm run test:try` | 21 of 21, 1 of 1 |

The screens gate's new check, that the workspace fits the screen, was first
written as "the page does not scroll". A planted defect showed it could not
fail: the page hides its overflow, so a workspace taller than the screen is
cut off rather than scrolled.

| Gate | Planted defect | Result |
| --- | --- | --- |
| `screens.mjs`, the workspace fits the screen (scroll only) | `main` made 4 rem taller than the screen | passed: the defect went unseen |
| same, checking that `main` ends inside the screen and holds its content | the same 4 rem | rejected in all 18 cases: `the workspace does not fit the screen: the page would scroll or cut it off`; restored, the three apps pass |

Lighthouse found two more before the change was done: the display's type
shrank once the script set its width (CLS 0.009 on Luhn check, fixed by
setting the first width in the hashed stylesheet), and `app.mjs` crossed the
unminified-JavaScript allowance (2,458 bytes against 2,048, fixed by moving
the spec into `site/spec.mjs`, loaded on first open, and shortening comments).

## A newer frame may add a file

`frame-sync.mjs --pin` judged a target commit's lock by this checkout's own
frame list, so the first frame to add files (`site/spec.css`, `site/spec.mjs`)
could not be pinned by any app that had an older script. The target is now
judged by its own frame: its `frame-sync.mjs`, matched to its lock, names the
files, read as text and never run, and each must sit under `bootstrap/` or
`site/` (or be `lighthouserc.json`). `--check` is unchanged. Run against real
commits and against mirrors served with `PRISM_TEMPLATE_RAW`:

| Case | Result |
| --- | --- |
| the old logic with the old fourteen-file list pins `128d80d` | refused: `frame.lock at 128d80d… is not a prism/frame-lock/1 lock of this frame` (the defect) |
| the new logic with the old list pins `128d80d` | pinned; `--check` then passes, 16 files |
| the new logic pins back to `76bdeb0` | pinned; `site/spec.css` and `site/spec.mjs` reported as no longer part of the frame |
| a mirror serves `site/app.mjs` with one line added | refused: its digest against the lock's; nothing written |
| a mirror's lock names a file its frame does not | refused: the lock's list against the frame's; nothing written |
| a mirror's frame and lock both add `.github/workflows/x.yml` | refused: `names files outside the page`; nothing written |
| an untouched mirror | pinned |

## Browser acceptance and authoritative frame provenance (SM-07)

The site frame is byte-locked to an immutable `UOR-Foundation/template` source
commit in `frame.lock`; the matching source pins the acceptance-result validator
alongside its Worker and page entrypoints. The `SM-07` suite checks that failed
vector identities remain visible, invalid results are refused with three stable
codes declared in `model/browser-acceptance-diagnostics.toml`, and private
request buffers are not forwarded to the display. Its Rust conformance test
invokes eight Node cases through the complete `just vv` workspace gate.

The Pages workflow must still complete on merged main to establish deployment.

### SM-07 planted-defect and restored control

The non-vacuity oracle is the `require_complete_tap` function in
`crates/conformance/tests/browser_acceptance.rs`. The same test first
executes the real eight-case Node acceptance suite, then plants two defects
**in its actual TAP output** before testing the unmodified result:

| Plant | Input mutation | Required rejection |
| --- | --- | --- |
| Skipped tests | Replace the real `# pass 8` and `# skipped 0` summaries with `# pass 0` and `# skipped 8` | `SM-07: invalid TAP summary for pass` |
| Missing required case | Rename the actual `worker preserves a zero-failures result` subtest | `SM-07: required test identity was skipped, removed, renamed or repeated` |
| Restored control | Use the unmodified Node test transcript | Exactly eight named tests; `tests 8`, `pass 8`, `fail 0`, `cancelled 0`, `skipped 0`, `todo 0`; `require_complete_tap` accepts |

**Reproduction/acceptance command:** `cargo test --workspace --locked`,
invoked by the locked-SDK `just vv` gate. The two planted cases are expected
to return `Err` and the restored input must return `Ok`; the Rust test
fails if any negative plant is accidentally accepted or if the clean
transcript is rejected. This is an embedded negative-control check rather
than a separate intentionally red PR workflow. The exact-head hosted
bootstrap run is the execution receipt; until that run passes, these
remain source-level expected results, **not verified hosted outcomes**.

## Script suites inside the acceptance gate

Every Python and shell test suite under `scripts/` now runs under `just vv`
through `script_suites_pass` in `crates/conformance/tests/ci.rs`. Suites are
discovered with `git ls-files` glob pathspecs, so a new suite runs without
editing the test. A suite is refused when it exits non-zero, runs no test,
skips one or reports an expected failure (`verdict`), and every discovered suite
must lie inside the factory's `test` obligation, judged by the factory's own
`graph.covers` (`uncovered`). `factory_closure_holds` runs
`prism-factory/graph.py reads`, which refused on `28926f95` because SM-07 reads
`bootstrap/acceptance-result.test.mjs` without the obligation declaring it; the
obligation now declares that file, the three site modules it loads,
`scripts/release/` and `scripts/self-model/`, and the factory's text and
certified bundle were regenerated in the SDK image by `prism-factory/README.md`,
"Changing the graph" (`just factory-model` passes).

The node suites `try/test.mjs` and `identity/test.mjs` drive Chromium through
Playwright, which the SDK image does not carry; they stay in `try-page.yml`.

### Planted defects and restored controls

Run in the pinned SDK image, each with
`cargo test -q --locked -p repo-conformance --test ci <test>`:

| Plant | Check | Result with the plant | Restored |
| --- | --- | --- | --- |
| First `assertEqual` in `scripts/release/test_platforms.py` inverted | `script_suites_pass` | refused: `scripts/release/test_platforms.py: the suite exited non-zero` (`FAILED (failures=1)`) | passes |
| `prism-factory/graph.toml` as on `28926f95` | `factory_closure_holds` | refused: `test reads bootstrap/acceptance-result.test.mjs (crates/conformance/tests/browser_acceptance.rs:56) without declaring it` | passes |
| `"!scripts/release/"` added to the `test` obligation's inputs | `script_suites_pass` (coverage step) | refused: `suites outside the factory test obligation` | passes |

The planted-output unit tests `verdict_accepts_only_a_suite_that_ran_and_passed`,
`stale_names_exclusions_that_no_longer_exist`,
`judge_coverage_refuses_a_run_it_cannot_trust` and
`uncovered_follows_the_factory_rule` cover each refusal without a live failure:
a non-zero exit, no or zero `Ran` count, `OK (skipped=1)`,
`OK (expected failures=1)`, a cross-kind summary, a stale exclusion, a coverage
run that stops early (`checked 1` for 8) or over-counts (`checked 9` for 8), and
an `!` exclusion.

### Review follow-up: suites run elsewhere, and the closure's view

Two gaps found in review are closed. First, the three suites `vv` runs through
another test were held only to their exit status. CI-01 now judges
`test_pr_stage.py` through `verdict`, and that suite's nested run of
`test_change_impact.py` checks the `Ran` count and an exact `OK` summary.
`test_pages_identity.py` already refuses an incomplete run itself
(`complete_result`), as `test_obligation_plan.py` (CI-02, from `main`) does. Second, the factory runs the `test` obligation in a
closure that holds only its inputs, where a suite outside them was absent
rather than refused. `scripts/ci/suites.txt` lists every suite and lies in an
input; `script_suites_pass` refuses the list when it and the tree disagree
(`inventory_diff`, with a planted-output unit test).

| Plant | Check | Result with the plant | Restored |
| --- | --- | --- | --- |
| `scripts/release/` removed from the index, as in a closure without it | `script_suites_pass` | refused: `listed, not in this tree: scripts/release/test_platforms.py`, `…/test_qualify_tag.py` | passes |
| `scripts/release/test_platforms.py` dropped from `scripts/ci/suites.txt` | `script_suites_pass` | refused: `in this tree, not listed in scripts/ci/suites.txt: scripts/release/test_platforms.py` | passes |
| One test in `scripts/ci/test_change_impact.py` skipped | `trusted_change_impact_classification_ci_01` | refused: `AssertionError: 'OK (skipped=1)' != 'OK'` (nested check) | passes |
| One test in `scripts/ci/test_pr_stage.py` skipped | `trusted_change_impact_classification_ci_01` | refused: `summary Some("OK (skipped=1)") is not exactly OK` | passes |

## Removing an upstream.toml patch row keeps the gaps (OPS-03)

`scripts/ci/upstream.py` `frame_pin` split `upstream.toml` on `\n[[patch]]\n`
and dropped the matching chunk, so removing the last patch row also removed the
comment and both `[[gap]]` tables after it (3117 bytes of the file at
`28926f95`), and `scripts/ci/repin.py` `drop_rows` dropped a comment that
precedes the next table. Both now call `scripts/ci/upstream_rows.py`
`without_patch`, which removes a row by lines from its header, keeps the
preamble and every comment that precedes a table, and refuses (`ValueError`)
any shape its line rule cannot handle, checked by parsing the result with
`tomllib`. `upstream.py main` reads `doc.get("patch", [])`, so a file with no
patch rows left runs.

`scripts/ci/test_upstream_rows.py` (12 cases, run by `script_suites_pass`)
reads only the committed snapshot `scripts/ci/fixtures/upstream.toml` or inline
fixtures. Planted defect: with `without_patch` replaced by the old split, the
suite fails 7 of its cases, among them
`test_last_patch_keeps_gaps_and_their_comment` (the gaps lost),
`test_only_remaining_patch` and `test_main_with_no_patches_acts_on_none`
(`KeyError: 'patch'`); with the new rule all 12 pass
(`python3 -I scripts/ci/test_upstream_rows.py`: `Ran 12 tests`, `OK`).

## Gate scanners that stopped refusing (GATE-01..04)

Four source-reading gates could pass on the defect they exist to catch.
`names_id` (`crates/conformance/src/meta.rs`) needs the `_` boundary before an
ID's slug, so `due_1` no longer discharges `UE-1`. `test_names_in`
(`crates/conformance/tests/bdd.rs`) no longer counts ignored, `cfg_attr`-ignored
or conditionally compiled tests, tests in a `cfg`-gated inline module or file,
or tests in fixture crates; a module gated in another file is not followed
(GAP-GATE-02 stays partly open for that case). `uses_reference` and `floats`
(`xtask/src/bootstrap.rs`) read the list-item form `- uses:` with any
whitespace after the dash. `effective_lines` (`xtask/src/audit.rs`) ends a
`#[cfg(test)]` item at its own terminator by kind (field, match arm or item),
so `#[cfg(test)] mod generate;` no longer hides the shipped code after it.
On the real tree the census drops 19 fixture-crate names and every registered
ID still has its test; no newly exposed shipped line names an unsanctioned
error; every workflow action is pinned.

Run in the pinned SDK image (`cargo xtask validate` passes on the real tree):

| Plant | Check | Result with the plant | Restored |
| --- | --- | --- | --- |
| `names_id` reverted to `name.ends_with(slug)` | `cargo test -p repo-conformance --test bdd the_meta_gate_is_falsifiable_cm_02` | refused: `SM-01 must be reported missing with only an unbounded name` | passes |
| `#[ignore]` on `trusted_factory_obligation_plan_ci_02`, CI-02's only test | `... --test bdd every_id_has_a_scenario_and_a_test_cm_02` | refused: `CM-02: CI-02 is registered but no test name is ci_02 or ends in _ci_02` | passes |
| `- uses: actions/download-artifact@v4` in `certified.yml` | `cargo xtask audit-bootstrap` | refused: `certified.yml contains a floating workflow input` | passes |
| `#[cfg(test)] mod planted;` then `pub fn planted_limit() -> Result<(), String>` in `crates/uorust/src/lib.rs` | `cargo xtask audit-limits` | refused: `R5: ... crates/uorust/src/lib.rs:265:pub fn planted_limit() -> Result<(), String> {` | passes |

The planted-source unit tests cover each rule without a live failure:
`names_id_needs_an_underscore_boundary`,
`test_names_in_drops_ignored_and_conditional_tests` (twelve shapes),
`fixture_tests_are_not_counted`, `floating_workflow_input_plants_are_rejected`
(four step forms, tag and pin) and
`a_braceless_test_item_does_not_hide_the_next_item` (three braceless shapes
refused; ten test-only shapes, among them a multi-line signature, a `where`
clause, multi-line generics, `thread_local!`, `extern "C"` and a match arm,
kept exempt with the shipped item after each still refused).

## Ratchets that passed on missing or masked input (GATE-10..12)

`certify ratchet` now refuses an absent `--manifest` or `--base-manifest` by
name instead of reading it as a manifest that certifies nothing (which passed
every head), and `scripts/hooks/ratchet-staged.sh` empties its directory first
and passes an absent manifest through to that refusal. The ratchet refuses,
before its count, a root the base certifies that no longer lifts at the head
(`Profile::lost` in `crates/uorust/src/certify.rs`), so a lost root can no
longer be masked by one gained elsewhere; a function lifted under a new κ is
an edit owed to an export and stays under the count rule, and a deleted
function is not a loss. The other half of GAP-GATE-12, a definition changed
under an unchanged κ, stays open. `cargo xtask proof-reuse` refuses a run that
names no SDK image, and `proof-keep` stages the new proof, swaps it in,
confirms it and restores the earlier one on any failure (`install` in
`xtask/src/proof.rs`).

Run in the pinned SDK image:

| Plant | Check | Result with the plant | Restored |
| --- | --- | --- | --- |
| `crates/certified/manifest.toml` removed from the index | `scripts/hooks/ratchet-staged.sh` | refused: `certify ratchet: target/ratchet-staged/head-manifest.toml does not exist; a ratchet against an absent manifest measures nothing` | `507 translator functions uncertified, none more than in the base` |
| The lost-root refusal disabled | `cargo test -p uorust --lib a_root_that_no_longer_lifts` | refused: `not refused: Ok(1)` (2 uncertified at the base, 1 at the head) | passes |
| The empty-image check disabled | `cargo test -p xtask reuse_needs_an_sdk_image` | refused | passes |
| The old order: the kept proof removed before staging | `cargo test -p xtask keep_` | both keep tests refused: `kept proof: ... NotFound` | passes |

`ratchet_refuses_an_absent_manifest` (`crates/uorust/tests/certify.rs`) runs
the binary with each manifest missing in turn, and `a_deleted_root_is_not_a_loss`
and the unchanged `the_ratchet_holds_any_scope_and_a_scope_only_widens` hold
the rules the export dispatch in `scripts/ci/generate-branch.sh` relies on.

## Paths that escaped their directory (SEC-02, SEC-07, SEC-08)

`write` (`crates/uorust/src/lib.rs`) removed every path an earlier
`uorust.manifest` listed, joined to `out` unchecked. `owned_outputs` now checks
every line first: a malformed line, a path that is absolute, holds `..` or runs
through a symlinked directory, or a listed file whose bytes differ from its
digest refuses `out` as `ForeignOutput`, and nothing is removed; a listed file
that is absent is skipped. A projection edited by hand is recovered with
`git checkout` of its directory or by removing it. `crate_component`
(`crates/uorust/src/registry.rs`) admits only a crates.io name
(`[A-Za-z][A-Za-z0-9_-]{0,63}`) and version (`[0-9A-Za-z.+-]`, not `.` or
`..`), so a spec cannot name the temporary work directory's parent, and
`merge --crate` refuses a versioned spec it rejects instead of merging it under
a library scope. `owned` and `remove_owned` (`crates/uorust/src/error.rs`)
refuse to remove a directory that holds `.git` (a directory or a worktree's
file) or that is the working directory or one of its ancestors; `diagnose`,
`admit_roots`, `production_build` and `embed::replace_dir` remove through it,
and `sync` checks its `--dir` before it removes `roots`. The guard rules out
the losses the repository cannot undo; it does not prove the engine wrote a
directory.

Run in the pinned SDK image, each with `cargo test -p uorust <filter>`:

| Plant | Check | Result with the plant | Restored |
| --- | --- | --- | --- |
| `write` back to the old unchecked loop | `--lib write_refuses` | both refused: `left: Ok(())`, `right: Err(ForeignOutput(...))` | passes |
| `crate_component` admits anything | `--lib spec_refuses`, `--test cli merge_refuses` | both refused | passes |
| `owned` admits a directory holding `.git` | `--lib replace_dir_refuses`, `--lib sync_refuses` | both refused: `left: Ok(())`, `right: Err(ForeignOutput(...))` | passes |

`owned_refuses_a_checkout_and_the_working_directory` runs on temporary
directories only and never changes or removes the process's working directory.

## Lanes through pull requests (GOV-02)

`scripts/hooks/lane-push.sh` pushes a lane's commits to `lane/<n>` and opens a
draft pull request against `main`; it never pushes `main`. The branch is never
rewritten: only a first push, when `git ls-remote` finds no branch, rebases
onto `origin/main`, and every later push is a plain fast-forward the forge
refuses while the branch holds commits the worktree lacks (CI's regeneration
merges, `scripts/ci/push-branch.sh`). `scripts/hooks/push-base.sh` decides
which pushes the pre-push hook gates (`main` and `lane/*`) and the base it
diffs against (for a lane, its merge base with `origin/main`).
`scripts/ci/test-lane-push.sh` runs the real scripts against a temporary bare
remote with fake `gh` and `cargo`, 13 scenarios.

Each plant made with `~/vm-plant-c5.sh`, the suite run, the file restored:

| Plant | Scenario that refused it |
| --- | --- |
| (a) push to `HEAD:main` | 1: lane/3 is not HEAD |
| (b) the open-PR check removed | 2: a second PR was opened |
| (c) the push's failure ignored | 3: a refused push exited 0 |
| (d) the `LANE_N` check admits any value | 4: `LANE_N=x` exited 0 |
| (e) `--force` on the push | 5: a push over another writer's commit exited 0 |
| (f) a rebase on every push | 2: lane-push exited non-zero |
| (g) `lane/*` not gated by `push-base.sh` | 6: the hook passed a lane push its gates refuse |
| (h) the lane base is the remote's old lane head | 9: lane base |
| (i) branch existence read from the stale local ref | 10: the restart did not start from main |
| (j) the deletion skip after `push-base.sh` | 11: the hook refused a deletion |
| (k) a failed base ignored (`\|\| true`) | 12: the hook passed a push whose base it could not compute |
| (l) `gh pr create --fill`, which reads a local `lane/<n>` the worktree lacks (Codex review) | 1: lane-push exited non-zero |

With every plant restored, all 13 scenarios pass.

## Meta-gate and model refusals that are tested (GATE-05, 06, 09; TEST-01)

The meta-gate (`crates/conformance/src/meta.rs`) now reads the ledger's open
claims as well as the register's, matches IDs and assertive words as whole
tokens rather than substrings, refuses an open claim whose statement or whose
discharging test's name asserts it, and refuses an ID tagged in two scenarios,
a scenario outside its row's suite and a ledger feature that is not a file.
`crates/model` refuses a register ID that is not `XX-NN` and a ledger ID
claimed twice. CM-01..CM-03 are registered. Every refusal of the meta-gate and
every `ModelError::Inconsistent` refusal has a planted test asserting its
text.

Each plant made with `~/vm-plant-c10a.sh` in the pinned SDK image, the named
test run, the file restored:

| Plant | Test that refused it |
| --- | --- |
| (a) assertive words matched as substrings again | `ids_and_words_match_as_tokens` |
| (b) open IDs from the register only | `open_ledger_claims_are_scanned` |
| (c) no register ID format check | `a_malformed_id_is_refused` |
| (d) no duplicate ledger ID check | `a_duplicate_ledger_id_is_refused` |
| (e) no suite check on a scenario | `a_scenario_outside_its_rows_suite_is_refused` |
| (f) the CM rows renamed out of the register | `claimed_prefixes_are_registered` (`["cm"]`) |
| (g) no one-scenario-per-ID check | `an_id_tagged_twice_is_refused` |
| (h) no ledger feature check | `an_unresolved_ledger_feature_is_refused` |

The new ID check in `crates/model` is written in the shape the lift admits
(`split_once`, `bytes().all`), so `repo_model::Model::check`, which is lifted,
stays lifted (UE-16).

## xtask refusals that are tested (GATE-08; TEST-01)

`audit-limits` compares a `Result`'s error type exactly, by the last segment of
its last generic argument, instead of looking for a sanctioned name anywhere
after `Result<`. `check-model`, `audit-deferral` and every refusal of bootstrap
`audit()` now have a planted test. `audit()` runs through `audit_with`, whose
SDK inventory check is given, so the test runs every other refusal outside the
SDK. The bootstrap test copies this repository's trust root (`.github/`,
`.devcontainer/`, the locks, the contract and the policy files) into a scratch
directory and, where a plant edits a policy file, records its new digests the
way a reviewed template update does. The factory `test` obligation now
declares those files, so the test passes inside its closure.

Each plant made with `~/vm-plant-c10b.sh` in the pinned SDK image, the named
test run, the file restored:

| Plant | Test that refused it |
| --- | --- |
| (g) the sanction matched by substring again | `a_non_sanctioned_error_type_is_refused` |
| (h) `audit_deferral` reports nothing | `a_deferral_marker_is_refused` |
| (i) check-model never compares the file | `a_stale_conformance_is_refused` |
| (j) the `pull_request_target` check dropped | `audit_with_refuses_each_planted_defect` |
| (k) a missing `template.lock` accepted | `audit_with_refuses_each_planted_defect` |
| (l) the test-item scanner forgets a string continued onto the next line | `a_continued_string_does_not_end_the_test_module` |
| (m) only `'{'` and `'}'` read as character literals, so `'"'` opens a string (Codex review) | `a_quote_character_opens_no_string` |
| (n) no raw-string openers, so `r#"""#` ends its line inside a string (Codex review) | `a_raw_string_closes_at_its_own_delimiter` |
| (o) block comments read as code, so a quote in `/* ... */` opens a string; and `//*` read as a block comment (afflom's review) | `a_block_comment_opens_no_string` |

## Translator pins in lift.rs (TEST-02)

The arms of the translator in `crates/uorust/src/lift.rs` that no test
reached now each have a test that feeds a function through `lift()` and
asserts a fragment of the LexLean the arm emits, and, for an arm that
refuses, the exact `Residue`. Every expected fragment was read from the
translator's output, not written by hand. The 61 tests and their helpers sit
at the end of the trailing `mod tests`, so no register row moves, and no
product code changed, so `frontier.toml` is unchanged.

Two helpers join `lift()`:

- `lift_modules` gives each function of several modules its own `Candidate`
  and lifts them together through `lift_all`. A function name two modules
  declare is keyed by its module, and each module reads it as its own, the
  one its `use` names, or none. A type `<Module><Name>` is the `<Name>` its
  module, and a module that imports it, reads.
- `lift_display` lifts a `Display` impl's `fmt` with its formatter, which is
  how `write!` reaches `write_macro`.

Each plant made in `~/w7` in the pinned SDK image, the lift tests run, the
file restored:

| Family | Plant | Test that refused it |
| --- | --- | --- |
| text methods (`text_method`) | `textReplace` given its pattern and replacement swapped | `text_replace_lifts_to_the_prelude` |
| integer arms (`method_nat_abs_diff`) | the `then` branch subtracts the larger from the smaller | `nat_abs_diff_and_midpoint_stay_in_range` |
| Option and Result (`wrapped_method`) | `ok_or`'s error wrapped in extra parentheses | `option_ok_or_and_result_err_swap_the_wrapper` |
| list combinators (`comb_rev`) | each head prepended instead of appended | `list_rev_appends_each_head_after_the_rest` |
| `cast_value` | a narrowing cast's remainder given a default of 1 | `a_narrowing_unsigned_cast_keeps_the_low_bits` |
| comparison | `a > b` on naturals emitted as `(a <? b)` | `naturals_compare_by_the_nat_tests`, and four tests whose closures compare by `>` |
| `updated` | a text update joins the piece before the text | `text_pushes_join_the_piece_after_the_text` |
| cross-candidate (`lift_all`, `mutual_group`) | a mutual group labelled `<name>Group` instead of `<name>Mutual` | `a_mutual_group_lifts_as_one` |

Not pinned as lifting: `pow`, `checked_pow`, `abs`, `signum`, `rem_euclid`,
`count_ones`, `Option::xor`, and the iterator `max`, `product` and `step_by`
have no arm, so the tests pin their `method call .<name>` residue instead. An
update of a field's field is refused as a statement before `updated` runs,
and the tests pin that refusal (`Residue::Statements`). An enum payload
changed in place through `&mut` is refused at the reference, before
`updated`, so the tests pin an enum payload update as an assignment of the
whole value, to a field or to a local.

## MIR lowering pins (TEST-03)

The MIR path's lowering, its core link, its intrinsic table and its IR now
each have tests that assert the LexLean a case lowers to, or its exact
`Residue`. Every lowered case is a real dump: rustc 1.97.1, the pinned
toolchain, dumped scratch crates in the SDK image with the `mir::FLAGS` dump
flags, and each constant names the function it came from. Every expected
fragment was read from the lowering's output. The tests sit in the trailing
`mod tests` of `mir/lower.rs` and in new modules at the end of `mir/link.rs`,
`mir/intrinsic.rs` and `mir/ir.rs`, so no register row moves, and no product
code changed, so `frontier.toml` is unchanged.

- `binary_on` (workspace scope, `core: None`): add, sub and mul with their
  overflow theorems, shl and shr under their bound, and unsigned and signed
  `Lt`.
- Memory: a deref of `&u32`, a tuple field, and an array index under its
  bounds theorem.
- `int_intrinsic`: ctpop, ctlz, cttz, bswap, rotate_left and unchecked_add,
  lowered in core's scope against a `CoreLink` whose declarations are a
  scratch `library/core/src/intrinsics/mod.rs` of `#[rustc_intrinsic]`
  declarations. Outside core's scope each is the residue
  `TerminatorKind::Call: intrinsics::<name>`.
- `CoreLink` over the `bool` dumps of `tests/fixtures/core`, read at run
  time: how bodies and impls are kept, how a call's path is found, and how an
  instance binds a call's type arguments.
- The intrinsic table's names are unique.
- The parser keeps an array repeat, a tail call and inline assembly as their
  kinds and text. The lowering reads the repeat from its text and refuses the
  other two by their kinds. Every `spec` kind is one row of
  `mir::coverage::report()`, in order, and reads back to its path.

Each plant made in `~/w7` in the pinned SDK image, the family's tests run, the
file restored:

| Family | Plant | Test that refused it |
| --- | --- | --- |
| `binary_on` | unsigned `Lt` emitted as `(x <=? y)` (`lower.rs:4687`) | `comparisons_lower_by_signedness` |
| memory | the index helper named `mirAt<T>` instead of `mirIndex<T>` (`lower.rs:3962`) | `an_array_index_reads_under_its_bounds_theorem` |
| `int_intrinsic` | `unchecked_add` lowered as `SubUnchecked` (`lower.rs:6164`) | `unchecked_add_has_cores_precondition_as_a_theorem` |
| `CoreLink` | `path` takes a lone last segment only when the body's path does not end with the call's (`link.rs:586`) | `a_call_finds_its_body_by_its_last_segments` |
| intrinsic table | a second `rotate_left` row in place of `rotate_right` (`intrinsic.rs:93`) | `table_keys_are_unique` |
| IR parser | a tail call kept as `Yield` (`parse.rs:985`) | `a_line_the_parser_cannot_read_is_kept_as_its_kind_and_text` |
| coverage report | the `UnOp` rows left out of `table()` (`coverage.rs:252`) | `every_spec_kind_round_trips_through_the_coverage_report` |

Not pinned: lowering that needs a target data layout. A raw pointer read and
`transmute` resolve through non-empty `layouts`, and these tests lower with
none, so GAP-TEST-03 keeps them open. No `core` dump in `tests/fixtures/core`
calls an integer intrinsic or an arithmetic operator, so those cases come
from the scratch dumps instead.

## Goldens and message texts (TEST-04, TEST-05)

The embedding, the bridge's project and the kept layouts now each have a
test that fails when their bytes change, and every error text and the cheap
CLI messages are pinned. Every expected value was read from a run in the
pinned SDK image. The tests sit in the trailing test modules of `embed.rs`
(`platform_tests`), `bridge.rs`, `layouts.rs` and `error.rs`, and at the end
of `tests/cli.rs`, so no register row moves, and no product code changed, so
`frontier.toml` is unchanged.

- `embed_project_is_byte_stable`: the sorted paths of
  `embed_project("core", &[], {}, MAX_FILE_BYTES)` and each file's sha256, an
  inline table its failure prints in full, to copy over it.
- `project_is_byte_stable`: the same table for the bridge's project of the
  `bool` dumps of `tests/fixtures/core` with their shallow translations, read
  at run time. Both translated bodies are pending, so `bridge.json` holds the
  reasons and no part is written.
- `verify_refuses_a_missing_or_malformed_state_before_lexlean`: an absent
  `bridge.json` is an `Io` refusal by its path, and a truncated one a
  `Malformed` with serde's reason, before `lexlean` runs or `.lexlean` is
  made, so neither depends on PATH.
- `a_kept_layout_file_round_trips_byte_for_byte`: the committed
  `tests/fixtures/layouts/sample.json` (a pointer, a float, an uninhabited
  type, a direct tag and a niche) loads, writes back as `layouts::run` writes
  it to its own bytes, and is found by its trimmed names.
  `layouts_of_no_aggregate_ask_for_nothing_ue_19` also compares the empty
  `layouts.json` it writes byte for byte.
- `every_error_reads_as_documented`: each of the 12 `UorustError` variants'
  `to_string()`, with an exhaustive match so a new variant needs a row.
- `tests/cli.rs`: `an_error_is_printed_after_the_uorust_prefix` (the whole
  stderr of `bridge` on a project without its state),
  `a_malformed_link_is_refused_by_its_text`, and
  `project_and_check_print_what_they_did` (the stdout of `project` and
  `check` on the thermostat fixture). The absent-manifest ratchet message is
  pinned already in `tests/certify.rs` and is not repeated.

Each plant made in `~/w7` in the pinned SDK image, the test run, the file
restored:

| Family | Plant | Test that refused it |
| --- | --- | --- |
| embed golden | the generated `lakefile.toml` stating version `0.1.1` (`embed.rs:3992`) | `embed_project_is_byte_stable`, and `project_is_byte_stable` with it |
| error text | `Malformed` read "did not parse" (`error.rs:69`) | `every_error_reads_as_documented` |
| CLI prefix | the binary's prefix `uorust error: ` (`main.rs:1068`) | `an_error_is_printed_after_the_uorust_prefix`, `a_malformed_link_is_refused_by_its_text` |
| layouts round trip | `TypeLayout::uninhabited` marked `#[serde(skip)]` (`layouts.rs:95`) | `a_kept_layout_file_round_trips_byte_for_byte` |

Not pinned: the success path of `bridge::verify`, which runs `lexlean` and
Lean and so needs the SDK's tools on PATH; it stays open in GAP-TEST-04. The
core fixture's bridge project has no theorem part, since both its bodies are
pending, so `render_parts` of a part with blocks is not in the golden.

## Registry links refuse without directory links (UE-29, #85)

Only embedding a registry crate (`uorust crate --library`, `lift_crate` with a library) links source directories. That is `embed_crate` and its `layouts`. The census without `--library`, `core`, `std`, `project` and `check` use no links.

- `lift_crate` derives the host's capability internally: `LINKS`, `cfg!(any(unix, windows))` since UE-32. Only a test can withhold it, on its own thread.
- Without it, embedding is refused as a typed `UorustError::Tool` naming Linux, macOS or WSL. The refusal comes right after the crate name and version are validated, so it happens **before** a work directory is made, anything is fetched, or the register is touched.
- `link_dir` refuses the same way as a second line of defence.
- Because a test can withhold the capability, both refusals are tested on every host, including the Linux `just vv` host.
- Lane C (#90) renamed the tests from `..._without_unix_...` to `..._without_links_...` and the constant from `NO_UNIX_LINKS` to `NO_DIRECTORY_LINKS`. The refusal still names Linux, macOS or WSL, and now also Windows with Developer Mode or an elevated shell. The plant rows below were recorded under the earlier names.

| Plant | Check | Result with the plant | Restored |
| --- | --- | --- | --- |
| The capability check removed (Unix links attempted regardless) | `registry::tests::registry_links_refuse_without_unix_ue_29` | `FAILED` (panicked at the typed-refusal assertion) | passes |
| The early check in `lift_crate` removed (the refusal deferred to `link_dir`, after the fetch) | `registry::tests::embedding_refuses_without_unix_before_touching_the_register_ue_29` | `FAILED`: `left: Some(Tool("crates.io: curl: (22) … 404"))`. The public operation reached external work before refusing | passes |
| Unconditional `std::os::unix::fs::symlink` (the #85 report) | `cargo check -p uorust --target x86_64-pc-windows-gnu` | 4 × `E0433 cannot find unix in os` (on `main` `ebfb8d94`) | compiles |

Native Windows runtime is not established here: the Windows-only branch is compiled, not run.

## Native Windows links, membership and register atomicity (UE-32, UE-33, #90)

Lane C puts #90 on the #86 base. It cherry-picks bcf8c12d (humuhumu33) and ffd1c34f (Kevin Knapp), keeping their authorship.

UE-32: registry embedding with the host's own directory links.
- `link_dir!` calls `std::os::unix::fs::symlink` on Unix and `std::os::windows::fs::symlink_dir` on Windows. Any other host refuses with `NO_DIRECTORY_LINKS`. A source directory is never copied in its place.
- `lift_crate` links the library root's `core`, `alloc` and `std` **before** the fetch. A host that refuses the link fails there with `library: <NO_DIRECTORY_LINKS>: <host reason>`, and the register is untouched. Windows without Developer Mode or an elevated shell refuses this way.
- The crate's link, its dependencies' links and `layouts` (with its own links) moved out of `embed_crate`. They now run before the obsolete-module removal and `write_register`. A link refused later therefore also leaves the register as it was.
- Two failure paths now happen before the register is touched; before this change they happened after it was written: a missing `--library` path, and a `layouts` failure. The success path does the same work in the same order relative to the census.
- Not covered: a failure inside `embed_with`, `stamp_differential` or `summarize_register` still happens after `write_register`, as before. This change does not make the whole embedding atomic.
- Test seam: the `LINKS_DENIED` thread-local (test builds only) makes `link_dir!` return `PermissionDenied`, standing in for a Windows host without the privilege.

UE-33: Windows path text and membership (#90's normalization, ffd1c34f's bounds).
- `canonical_path_text!` and `dependency_inside!` take the platform flag as an argument. Product code passes `cfg!(windows)`, so the Windows reading is tested on every host rather than only under `cfg(windows)`. No product function is added, so there is no residue row; bcf8c12d's `path_text` function was measured at one extra row.
- The ffd1c34f text, which had not been compiled, compared `Option<&[u8]>` with `Option<&[u8; 2]>`. The comparison is now `Some(&b":/"[..])`.

| Plant | Check | Result with the plant | Restored |
| --- | --- | --- | --- |
| Early `core`/`alloc`/`std` links removed from `lift_crate` (refusal deferred until after the fetch) | `registry::tests::a_refused_link_leaves_a_seeded_register_before_any_fetch_ue_32` | NOT_RUN (host builds paused for disk) | NOT_RUN |
| Verbatim prefix kept (Windows branch of `canonical_path_text!` returns the text unchanged) | `ingest::canonical_path_tests::a_verbatim_root_holds_the_paths_cargo_reports_ue_33` | NOT_RUN | NOT_RUN |
| Windows membership read by raw `path.starts_with(root)` | `ingest::canonical_path_tests::normalized_dependency_membership_respects_path_boundaries_ue_33` | NOT_RUN | NOT_RUN |

The three UE-33 tests passed once on Linux (`cargo test --offline -p uorust --lib -- ue_33`, 3 passed) before host builds were paused. The UE-32 code is not compiled on any host.

Not established: native Windows build and tests, and a real `uorust crate --library` embedding on Windows, both privileged and unprivileged. `layouts` runs its check through `sh -c` with POSIX environment assignments (`layouts.rs`), so native Windows embedding probably also needs a POSIX shell. That is outside this lane's owned paths.

## Function paths with cfg variants (#37)

A function path two or more definitions of product code name, under `cfg`
predicates the dump's `Config` does not decide (`unix`, `target_os`), now
projects one register row: residue `Collision`, with the existing detail and
one `Refusal::Collision` at the first definition. Before, an effect variant
beside a residue variant gave the path two rows, in `effects` and `residue`,
and the projection failed with "has more than one row". lexlean's
`acquire_lock` is that case.

- `multi_definition_paths` collects the paths of product code named more
  than once into `Notes::multi`. The `pathed` rule in `behavior` stops every
  definition of such a path before candidacy (through `record_residue`), so
  neither variant lifts or declares a definition.
- The MIR residue loop skips paths in `multi` before `callees.insert`, so the
  one body the dump holds is never translated.
- Every `Notes` insert goes through `Notes::put`, which decides by
  `Row::yields`: residue over foreign over effect over lifted; only the MIR
  lift replaces a residue row; nothing replaces the `Collision` row of a
  path in `multi`.
- The κ of a path in `multi` is `kappa(path, framed)`, the definitions'
  token texts sorted by bytes, each framed as `len:tokens\n`. A path of one
  definition keeps `kappa(path, tokens)`.
- `tests/fixtures/mir-path` gains the pair `split`, which
  `a_cfg_pair_reaches_no_mir_translation` projects under `Trial::All`. It
  needs no verdict, since it is never translated.
- `two_functions_of_one_path_share_one_row` keeps one row; its reason is
  now `Collision` instead of `Type`.

Each plant made in `~/w7` in the pinned SDK image, the test run, the file
restored:

| Plant | Test that refused it |
| --- | --- |
| (a) the guarded insert bypassed in `stopped` | none alone (see below); with (c), `an_effect_and_a_residue_variant_share_one_row` ("shell::g has more than one row") |
| (b) the last-wins κ restored | `variant_order_does_not_change_the_kappa` |
| (c) the `pathed` rule limited to trait methods again | `a_lifting_variant_emits_no_decl` (the row, and with the row assertion removed, `definition{name: k, ...}`) |
| (d) the guarded insert made last-wins | `the_guarded_insert_keeps_the_precedence` |
| (e) the MIR loop's skip removed | `a_cfg_pair_reaches_no_mir_translation` ("split is declared") |

Plant (a) alone survives the whole `uorust` library suite. The `pathed` rule
records a multi-definition path through `record_residue`, never `stopped`,
so no path in `multi` reaches the effect insert in `stopped`, and a path of
one definition never has a second row there to meet. The guarded insert in
`stopped` is the second line behind the `pathed` rule: with the rule limited
to trait methods (plant (c)), bypassing it gives the path two rows again.

The fix stays within main's register counts (348 lifted, 901 residue,
1,186 unlifted). Its first head added five residue rows of its own
(`Notes::held`, `Notes::put`, `collide`, `kappas`,
`multi_definition_paths`: 906 residue, 1,191 unlifted). Now the precedence
decision is `Row::yields`, which lifts; `multi_definition_paths` collects
with two sets and lifts; `collide` and `kappas` are inline at their one call
site each, in functions already residue for the same type (`register::kappa`
does not lift, so the κ map could not either); and
`certify::profile::quoted`, a copy of `certify::toml_quoted`, calls it.
`just generate` in the pinned SDK writes 352 lifted, 900 residue and 1,185
unlifted. One lift and one residue row of those are not this change:
`prove` now proves `xtask::scaffold::id_is_well_formed`, whose verdict
main's `lift-verdicts.toml` did not yet carry. Without it the counts are 351,
901 and 1,186. `Notes::put` is the one new residue row.

## Rejected pushes fail visibly (C3, #66)

Hosted generate jobs [140963108244](https://github.com/UOR-Foundation/UORust/actions/runs/46136567545/job/140963108244)
and [140944449319](https://github.com/UOR-Foundation/UORust/actions/runs/46131838326/job/140944449319)
each repeated the writers four or five times on one source while every push
was refused with GH013, and ended green; crates job
[140914770188](https://github.com/UOR-Foundation/UORust/actions/runs/46117428696/job/140914770188)
reported five GH013 refusals under `REBASE=any` as `main kept moving`. Core and
std stopped at `land-register.sh: Permission denied` (exit 126): the script was
tracked 100644.

`scripts/ci/push.sh` pushes with `--porcelain` and reads why a push failed.
It is superseded only when it lost a race and main really moved: git
rejected it as behind (`[rejected] (fetch first)` or `(non-fast-forward)`), or
another push updated main first on the server (`[remote rejected] (failed to
update ref)` or `(cannot lock ref ...)`); then the existing
recovery runs (superseded with exit 0, rebased and pushed again, or
`MOVED_EXIT`). Any other failure, `[remote rejected]` from a hook or branch
rule (`push declined ...`), a missing permission or a dropped connection, exits 4 with an
`::error::` annotation in every mode, even when main moved at the same moment;
so does a main that cannot be read or is absent. A push that reports failure
while main already holds its commit landed, and is dispatched.
`scripts/ci/generate-loop.sh` shows push.sh's report when it fails (it already
returned the status) and, as defence in depth, refuses to run the writers
again on a main that is still the head its last push did not land on.
`land-register.sh` is tracked 100755. `land-register.sh` and
`land-certified.sh` return any push status but 3. No workflow, branch rule or
locked file changes, and no automated-write route is added; that stays with
#47.

`scripts/ci/test-push.sh` (24 scenarios) runs push.sh and generate-loop.sh
against a bare remote whose pre-receive hook refuses as GH013 does, alone or
while another writer lands, and through a `git` wrapper that lets another
writer land just before a push (a genuine non-fast-forward race) or makes a
landed push report failure; a hook that lands another writer and accepts makes
the server's ref update fail (a race lost on the server). It covers every mode under refusal and
refusal-while-moving, a move before and during the push, rebases over
workflow-only and any commits, `MOVED_EXIT` under `INPUTS`, a rebase conflict,
a refusal after a rebase, a race lost on the server with and without a
rebase, an absent and an unreadable main, and generate-loop's
refusal, refusal-while-moving and real-move cases. `test-land-register.sh`
gains a refused push after a census (exit 4). `scripts/ci/test_executable_modes.py`
(12 tests) reads every workflow, the Justfile, every script under `scripts/`
and the git hooks for the scripts they start by a literal path (not through
`bash`/`sh` other than `-c`, not sourced) and requires each to be tracked
100755 and executable in the tree; it refuses a tree with no workflow or no
reference, so a closure without them cannot pass. The factory `test`
obligation declares `.github/workflows/` and `scripts/mir/` for it, and the
factory's text, table and certified bundle were regenerated in the SDK image
(`just factory-model` passes). An independent review of the first candidate
found that it classified a failed push only by whether main moved, so a
refusal that coincided with a merge still ended green; the plant
`head-only classifier` below is that candidate. Its re-review found that a
race lost on the server would then have failed red; that is now superseded.

| Plant | Check | Result with the plant | Restored |
| --- | --- | --- | --- |
| `push.sh` and `generate-loop.sh` as on `f128235` | `test-push.sh` | `FAIL: refused (): exit 0, expected 4` | 24 passed |
| Head-only classifier (`push.sh` as on `589f70a`) | `test-push.sh` | `FAIL: refused while moving (): exit 0, expected 4` (with this message check disabled; otherwise first `FAIL: refused (): no error annotation`) | 24 passed |
| Any move after a failed push read as superseded | `test-push.sh` | `FAIL: refused while moving (): exit 0, expected 4` | 24 passed |
| Every failed push read as refused | `test-push.sh` | `FAIL: 12: exit 4, expected 0` | 24 passed |
| A race lost on the server read as refused | `test-push.sh` | `FAIL: 23: exit 4, expected 0` | 24 passed |
| A landed push that reported failure not recognised | `test-push.sh` | `FAIL: 18: exit 4, expected 0` | 24 passed |
| An absent remote main read as moved | `test-push.sh` | `FAIL: 19 (no main): exit 0, expected 4` | 24 passed |
| An unreadable remote main ignored | `test-push.sh` | `FAIL: 19: no unreadable-main message` | 24 passed |
| `generate-loop.sh` as on `f128235` | `test-push.sh` | `FAIL: 20: push.sh's report is not shown` | 24 passed |
| A refusal read as superseded, generate-loop's same-head refusal removed (scenarios 20-22 alone) | `test-push.sh` | `FAIL: 20: exit 0, expected 4`; with the refusal kept, 20 holds | 24 passed |
| A refused push after a census | `test-land-register.sh` | (new scenario) exit 4 | 6 passed |
| `scripts/ci/land-register.sh` tracked 100644, as on `f128235` | `test_executable_modes.py` | `scripts/ci/land-register.sh: tracked as 100644, not 100755 (in .github/workflows/core.yml, .github/workflows/std.yml)` | `OK` |

Not covered: a script path assembled at run time or run from Python
(`scripts/ci/upstream.py` runs push.sh, and discards its stderr, so its
refusal fails the step without the annotation), and the semantics of a
reusable workflow. The hosted proof of a refused delivery is the next
generate run on main, which must end red at its first refusal.

## Typed delivery outcomes, a producer claim (CI-06, #22)

**The gap.** `push.sh` exits 0 for five different deliveries:
- nothing changed;
- `main` moved before or during the push;
- a rebase conflict;
- `main` kept moving;
- a landing.

`land-register.sh` adds two more exit-0 deferrals (the deadline, a moved MIR key). So the exit status, which stays the acceptance contract, cannot tell a reader which happened.

**Change.** Each exit point also states its outcome, without changing the exit status. It writes a `::notice title=uor-delivery-outcome::{json}` annotation to stderr, so it survives the `remote_main` command substitution, and a step-summary line.
- **`push.sh` outcomes:** `LANDED`, `NO_CHANGE`, `REFUSED`, `DEFERRED_MOVED`, `DEFERRED_CONFLICT`, `DEFERRED_RETRY_LIMIT`.
- **`land-register.sh` outcomes:** `DEFERRED_DEADLINE`, `DEFERRED_STALE_KEY`, `FAILED`.
- **Fields:** the outcome, subject or crate, base or measured commit, local head, remote head or MIR key, run and attempt, and `"claim":"producer"`. The record is the script's own claim, never authenticated evidence that anything landed: a consumer still verifies `main`.
- **A `MOVED_EXIT` retry is not an outcome.** The caller states the final one.
- **Escaping:** the subject is caller text, escaped for JSON and for workflow commands (`%`, CR, LF), so it cannot start another command.
- **Model (R1, R3, R5):** the capability is registered as `CI-06` in `model/ids.toml`, with its scenario in `features/suites/ci.feature`, its row in `CONFORMANCE.md`, and its outcomes in `model/ci-delivery-outcomes.toml` (schema `uor/ci-delivery-outcomes/1`, one code and kind per outcome). `crates/conformance/tests/ci.rs` `ci_ci_06` runs both shell suites through `verdict` and holds the register to its schema; both suites are listed in `ELSEWHERE`, so the generic runner does not run them twice.

**Tests.**
- `test-push.sh`: 28 scenarios. Each of the existing 24 now asserts exactly one outcome of the right type, or none for the `MOVED_EXIT` retry, and that the outcome is modeled. Scenario 25 is the injection case. Scenario 26 holds the codes the two scripts state (`outcome CODE`) equal to the modeled ones, both ways, and checks that its parity test refuses an unmodeled stated code and a modeled code no script states.
- Scenarios 27 and 28 (`a61ebcbc`) run real non-fast-forward races against a bare remote. In 27, five races exhaust the retry budget: the run states `DEFERRED_RETRY_LIMIT`, keeps the local output, leaves the remote's generated output unchanged and dispatches nothing. In 28, four races leave the fifth attempt to land; it states `LANDED` and dispatches once. Together they pin the budget at exactly five.
- `test-land-register.sh`: 6 cases, each asserting its outcome.

| Plant | Check | Result with the plant | Restored |
| --- | --- | --- | --- |
| `NO_CHANGE` outcome dropped | `test-push.sh` | `FAIL: 2: stated 0 outcomes, expected one` | 25 passed |
| Percent-sign escape removed | `test-push.sh` | `FAIL: 25: the subject's percent sign is not escaped` | 25 passed |
| Outcome stated despite `MOVED_EXIT` | `test-push.sh` | `FAIL: 15: stated 1 outcomes, expected none` | 25 passed |
| Outcome on stdout, lost inside `$(remote_main)` | `test-push.sh` | `FAIL: 19 (no main): stated 0 outcomes, expected one` | 25 passed |
| A conflict reported as moved | `test-push.sh` | `FAIL: 16: outcome is not DEFERRED_CONFLICT` | 25 passed |
| Deadline outcome dropped | `test-land-register.sh` | `FAIL new deadline remains benign deferral did not state DEFERRED_DEADLINE` | 6 passed |
| Stale key reported as deadline | `test-land-register.sh` | `FAIL new moved key remains benign deferral did not state DEFERRED_STALE_KEY` | 6 passed |
| `FAILED` outcome dropped | `test-land-register.sh` | `FAIL negative control: old failure swallowed did not state FAILED` | 6 passed |
| Register code renamed (`DEFERRED_STALE_KEY` → `DEFERRED_KEY`) | `test-push.sh` | `FAIL: 26: stated outcomes … differ from modeled …` | 26 passed |
| Code renamed in `push.sh` and its test (`NO_CHANGE` → `NOTHING`), register untouched | `test-push.sh` | `FAIL: 2: outcome NOTHING is not modeled in model/ci-delivery-outcomes.toml (CI-06)` | 26 passed |
| Retry limit at 4 attempts (`attempt == 4`) | `test-push.sh` | `FAIL: 27: expected exactly five races` | 28 passed |
| Retry limit at 6 attempts (`attempt == 6`, loop to 6) | `test-push.sh` | `FAIL: 27: outcome is not DEFERRED_RETRY_LIMIT` (it landed) | 28 passed |

**Equivalent mutant.** The plant that removes the line-feed escape survives. `outcome_text` already deletes every control character from caller text, and the remaining values are fixed words or commits, so no line feed reaches that escape. It stays as a second line of defence.

**Not covered.** No consumer reads these outcomes yet; establishing that contract comes before any change to exit semantics.

## Crate shard artifacts admitted only for their own crate (CI-03, #28)

**The gap.** A crates shard runs `uorust crate`, which builds a crate from
crates.io, so the shard's runner executes code nobody here wrote. The merge
downloaded every `crate-register-*` artifact with `merge-multiple: true` into
`target/registers`. One shard's artifact could therefore carry another crate's
register directory or `<name>@<version>` attempt, and silently replace that
crate's register or the seconds that plan its next attempt.

**Download.** The merge is rendered by `scripts/self-model/engine.py`, so
`crates.yml` is regenerated, not edited.

- **One pattern download.** The merge downloads every `crate-register-*`
  artifact at once with the pinned `actions/download-artifact` (v8,
  `9000827`), without `merge-multiple`.
- **The sentinel.** The list job also uploads the plan as the sentinel
  artifact `crate-register--plan`, which no crate can be named, since a
  crates.io name starts with a letter. The pattern therefore always matches
  it, so the layout is deterministic: each artifact in its own directory
  beside the sentinel's, or, when no shard uploaded, the sentinel's file
  alone. download-artifact puts a lone match at the top of its path, so
  without the sentinel a one-crate run would have been refused, or a
  sibling's register forged. Any other layout refuses every crate.
- **Reconciliation.** The merge reads the run's jobs and their steps once,
  taking the latest execution of each job (`filter=latest`, so a re-run of
  failed jobs still sees the shards it did not re-run). It keeps every page
  whole (`--paginate --slurp`, no projection). Admission requires:
  - every page to state the same `total_count`, and the pages to hold
    exactly that many jobs;
  - unique job IDs;
  - every job to be of this run and head;
  - no job from a later attempt.

  A job whose latest execution is an earlier attempt is carried forward and
  marked `carried`. The sentinel must hold exactly the plan's crates, not
  only bear the sentinel's name. Admission then reconciles each planned crate
  with its shard job `lift <name>@<version>`:
  - absence needs the producer's own word, that its upload step did not
    succeed;
  - a missing artifact whose upload step succeeded is refused, whatever the
    shard concluded. Run 46117428696's `lift adler2@2.0.1` failed and still
    uploaded;
  - an upload step with no record is refused;
  - a planned crate with no completed shard job is refused;
  - an unreadable, malformed or duplicated jobs inventory refuses every
    crate.

  A present artifact is admitted only when its shard's latest upload step
  succeeded, so an earlier attempt's stale artifact beside a failed or
  skipped upload is refused. Register files are admitted only when the lift
  step succeeded; an attempt-only artifact from a failed lift stays
  attempt-only. The producer copies the register whenever the lift exits
  zero, so a successful lift whose artifact has no register is refused. Each row records the shard's typed outcome, attempt and
  `carried`: its job conclusion, its lift step's and its upload step's.
- **Register-only digest.** Each admitted row carries both the full
  `manifest`, for custody, and the register-only digest `register` with its
  `kind`, register-bearing or attempt-only. Two runs of the same output can
  differ only in the attempt's seconds, so `register` is what parity
  compares.
- **A strict verdict.** `verdict RECEIPT PLAN` re-derives the receipt
  instead of trusting it. It requires the run identity to be this run's, and
  exactly one row per planned `name@version` and no other. It also requires,
  per status, the fields that status has:
  - an absent row, with upload evidence;
  - an admitted row, with its upload step's success, unique contained file
    records (non-negative sizes, SHA-256 syntax), its own attempt, register
    files exactly when the lift succeeded, a `frontier.toml` with them, and
    digests and kind recomputed from its files.

  Anything else is refused with `CI_ARTIFACT_REFUSED`.

**Measured retrieval overhead.** The same pattern download of 256 artifacts
took 2–5 s in the old merge's "Fetch every crate's register" step. That is
13 crates runs from 2026-11-17 to 11-28, 256 shards each, with merge jobs of
25–43 s. The jobs read is 3 API pages for 258 jobs: about 10 s from a cloud
container, unmeasured on a runner. A first candidate's 256 serial
`gh run download` calls are gone. Knapp-Kevin's review on #78 held it for
that latency, and for reading "no artifact" as benign.

**Admission.** `scripts/ci/admit_crates.py` admits from each artifact only the
inventory a planned crate should have, and copies only admitted bytes into the
directory the merge reads. That inventory is:

- its `<name>@<version>` attempt: whole seconds in `1..5400`, the shard job's
  timeout, which the suite reads from the rendered workflow;
- flat `<name>/*.toml` files with the names `uorust crate` writes
  (`[a-z0-9_#.]`, as in `core#1.toml`), each parsing as TOML;
- a `frontier.toml` whose first line names `uorust crate <name>@<version>`.

Every file is opened without following links and without blocking. Files are
read under a per-file cap, and the file and byte limits are checked while
reading. Output files are created exclusively.

Anything one artifact makes go wrong, a recursion in its TOML included,
refuses that artifact alone, and everything it already wrote is removed. All
734 registers on `main` (`8ac55497`), staged as artifacts, are admitted (734
admitted, 0 refused), and the admitted bytes equal the registers.

**The receipt.** `target/admission.json` records, for each planned crate,
`admitted`, `refused` with the reason, or `absent`, beside the run identity.
For each admitted crate it gives every file's SHA-256 and the crate's manifest
digest. Printed reasons are escaped onto one line, so a name in an artifact
cannot start a workflow command.

**Failure.** The receipt is uploaded after the push, under
`continue-on-error`, so a failed upload cannot keep admitted crates from
landing. `admit_crates.py verdict` then ends the run red with the modeled
`CI_ARTIFACT_REFUSED` (`model/ci-artifact-diagnostics.toml`) if anything was
refused, or if there is no receipt.

**Tests.** `scripts/ci/test_admit_crates.py` (41 tests, including a 256-crate plan and a three-page, 258-job inventory) is run by `ci_ci_03`
and judged by `verdict`. It also checks that the rendered merge job fetches by
exact name, admits before it replaces, pushes before it keeps the receipt, and
runs the verdict last, under `if: always()`.

Both suites, CI-03's and CI-05's, run exactly the controls their `REQUIRED_NAMES`
list, as CI-02's does: a control renamed out of discovery, skipped, or
added without being listed exits 1 with `controls incomplete`, so `verdict`
never counts a smaller suite as passing.

**Review.** An independent review of the first candidate (`ff37db0`) found the
pattern-download flattening and the refusal of 14 real registers whose module
files use `#`; both were blocking. It also found:

- a crash on deeply nested TOML;
- unbounded attempt seconds, which could steer other crates' plans;
- a receipt upload that could block the landing;
- caps applied only after reading;
- workflow-command injection through printed names.

Each is fixed and has a plant below.

| Plant | Check | Result with the plant | Restored |
| --- | --- | --- | --- |
| `merge-multiple: true` (first candidate) | `test_admit_crates.py` | `FAIL: test_merge_job` | `OK` |
| Receipt upload without `continue-on-error` | `test_admit_crates.py` | `ERROR: test_merge_job` | `OK` |
| Verdict step `if: success()` | `test_admit_crates.py` | `ERROR: test_merge_job` | `OK` |
| Another crate's entries admitted (`continue`) | `test_admit_crates.py` | `FAIL: test_one_shard_cannot_write_another_crates_attempt` | `OK` |
| Producer line unchecked | `test_admit_crates.py` | `FAIL: test_mislabeled_and_malformed [other version]` | `OK` |
| Module names without `#` (first candidate) | `test_admit_crates.py` | `FAIL: test_real_module_file_names` | `OK` |
| Only `Refused` caught per crate | `test_admit_crates.py` | `ERROR: test_output_is_never_overwritten` (`FileExistsError` escapes) | `OK` |
| `RecursionError` not refused | `test_admit_crates.py` | `FAIL: test_one_crates_failure_is_its_own` | `OK` |
| Attempt seconds unbounded | `test_admit_crates.py` | `FAIL: test_attempt_seconds_are_bounded_by_the_shard_timeout` | `OK` |
| File count unchecked while reading | `test_admit_crates.py` | `FAIL: test_file_count_is_bounded_while_reading` | `OK` |
| Output overwritten (`wb`) | `test_admit_crates.py` | `FAIL: test_output_is_never_overwritten` | `OK` |
| Reasons printed raw | `test_admit_crates.py` | `FAIL: test_printed_reasons_cannot_start_a_workflow_command` | `OK` |
| A missing receipt passes the verdict | `test_admit_crates.py` | `FAIL: test_no_receipt_is_a_refusal` | `OK` |
| Links followed at open (`O_NOFOLLOW` removed) | `test_admit_crates.py` | `FAIL: test_read_refuses_at_open [link.toml]` | `OK` |
| Blocking open (`O_NONBLOCK` removed) | `test_admit_crates.py` | `FAIL: test_read_refuses_at_open [pipe.toml]`: `read blocked on a FIFO` | `OK` |
| `fstat` regular-file check removed | `test_admit_crates.py` | `FAIL: test_read_refuses_at_open [pipe.toml]` | `OK` |
| Byte cap removed | `test_admit_crates.py` | `FAIL: test_oversize` | `OK` |
| Unplanned artifacts ignored | `test_admit_crates.py` | `ERROR: test_unplanned_artifact` | `OK` |
| Verdict always passes | `test_admit_crates.py` | 10 failures | `OK` |
| Another crate's entries admitted, run through the Rust binding | `ci_ci_03` | `scripts/ci/test_admit_crates.py: the suite exited non-zero` | passes |
| Re-review: partial output of a refused crate kept | `test_admit_crates.py` | `FAIL: test_partial_output_is_removed` | `OK` |
| Re-review: total byte cap dropped | `test_admit_crates.py` | `FAIL: test_total_bytes_are_bounded` | `OK` |
| Re-review: verdict catches only `OSError` | `test_admit_crates.py` | `ERROR: test_invalid_receipts_are_refusals` | `OK` |
| Re-review: file names may start uppercase or with a digit | `test_admit_crates.py` | `FAIL: test_file_names_follow_the_producer` | `OK` |
| #78 review: a successful shard without its artifact read as absent | `test_admit_crates.py` | `FAIL: test_a_successful_shard_without_its_artifact_is_refused` | `OK` |
| #78 review: a planned crate without a shard job admitted | `test_admit_crates.py` | `ERROR: test_inventory_gaps_and_failures_refuse [no job for a crate]` | `OK` |
| #78 review: an incomplete shard job accepted | `test_admit_crates.py` | `FAIL: test_inventory_gaps_and_failures_refuse [job not completed]` | `OK` |
| #78 review: an unreadable jobs inventory tolerated | `test_admit_crates.py` | `FAIL: test_inventory_gaps_and_failures_refuse [the API read failed]` | `OK` |
| #78 review: duplicate jobs accepted | `test_admit_crates.py` | `FAIL: test_inventory_gaps_and_failures_refuse [duplicate]` | `OK` |
| #78 review: any download layout accepted | `test_admit_crates.py` | `FAIL: test_sentinel_layouts [no sentinel]` | `OK` |
| #78 review: the sentinel's name allowed as a crate | `test_admit_crates.py` | `FAIL: test_sentinel_cannot_name_a_crate` | `OK` |
| #78 review: the sentinel upload renamed | `test_admit_crates.py` | `FAIL: test_list_job_uploads_the_sentinel` | `OK` |
| #78 review: the jobs inventory not passed to admission | `test_admit_crates.py` | `ERROR: test_merge_job` | `OK` |
| #78 review: the jobs read unpaginated | `test_admit_crates.py` | `ERROR: test_merge_job` | `OK` |
| #78 review: absence taken from the shard's conclusion | `test_admit_crates.py` | `FAIL: test_a_failed_shard_whose_upload_succeeded_must_have_its_artifact` | `OK` |
| #78 review: no upload record read as absent | `test_admit_crates.py` | `FAIL: test_a_failed_shard_whose_upload_succeeded_must_have_its_artifact` | `OK` |
| #78 review: register digest includes the attempt | `test_admit_crates.py` | `FAIL: test_absent_only_when_its_shard_did_not_succeed [failure]` (the verdict's recomputation refuses it) | `OK` |
| #78 review: verdict trusts statuses | `test_admit_crates.py` | `FAIL: test_verdict_rederives_the_receipt [unknown status]` | `OK` |
| #78 review: verdict skips plan coverage | `test_admit_crates.py` | `FAIL: test_verdict_rederives_the_receipt [missing row]` | `OK` |
| #78 review: verdict trusts digests | `test_admit_crates.py` | `FAIL: test_verdict_rederives_the_receipt [tampered manifest]` | `OK` |
| #78 review: verdict ignores run identity | `test_admit_crates.py` | `FAIL: test_verdict_rederives_the_receipt [another run's receipt]` | `OK` |
| #78 review: verdict ignores file containment | `test_admit_crates.py` | `FAIL: test_verdict_rederives_the_receipt [file outside its crate]` | `OK` |
| #78 review: an absent row without upload evidence passes | `test_admit_crates.py` | `FAIL: test_verdict_rederives_the_receipt [absent without upload evidence]` | `OK` |
| #78 review: jobs read without `filter=latest` | `test_admit_crates.py` | `ERROR: test_merge_job` | `OK` |
| #78 review: steps not read | `test_admit_crates.py` | `ERROR: test_merge_job` | `OK` |
| #78 review: verdict run without the plan | `test_admit_crates.py` | `ERROR: test_merge_job` | `OK` |
| #78 contract review: a stale artifact beside a failed upload admitted | `test_admit_crates.py` | `FAIL: test_contradictory_job_and_artifact_evidence [a stale artifact beside a failed upload]` | `OK` |
| #78 contract review: a register from a failed lift admitted | `test_admit_crates.py` | `FAIL: test_contradictory_job_and_artifact_evidence [a register from a failed lift]` | `OK` |
| #78 contract review: page totals unchecked | `test_admit_crates.py` | `FAIL: test_inventory_gaps_and_failures_refuse [fewer jobs than counted]` | `OK` |
| #78 contract review: pages may disagree on the total | `test_admit_crates.py` | `ERROR: test_inventory_gaps_and_failures_refuse [a page that is not a page]` | `OK` |
| #78 contract review: job IDs not unique | `test_admit_crates.py` | `FAIL: test_inventory_gaps_and_failures_refuse [duplicate job ID]` | `OK` |
| #78 contract review: run and head unchecked | `test_admit_crates.py` | `FAIL: test_run_identity_and_carried_attempts [other run]` | `OK` |
| #78 contract review: a later attempt accepted | `test_admit_crates.py` | `FAIL: test_run_identity_and_carried_attempts [later attempt]` | `OK` |
| #78 contract review: a carried-forward job not marked | `test_admit_crates.py` | `FAIL: test_run_identity_and_carried_attempts` | `OK` |
| #78 contract review: the sentinel's bytes unchecked | `test_admit_crates.py` | `ERROR: test_sentinel_must_be_this_plan` | `OK` |
| #78 contract review: verdict admits without upload success | `test_admit_crates.py` | `FAIL: test_verdict_rederives_the_receipt [admitted without upload success]` | `OK` |
| #78 contract review: verdict admits a register without lift success | `test_admit_crates.py` | `FAIL: test_verdict_rederives_the_receipt [a register without lift success]` | `OK` |
| #78 contract review: the jobs inventory projected with `--jq` | `test_admit_crates.py` | `ERROR: test_merge_job` | `OK` |
| #78 checkpoint review: a successful lift without its register admitted | `test_admit_crates.py` | `FAIL: test_contradictory_job_and_artifact_evidence [a successful lift without its register]` | `OK` |
| #78 checkpoint review: verdict passes a successful lift without its register | `test_admit_crates.py` | `FAIL: test_verdict_rederives_the_receipt [a successful lift without its register]` | `OK` |
| #78 Codex review: a control renamed out of discovery (`nottest_merge_job`) | `test_admit_crates.py` | exit 1: `CI-03: controls incomplete: missing ['Workflow.test_merge_job']` | `OK` |
| #78 Codex review: a control conditionally skipped | `test_admit_crates.py` | exit 1: `CI-03: controls incomplete: … skipped 1` | `OK` |
| #78 Codex review: an unlisted extra control | `test_admit_crates.py` | exit 1: `CI-03: controls incomplete: … unexpected ['Extra.test_x']` | `OK` |
| #78 Codex review: the inventory gate always passes | `test_admit_crates.py` | `FAIL: test_incomplete_results_are_refused` (5 failures); `verdict` refuses `FAILED` | `OK` |

The checkpoint review of `77c34c5` also found two fixtures that built an
attempt-only artifact for a successful lift: the parity oracle's attempt-only
control, now a failed lift's, and the 258-job paginated inventory, now
register-bearing shards.

The plant that drops the verdict's empty-receipt check survives: the coverage
check refuses the same receipt, since every planned crate needs a row.

The re-review of `5d29c6c` found every earlier finding resolved. It found
these follow-ups, all fixed:

- the per-crate fetch loop's names were validated before the shell read
  them. That loop has since been replaced by the single download and jobs
  read above;
- the file-name rule now mirrors `dump_module`, accepting `fooBar.toml` and
  Unicode identifiers but refusing `Foo.toml`, `1x.toml`, `{impl#3}.toml`;
- the error branches it found untested are now tested.

**What this is not.** Admission is containment, not cryptographic producer
attestation.

- A hostile build can still write any register for its own crate.
- Nothing in one run's artifacts distinguishes two of its jobs. An artifact
  attestation's OIDC identity names the workflow and run, not the matrix job.
- A shard's runner can reach the Docker socket. A shard that took the
  runner's `ACTIONS_RUNTIME_TOKEN` that way could upload `crate-register-<x>`
  before `x`'s own shard does, which admission cannot tell apart. Telling a
  job's output apart from a compromised neighbour's needs the untrusted build
  isolated from the runner's credentials, which is a separate change.
- A crafted archive (a duplicate entry, a corrupt zip) that only a stolen
  runtime token could upload makes gh fail without "no artifact", which stops
  the merge for every crate: fail-closed, visibly, rather than admitting.
- The download has no size cap of its own. An oversized artifact can exhaust
  the merge runner's disk, failing that run visibly, before admission reads
  anything.
- Batching two crates into one shard (#28 lane D) would put two untrusted
  builds on one runner. That undoes this containment between them, so it
  needs that owner decision first.
- Not yet verified on GitHub: the jobs read and the sentinel layout on a
  hosted runner. The first crates run on `main` after merge must admit
  every shard that built. A refusal of a successful shard's missing artifact
  shows it does not.

## Regeneration shadow: predicted, never suppressing (CI-05, #28)

**The question.** A scheduled `generate` run that starts from an exact,
verified fixed point could be skipped. The CI Guard handoff's regeneration
kernel decides when that is so. No skip is safe until it has been observed
not to lose a change, so this records the kernel's decision beside what the
writers actually did, and suppresses nothing.

**Observation.** `scripts/ci/regeneration_shadow.py observe` runs on `main`
before the writer step, under `continue-on-error`. It binds:

- the checkout's commit and tree, and whether it is clean;
- the brand authority: the lock's bytes, its files' digests checked against
  the committed files, and the website's `main` read by exact ref
  (`ls-remote` matches by tail, so `refs/heads/a/refs/heads/main` is a decoy);
- the outputs as committed, as the index's mode and blob for every path the
  writers write;
- the SDK image from `prismpm.lock` and the runner's OS and architecture;
- the recipe: the Justfile, `generate.yml`, the loop, push and SDK scripts,
  the authority and experience scripts, and the toolchain and SDK locks.

`main` is read twice: before the inputs are bound, and again after the
prior receipt is fetched, so a move between them makes the prediction
`FULL`.

It takes the latest prior completed `generate` run on `main` from the
provider's own listing and downloads that run's `regeneration-shadow`
receipt. The producer is authenticated by the provider's word about that run,
never the receipt's own: its workflow path, branch, repository, run, attempt
and head must all match. The kernel (`decide`, vendored unchanged from the
handoff at `d90abac0`) then returns `SHADOW_ELIGIBLE` or `FULL` with a reason.

**Record.** After the writers, `record` runs under `if: always()` and
`continue-on-error`. It classifies the run:

- `CHANGED`: the head moved or an output is dirty, whatever the writers
  concluded;
- `FAILED`: nothing changed and the writer step did not succeed;
- `UNRESOLVED`: nothing changed and the writers succeeded, but `main` moved
  from the observed head or could not be read, so no fixed point is
  established;
- `VERIFIED_NOOP`: otherwise, the only outcome the kernel accepts.

The receipt lists all seven writers as completed only when the writer step
succeeded; a change followed by a failure lists none.

It writes this run's receipt for the next run and flags `false_eligible`: an
eligible prediction on any run that was not a verified noop, an unresolved
one included, conservatively. That prints a `::warning::` without failing anything. The receipt is
kept as `regeneration-shadow` for 7 days.

**Observable on every run.** The observe line also prints what the prior
receipt established: `prior run <id> attempt <n>: receipt verified|not
verified, producer authenticated|not authenticated`, or `no prior run`. A push
is `FULL` by event before the kernel weighs the receipt, so without this line
the first post-merge runs (`46453294368`, `46474127093`) showed no evidence
that the receipt one run writes is the receipt the next one reads.

**Not suppression.** No step reads the prediction. The writer step is the
same command, and its only change is `id: writers`, so `record` can read its
outcome. Until #47 lets outputs land, every run changes something and every
prediction is `FULL`, so the shadow can only show a saving after that.

**Tests.** `scripts/ci/test_regeneration_shadow.py` (40 tests) is run by
`ci_ci_05` and judged by `verdict`:

- the handoff's 28 kernel tests, ported;
- adapter tests in real git repositories, with a fake `gh` and a file URL
  standing in for each remote;
- a workflow test that the shadow surrounds an unchanged, ungated writer
  step and cannot fail the job.

| Plant | Check | Result with the plant | Restored |
| --- | --- | --- | --- |
| Authority file digests unchecked | `test_regeneration_shadow.py` | `FAIL: test_authority_must_be_the_websites_main` | `OK` |
| Website's `main` not checked | `test_regeneration_shadow.py` | `FAIL: test_authority_must_be_the_websites_main` | `OK` |
| Producer's workflow path unchecked | `test_regeneration_shadow.py` | `FAIL: test_producer_is_the_providers_word [other workflow]` | `OK` |
| Producer's repository unchecked | `test_regeneration_shadow.py` | `FAIL: test_producer_is_the_providers_word [other repository]` | `OK` |
| Producer's head unchecked | `test_regeneration_shadow.py` | `FAIL: test_producer_is_the_providers_word [the provider ran another head]` | `OK` |
| Output manifest not bound | `test_regeneration_shadow.py` | `FAIL: test_identity_binds_every_input [output_manifest]` | `OK` |
| Recipe not bound | `test_regeneration_shadow.py` | `FAIL: test_identity_binds_every_input [recipe]` | `OK` |
| Runner platform not bound | `test_regeneration_shadow.py` | `FAIL: test_identity_binds_every_input [sdk_platform]` | `OK` |
| Dirty checkout taken as clean | `test_regeneration_shadow.py` | `FAIL: test_no_or_bad_prior_is_full [dirty checkout]` | `OK` |
| False eligible never flagged | `test_regeneration_shadow.py` | `FAIL: test_record_classifies_and_flags_false_eligible` | `OK` |
| Successful writers always a noop | `test_regeneration_shadow.py` | `FAIL: test_record_classifies_and_flags_false_eligible` (a survivor until the committed and dirty cases were added) | `OK` |
| `main` matched by tail | `test_regeneration_shadow.py` | `FAIL: test_main_is_read_by_exact_ref` | `OK` |
| Kernel ignores the event | `test_regeneration_shadow.py` | `FAIL: test_manual`, `test_push`, `test_no_or_bad_prior_is_full [push event]` | `OK` |
| Writer step gated on the shadow | `test_regeneration_shadow.py` | `ERROR: test_generate_steps` | `OK` |
| Observe step can fail the job | `test_regeneration_shadow.py` | `ERROR: test_generate_steps` | `OK` |
| #78 review: a `CHANGED` run with a failed writer step lists all writers | `test_regeneration_shadow.py` | `FAIL: test_record_classifies_and_flags_false_eligible` | `OK` |
| #78 review: a moved or unreadable `main` recorded as `VERIFIED_NOOP` | `test_regeneration_shadow.py` | `FAIL: test_moved_or_unresolved_main_is_never_a_noop` | `OK` |
| #78 review: one `main` read fills before and after | `test_regeneration_shadow.py` | `FAIL: test_main_is_read_twice_by_observe` | `OK` |
| #78 Codex review: a control renamed out of discovery (`nottest_generate_steps`) | `test_regeneration_shadow.py` | exit 1: `CI-05: controls incomplete: missing ['Workflow.test_generate_steps']` | `OK` |
| #78 Codex review: a control conditionally skipped | `test_regeneration_shadow.py` | exit 1: `CI-05: controls incomplete: … skipped 1` | `OK` |
| #78 Codex review: an unlisted extra control | `test_regeneration_shadow.py` | exit 1: `CI-05: controls incomplete: … unexpected ['Extra.test_x']` | `OK` |
| #78 Codex review: the inventory gate always passes | `test_regeneration_shadow.py` | `FAIL: test_incomplete_results_are_refused` (5 failures); `verdict` refuses `FAILED` | `OK` |
| Post-merge: the prior receipt's evidence not printed | `test_regeneration_shadow.py` | `FAIL: test_positive_fixed_point_is_eligible` | `OK` |
| Post-merge: the producer always reported authenticated | `test_regeneration_shadow.py` | `FAIL: test_positive_fixed_point_is_eligible` | `OK` |

The plant that drops the producer's run check survives, as an equivalent
mutant: the kernel compares the receipt's run and attempt with the
provider's latest run, so it refuses the same receipt.

**What this is not.**

- It is not a saving: nothing is skipped.
- It has not yet run on a host. The first `main` push or scheduled run after
  merge must upload a receipt, and the second must read it.
- Scheduled runs have not fired since 2026-11-28 13:44 UTC (cause not
  visible to the API), and the kernel makes every non-schedule event `FULL`.
  So until schedules resume, every hosted prediction is `FULL` by event.

## A cited facet module written in parts (UE-30, #83)

**Model (R3, R5).** Writing a module in parts is registered as `UE-30` (`model/ids.toml`, `features/suites/engine.feature`, `CONFORMANCE.md`). The refusal that remains, a module that cannot be parted, is the existing typed `ModuleTooLarge` (exit 8). `project::tests::a_module_of_separate_records_beyond_the_limit_is_written_in_parts_ue_30` and `a_record_alone_beyond_the_limit_is_the_typed_error_ue_30` carry the ID.

`uorust project` on block/buzz at `712e890f` (35 crates) with #70's
cfg-variant fix refused the whole run:
`the module src/Interface.lex.tex is 5216774 bytes, beyond the
max_file_bytes of 4194304`. `sized()` already wrote the Design module, which no
file cites, in parts. It wrote Interface whole because `model/ids.toml` and
the feature suites cite its records. Without #70, main `ebfb8d94` stops before
this, at #37's `has more than one row`.

`sized()` now parts any module of separate records, and reports each record a
later part took (`Parted`). The register and the suites are written from that
report, as is a refused collision in the frontier. `within_limit()` then
refuses any file that still cites a moved record by its old ID
(`Module::name`, not the tail of a longer module name), with `ModuleTooLarge`
for the whole module. A module of exactly the limit stays whole. One byte over
is parted. A record alone beyond the limit leaves its module whole for the
existing typed error. Part names and boundaries follow declaration order, so
the output does not depend on hash or filesystem order.

On buzz (built on host with #70 merged), the run writes 111 files:
`Interface` 4,164,088 bytes and `Interface2` 1,053,238 bytes;
`Design` 4,100,130 and `Design2` 3,405,012. Total source is 14,678,990 bytes,
against the 67,108,864 that `max_total_source_bytes` allows. A second run is
byte-identical, and `uorust check` reports the projection current.
`model/ids.toml` names 132 records in `Interface` and 315 in `Interface2`.
The `lexlean verify` and `prismpm check` results for this projection are
not established yet: see the PR.

| Plant | Test that refused it | Diagnostic |
| --- | --- | --- |
| register rows not renamed | `a_parted_interface_is_cited_by_the_part_of_each_record`, `a_refused_collision_names_the_part_its_record_is_in` | `a projection: ModuleTooLarge { module: "src/Interface.lex.tex", bytes: 42681, limit: 14227 }` |
| collision refusal not renamed | `a_refused_collision_names_the_part_its_record_is_in` | `ModuleTooLarge { module: "src/Interface.lex.tex", bytes: 5083, limit: 3318 }` |
| stale-citation gate disabled | `a_stale_citation_of_a_moved_record_is_the_typed_error` | `left: Ok(())`, `right: Err(ModuleTooLarge { .. })` |
| boundary dropped (`MyDesign::`, `X.Design::` counted) | `a_stale_citation_of_a_moved_record_is_the_typed_error` | `left: Err(ModuleTooLarge { .. })`, `right: Ok(())` |
| a module at the limit parted (`>=`) | `a_module_at_the_limit_is_whole_and_one_byte_beyond_it_is_parted`, `a_module_of_separate_records_beyond_the_limit_is_written_in_parts_ue_30`, `a_parted_interface_is_cited_by_the_part_of_each_record` | assertion `left == right` failed |

Each plant was restored, and `project::tests` passes 30 of 30.

## A literal NFC would change is residue, never rewritten (UE-31, #87)

**The gap.** LexLean source must be Unicode NFC (LLL1003), and its canonical form writes every character raw. A Rust literal whose scalar sequence NFC would change, such as the CJK compatibility ideograph U+F900 in a char range, was written raw into the projection. The projection then failed `lexlean verify` and `prismpm check`.
- Normalizing would change the literal's value (U+F900 becomes U+8C48).
- An escape keeps the value but is not canonical: `lexlean fmt --check` fails it, and `lexlean fmt` writes it back raw. This was checked in the pinned SDK (#87 comment 7300305588).

**Change.**
- `exact_string` returns `None` for text that is not NFC.
- The two literal arms of `literal_of` state the residue reason inline: `NOT_NFC`, or the existing `PERCENT` for a percent sign. A separate helper would be one more uncertified translator function, which UE-18 refused at `7aab6af6`.
- Every NFC literal of any plane lifts as before.
- The capability is registered as `UE-31` (`model/ids.toml`, `features/suites/engine.feature`, `CONFORMANCE.md`).

**Test.** `lift::tests::a_literal_nfc_would_change_is_residue_ue_31`:
- refused with `NOT_NFC`: U+F900 as a char and as a match-range bound, U+212B, and `e` + U+0301;
- still lift: U+00E9, U+20000 and a U+3400..U+9FFF range.

**Controls, run in the pinned SDK at `03ee891d`.**

| Plant | Result with the plant | Restored |
| --- | --- | --- |
| Missing refusal: the NFC check in `exact_string` removed | `FAILED`: the literal lifts raw (`body: "豈"`) | passes |
| Incorrect refusal: `PERCENT` stated for a literal that is not NFC | `FAILED`: `Err(Form("a string with a percent sign, …"))` where `NOT_NFC` is expected | passes |

**Not covered.** `lex::escape` and `embed::mir_string` are out of scope here, per the #87 admission review.

## The translator ratchet before merge (CI-07, #67)

**The question.** The translator ratchet (UE-18's growth refusal on
registers generated from source, `just ratchet`) ran only in certified.yml's
gate, after a change reached `main`. A pull request that grew the
hand-written translator was refused once it had merged. The owner approved
option (b) on #67: a read-only `pull_request` job in `certified.yml`.

**The job.** `pr-ratchet` runs on `pull_request` into `main` with the push
trigger's paths. It holds `contents: read` alone. Its only action is the
pinned checkout, at full depth with `persist-credentials: false`. No step is
given `GH_TOKEN`, `github.token` or a secret, and none uploads an artifact.
There is no `pull_request_target`. It runs once, on amd64, through
`scripts/ci/sdk.sh`; main's gate still runs the ratchet on both
architectures.

**Identities.** The checkout is GitHub's prospective merge commit
(`refs/pull/N/merge`, `github.sha`). `scripts/ci/pr_ratchet.py bind` takes the
event's `pull_request.base.sha`, `pull_request.head.sha` and `github.sha`
through the environment, never interpolated into the script. It refuses
with `CI_RATCHET_BINDING_REFUSED` (`model/ci-ratchet-diagnostics.toml`)
unless:

- each is a full 40-hex id that resolves to itself as a commit in the
  history (an annotated tag's id, a ref name, `HEAD~1` or an abbreviation
  is refused);
- `HEAD` is the merge, its first parent the base and its second the head;
- no tracked file differs from the merge.

It refuses with `CI_RATCHET_BOUNDARY_REFUSED` when the base and the merge
select different SDK images in `prismpm.lock` (or a mutable or missing one),
or differ in `rust-toolchain.toml`: their registers would come from
different compilers. It refuses with `CI_RATCHET_EVIDENCE_REFUSED` when
either side lacks a readable `frontier.toml` or
`crates/certified/manifest.toml`. It prints the bound base, head, merge,
merge tree, SDK image, toolchain digest and the evidence digests to the step
summary.

**The comparison.** The job then runs `just ratchet <base sha> strict`. The
strict mode runs `pr_ratchet.py evidence` on the base before it removes,
builds or dumps anything, so a base without its register or manifest, or a
base not named by its full id, fails closed. The old fallback, which
compared the head with itself when the base had no register, is refused in
strict mode. Without `strict`, main's `just ratchet HEAD~1` is the recipe it
was. The merge is measured against the base it lands on, not the head's fork
point: `a_merge_is_measured_against_its_base_not_its_fork_point` (ci.rs) has
a merge whose two sides each pass against the fork point and which the
ratchet refuses against the base.

**Guards.** `plan`, the `export` matrix, the `diagnose` matrix, `land`, the
`gate` matrix and `agree` each begin their condition with
`github.event_name != 'pull_request'`, with no top-level `||` after it.
Main-push and dispatch behaviour is unchanged: an added condition without a
status function keeps GitHub's implicit `success()`. Concurrency keeps the
group `certified-${{ github.ref }}`. A pull request's ref is its own, and
`cancel-in-progress` is true only for `pull_request`, so a newer push
supersedes its run while main's queue is never cancelled.

**Forks.** This is reasoned and statically checked, not observed. A fork's
`pull_request` run gets a read-only token and no secrets. The job asks for
no more than `contents: read` and reads no secret, and its checkout of
`refs/pull/N/merge` is in the base repository. So it should run the same for
a fork as for a branch. The repository's approval setting for first-time
contributors' workflows still applies.

**Tests.** `scripts/ci/test_pr_ratchet.py` (25 tests) is run by `ci_ci_07`.
`verdict` judges it, and the suite checks its own exact control inventory,
as CI-03's and CI-05's do. It covers:

- binding and boundary cases, in real git histories where main moved after
  the head forked;
- the Justfile's `ratchet` body run as just runs it, with a cargo that
  records its arguments;
- an audit of `certified.yml`, with 22 in-test plants of the workflow.

| Plant | Check | Result with the plant | Restored |
| --- | --- | --- | --- |
| Second-parent check removed | `test_pr_ratchet.py` | exit 1: FAIL `Binding.test_parents_other_than_the_base_and_head_are_refused` | `OK` |
| First-parent check removed | `test_pr_ratchet.py` | exit 1: FAIL `Cli.test_bind_prints_the_record_or_a_modeled_refusal`; FAIL `Binding.test_parents_other_than_the_base_and_head_are_refused`; FAIL `Binding.test_the_fork_point_never_stands_in_for_the_base` | `OK` |
| Full-id check removed | `test_pr_ratchet.py` | exit 1: FAIL `Binding.test_a_revision_not_named_by_its_full_id_is_refused` | `OK` |
| Resolved id not compared | `test_pr_ratchet.py` | exit 1: FAIL `Binding.test_an_annotated_tags_id_is_not_a_commit_id` | `OK` |
| HEAD not compared with the merge | `test_pr_ratchet.py` | exit 1: FAIL `Binding.test_a_checkout_other_than_the_merge_is_refused` | `OK` |
| Parent count unchecked | `test_pr_ratchet.py` | exit 1: ERROR `Binding.test_a_commit_that_is_not_a_merge_is_refused` | `OK` |
| Changed checkout taken as the merge | `test_pr_ratchet.py` | exit 1: FAIL `Binding.test_a_changed_checkout_is_refused` | `OK` |
| SDK images not compared | `test_pr_ratchet.py` | exit 1: FAIL `Boundary.test_a_changed_sdk_image_is_refused` | `OK` |
| Toolchains not compared | `test_pr_ratchet.py` | exit 1: FAIL `Boundary.test_a_changed_toolchain_is_refused` | `OK` |
| Evidence presence only, not parsed | `test_pr_ratchet.py` | exit 1: FAIL `Boundary.test_missing_or_unreadable_evidence_is_refused` | `OK` |
| Merge evidence not checked | `test_pr_ratchet.py` | exit 1: ERROR `Binding.test_the_exact_merge_is_bound`; FAIL `Boundary.test_missing_or_unreadable_evidence_is_refused` | `OK` |
| Mutable SDK image accepted | `test_pr_ratchet.py` | exit 1: FAIL `Boundary.test_an_unestablished_boundary_is_refused` | `OK` |
| Strict ratchet without the evidence check | `test_pr_ratchet.py` | exit 1: ERROR `StrictRecipe.test_a_base_without_its_register_fails_closed`; ERROR `StrictRecipe.test_the_strict_check_precedes_every_build`; FAIL `StrictRecipe.test_a_base_not_named_by_its_full_id_fails_closed`; FAIL `StrictRecipe.test_a_base_without_its_manifest_fails_closed` | `OK` |
| Evidence check on the wrong mode | `test_pr_ratchet.py` | exit 1: ERROR `StrictRecipe.test_a_base_without_its_register_fails_closed`; FAIL `StrictRecipe.test_a_base_not_named_by_its_full_id_fails_closed`; FAIL `StrictRecipe.test_a_base_without_its_manifest_fails_closed`; FAIL `StrictRecipe.test_mains_unstrict_ratchet_is_unchanged` | `OK` |
| Land unguarded in the committed workflow | `test_pr_ratchet.py` | exit 1: FAIL `Workflow.test_each_planted_defect_is_refused`; FAIL `Workflow.test_the_committed_workflow_passes` | `OK` |
| Export matrix unguarded in the committed workflow | `test_pr_ratchet.py` | exit 1: FAIL `Workflow.test_each_planted_defect_is_refused`; FAIL `Workflow.test_the_committed_workflow_passes` | `OK` |
| `pr-ratchet` inherits the workflow's permissions | `test_pr_ratchet.py` | exit 1: FAIL `Workflow.test_each_planted_defect_is_refused`; FAIL `Workflow.test_the_committed_workflow_passes` | `OK` |
| Superseded PR runs not cancelled | `test_pr_ratchet.py` | exit 1: FAIL `Workflow.test_each_planted_defect_is_refused`; FAIL `Workflow.test_the_committed_workflow_passes` | `OK` |
| A control renamed out of discovery | `test_pr_ratchet.py` | exit 1: `CI-07: controls incomplete: missing ['Binding.test_a_changed_checkout_is_refused'], unexpected [], ran 24 of 25, skipped 0` | `OK` |
| A control conditionally skipped | `test_pr_ratchet.py` | exit 1: `CI-07: controls incomplete: missing [], unexpected [], ran 25 of 25, skipped 1` | `OK` |
| The inventory gate always passes | `test_pr_ratchet.py` | exit 0: `FAILED (failures=5)`, which `verdict` refuses; FAIL `Inventory.test_incomplete_results_are_refused` | `OK` |
| A merge measured against the fork point (`&fork` for `&base`) | `a_merge_is_measured_against_its_base_not_its_fork_point` | panicked: `the merge grows the translator past its base: 2` | passes |

The strict fallback refusal in the recipe (`elif [[ -n $strict ]]`) survives
its removal: the evidence check before it already refuses every base it
could catch. It is kept as a second refusal.

**In the pinned SDK.** `qualify.sh` staged `77ab9ea` in the pinned SDK image. Its log is
`bench/logs/c9plants-77ab9eab.log`, sha256
`3310b4110d9f01cd8cb4b87c2c01572cc182c940cfde19e96e161d4ffa6c0665`. The run
built GitHub-shaped test merges onto `main` (`ebfb8d9`) with `git merge
--no-ff`, which gives parents base then head:

| Case | Command | Result |
| --- | --- | --- |
| Suite | `test_pr_ratchet.py` | `Ran 25 tests`, `OK` |
| Bound merge `758ee5d` | `bind` | exit 0 |
| Incorrect head | `bind --head <main>` | exit 1 `CI_RATCHET_BINDING_REFUSED`: second parent is `77ab9ea`, not the event's head |
| Incorrect merge | `bind --merge <head>` | exit 1 `CI_RATCHET_BINDING_REFUSED`: the checkout is not the event's merge commit |
| `HEAD~1` or `main` as the base | `bind`, and `just ratchet HEAD~1 strict` | exit 1 `CI_RATCHET_BINDING_REFUSED`: not a full 40-hex commit id |
| Base without `frontier.toml` | `just ratchet <base> strict` | exit 1 `CI_RATCHET_EVIDENCE_REFUSED` in 0 s, no `target/ratchet` made |
| Base without the manifest | `just ratchet <base> strict` | exit 1 `CI_RATCHET_EVIDENCE_REFUSED` |
| Base with an unreadable register | `just ratchet <base> strict` | exit 1 `CI_RATCHET_EVIDENCE_REFUSED` (`TOMLDecodeError`) |
| Head changes `rust-toolchain.toml` | `bind` | exit 1 `CI_RATCHET_BOUNDARY_REFUSED` |
| Head changes the SDK image | `bind` | exit 1 `CI_RATCHET_BOUNDARY_REFUSED` |
| Unchanged baseline (the candidate's merge) | `just ratchet <base> strict` | exit 0, `507 translator functions uncertified, none more than in the base`, 917 s |
| main's gate, unchanged | `just ratchet HEAD~1` on `77ab9ea` | exit 0, the same 507, 919 s |
| Plant: `pub fn planted_growth` in `lift.rs`, committed register not regenerated (stale) | `bind`, then `just ratchet <base> strict` | bind exit 0. Ratchet exit 1: `508 uncertified translator functions, 507 in the parent`, `uorust::lift::planted_growth: lifted as Behavior::plantedGrowth, not yet certified`, 898 s |

**Runner cost.** The per-run cost is one amd64 job. Its ratchet step runs the same
command main's gate runs, including the SDK pull. Source: `gh api
.../actions/runs/<id>/jobs` for main's gate jobs in runs 44628934245,
44641124245, 44655362640, 44860428228, 44868653642 and 44997524326, step
"The ratchet against the parent commit". On `ubuntu-24.04` that step took
673, 680, 677, 678, 691, 707, 926, 678, 660, 677, 686 and 796 s: median
about 680 s, range 660 to 926 s. Checkout and setup added about 6 s. So
one pull-request run costs roughly 11 to 16 runner minutes. It runs only
when a push to the pull request touches the trigger paths, and superseded
runs are cancelled. The repository is public, so standard runners carry no
billed minutes, but they share the organization's concurrency. The pinned
SDK here took 898 to 919 s, on a different machine.

**What this is not.** It has not run on a hosted pull request. The draft
pull request's first run gives the real binding (whether GitHub's
`refs/pull/N/merge` parents equal the event's base and head) and the real
runner seconds. Fork behaviour is reasoned, not observed. Coordination with
#65: VR-01 measures the whole register's lifted, residue and unlifted counts
against the committed parent register under `just vv`. CI-07 is the
translator-scope count, generated from the sources of both commits, before
merge. Neither replaces the other, and their files overlap only in appended
rows and sections.

## The packaged compiler identity (PR #32)

`crates/uorust/src/project.rs` read its compiler semantics with
`include_str!("../../../app/lexlean.lock")`, a file outside the crate, so
the crates.io tarball did not compile: install.yml's `package` job command,
`cargo publish --dry-run --locked -p=uorust-certified -p=uorust`, exits 101
on `41525ff` with `couldn't read src/../../../app/lexlean.lock` at
`src/project.rs:498` and `failed to verify package tarball`. The crate now
embeds only the 64-hex identity, `crates/uorust/assets/compiler-semantics.txt`
(inside its `/assets/**` include); `just self-model-write` copies it from
`app/lexlean.lock` after `lexlean lock`, and `just self-model-check` derives
the expected bytes from `app/lexlean.lock` and compares the committed copy.
The self-model-check obligation declares the file, so the factory was
exported again, and `frontier.toml` was rewritten by `just register`. The
same dry run exits 0 with the fix. `package-smoke.yml` runs that command on
pull requests that touch the crates or their packaging inputs; install.yml
does not run on pull requests, and its push paths omit crate sources.

Each plant made on `dbfef3c` in the pinned SDK image, in one run:

| Plant | Check | Result with the plant | Restored |
| --- | --- | --- | --- |
| The asset's last hex digit altered (`…6721e` for `…6721d`) | `just self-model-check` | exit 1: `self-model: crates/uorust/assets/compiler-semantics.txt is not what scripts/self-model writes; run just self-model-write`, with the one-line diff | `self-model: every generated file matches its generator`, exit 0 |
| The asset deleted | `just self-model-check` | exit 1: the same message, and `diff: …/compiler-semantics.txt: No such file or directory` | as above |

Not covered: a lock whose `compiler_semantics` line is absent or malformed
refuses with `self-model: compiler semantics missing`, which was not
planted here.
