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
5. Then the candidate is frozen at an exact SHA, and section 2 starts.

## 2. Final acceptance sequence (exact order, at the frozen SHA)

Steps 1 to 4 run locally in the digest-selected PrismPM SDK
(`$S/bin/qualify.sh`, flock-serialized). Steps 5 to 9 are hosted or owner
steps. None of them is dispatched before the freeze.

1. `just generate`. This runs fmt, self-model-write, fixtures,
   prove-fixture, prove, register and model-write. Outputs:
   - `frontier.toml`, `lift-verdicts.toml`, `CONFORMANCE.md`;
   - the fixture projections, including the thermostat library project;
   - the `app/` self model.

   Commit the generator output only. Discharges Q1, Q15, Q16, Q17
   (generate part) and Q20.
2. `just vv`, full. It must pass completely, including:
   - the UE-16 per-function admission against the parent register;
   - the UE-18 ratchet against main (CI=1, base main);
   - the library loop (`lexlean fmt --check`, `lexlean lock --check`,
     `prismpm check`, `prismpm verify`).

   Discharges Q2, Q3, Q17 (vv part) and Q19. If UE-16 refuses the two rows
   whose residue details embed closure line numbers, stop and take the
   owner's UE-16 design decision. Do not reposition code.
3. VR-01: compare the workspace frontier with main's. Any residual
   lifted-to-unlifted delta is an owner exception decision (Q5). None is
   authorized. Record the exact count and the rows.
4. `just certified-plan`. Record the roots, shards, carried, refused and
   diagnose counts.
5. Hosted, after owner go-ahead: `generate.yml` with export on the frozen
   SHA, then `certified.yml`. Land the certified packages, re-run UE-18,
   then run `certified-gate` (differential and fixpoint) on amd64 and
   arm64. Discharges Q4 and Q6.
6. One admission PR from `integration/accel-1` into main. It needs:
   - pr-ratchet, acceptance and the crates.io dry run;
   - devcontainer replay, the headless browser check and bootstrap;
   - the release dry run for the clearance batch and C50 (Q13);
   - Codex review, and independent approval by the accountable owner.

   Discharges Q7, Q8 and Q13.
7. Native Windows qualification (section 5). Discharges Q11.
8. After the merge to main:
   - ARM bootstrap verification and live Pages verification (Q9);
   - #22 CI-06 hosted-positive and moving-main terminal evidence (Q10);
   - the #83 buzz regression run (Q14).
9. #84, the Lean pin: only once an SDK with PrismPM #688 can be bound
   (Q12).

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
| Q8 | Codex review; independent approval by the accountable owner | GitHub | DEFERRED |
| Q9 | ARM bootstrap after main; live Pages (Pages corrections preserved) | hosted/live | DEFERRED |
| Q10 | #22 CI-06 hosted-positive and moving-main terminal evidence; owner native ledger fixture | hosted/owner | DEFERRED; local suite 10/10 x2 |
| Q11 | #85 native Windows UE-29, UE-32, UE-33 | Windows | BLOCKED: needs a workflow on main (owner) or a Windows host |
| Q12 | #84 Lean pin | upstream | BLOCKED: PrismPM #688 is open and unmerged |
| Q13 | Clearance batch and C50 release behaviour, Windows archive | hosted dry run | DEFERRED; local release suites pass |
| Q14 | #83 buzz regression on the final main | SDK | DEFERRED; #83 is closed |
| Q15 | SDK `uorust prove` verdicts for new MIR-path lowerings (R2 literal constants, R3, lane I) | SDK | DEFERRED to Q1 |
| Q16 | UE-28 export currency if model or foreign sources change | SDK | VERIFY at Q1 |
| Q17 | Library route: fixture library generate; `lift::refused` re-proof; vv library step | SDK | DEFERRED to Q1/Q2 |
| Q18 | #11 ID reconciliation through SB/SC | staging | IN PROGRESS: see `reconcile-11.md` |
| Q19 | UE-16 admission of two residue rows whose details embed closure line numbers (embedding_keys, words) | SDK | OPEN; the remedy is an owner UE-16 design decision, not code repositioning (196c2ca3 not merged) |
| Q20 | `just self-model-write` for `app/src/Guide.lex.tex`, `Quality.lex.tex`, `System.lex.tex` | SDK | DEFERRED to Q1 |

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

Procedure, at the frozen SHA, on `windows-2025` or an equivalent Windows host:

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

## 8. Owner decisions open

- The UE-16 per-function own-path clause (source #11), and the Q19 detail
  format.
- The #85 Windows workflow on main.
- Removal of the unused `prismpm-native-library-facets` patch row.
- Field erasure of Cell/RefCell (lane S proposal): +2 lifts; deferral
  recommended; would need a new ID.
- Q5: a VR-01 exception, only if the final residual is irreducible.
