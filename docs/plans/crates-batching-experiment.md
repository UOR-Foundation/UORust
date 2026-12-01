# Crates batching: singleton vs two-crate controlled experiment (#28, lane D)

Status: **protocol prepared; not run.**

- Running it needs a hosted dispatch of an experiment workflow.
- It also needs owner-agreed acceptance thresholds, listed under
  "Decisions needed".
- Nothing here changes `crates.yml`.

The boundary design follows the handoff matrix kernel (offline, 28/28 tests).
The correctness oracle is CI-03's admission receipt.

## Question

Does packing two planned crates into one shard job lower runner-seconds
without changing any crate's outcome or register, and without letting one
crate's failure or cost harm the other?

## Baseline

**Measured** (run 46117428696; recorded in #28):

- 258 crates jobs, 89,021 assigned runner-seconds;
- 33,939 s of repeated SDK and source setup, median 109 s per shard;
- 94.86% of sampled setup is SDK image acquisition (11 sampled logs, not
  extrapolated).

**Projected** (handoff replay, idealized 20 slots):

- runner time down 248.48 minutes per run with two-crate shards;
- longest shard 30.92 minutes, against 28.07 for singletons;
- makespan 68.55 minutes, against 76.20.

**Not measured:** any of these projections.

## Arms

Both arms run in one experiment workflow, on a branch, never on `main`. They
have:

- the same commit;
- the same pinned SDK digest;
- the same frozen cohort of exact `name@version` (crates.io checksum);
- the same runner label;
- no push: the merge step runs admission only and keeps the receipt.

| Arm | Shard | Per-crate state |
| --- | --- | --- |
| S (control) | one crate per job, today's shard | — |
| B (treatment) | two crates per job, run one after the other | Separate `TMPDIR`, target dir, register dir and attempt file per crate. One SDK pull. `timeout` per crate set to its own budget. A failure of the first does not skip the second |

Order within a B pair: alphabetical. Each arm is run twice, S then B, then B
then S, to expose cache and queue order effects.

## Cohort (frozen before any run)

About 40 crates, selected deterministically from the ledger by measured cost:

- **cost strata:** 10 fast (< 5 min), 20 typical, 10 slow (> 20 min);
- **8 known terminal failures:** crates the ledger records as not building,
  for example ones that need a system library;
- **2 planted controls:**
  - a nonexistent version, which fails at fetch;
  - a crate whose build exceeds its per-crate timeout.

B pairs each planted control with a fast crate.

## Correctness controls (all must hold; any failure stops the experiment)

1. **Register parity.** Compare each crate's (`kind`, `register`) across the
   arms. `register` is the register-only digest: SHA-256 over its sorted
   `<name>/*.toml` paths, sizes and SHA-256, or none for an attempt-only
   artifact. It must be equal, and so must the `kind`, register-bearing or
   attempt-only.
   - The full `manifest` stays the custody record and is not compared: it
     includes the attempt's seconds, which legitimately differ between runs
     of the same output.
   - Attempt seconds are compared as a metric, not for equality.
   - Positive control: identical register bytes with different seconds pass.
     Negative controls: changed register bytes fail, and register-bearing
     against attempt-only fails. Both are tested in `test_admit_crates.py`.
2. **Outcome parity, typed.** For every crate of the frozen cohort's exact
   `name@version` inventory, both arms' receipts must hold one row, with no
   missing or extra rows; `verdict` enforces this against the plan. The rows
   must agree on:
   - status (admitted, absent or refused);
   - the shard's typed outcome, its lift step's conclusion, `lift`;
   - its upload step's conclusion, `upload`.

   Admission status alone cannot distinguish a successful lift from a failed
   attempt that still uploaded its seconds; `lift` does. A typed HTTP 429
   retry and unknown errors stay pending and are never made terminal.
3. **Failure isolation.** In B, the fast partner of each planted control is
   admitted with the singleton manifest digest. The planted timeout ends
   only its own crate, at its own deadline.
4. **Identity.** Each artifact's name equals its planned crate, as CI-03
   enforces. No artifact appears for a crate outside the cohort, and the
   receipt's run ID and SHA equal the experiment run's.
5. **No writes.** No ref changes on the remote: no push and no dispatch.

## Measurements (per arm, from the jobs and steps API)

- Runner-seconds: sum of `completed_at − started_at` over shard jobs.
- Setup seconds: SDK pull plus fetches, by step.
- Translation seconds.
- Queue time.
- Makespan.
- The longest shard.
- 429 counts and retries.
- Cancelled or failed work.

These are timestamp durations, not billed minutes. Billing is reported only
if the provider exposes it.

## Security trade-off to decide before running

B puts two crates' untrusted builds on one runner, which can reach the Docker
socket. CI-03 contains one shard's reach to its own crate's register;
batching gives one crate's build reach into its partner's working state on
that runner.

The experiment therefore draws only crates already in the ledger. Any
adoption needs the owner to accept, or mitigate, that loss of isolation
between partners. A mitigation would be one container per crate with no
Docker socket.

## Decisions needed before a hosted run

- The minimum runner-seconds reduction worth adopting. The proposal is
  ≥ 15%, with both B runs agreeing within 5 points.
- The tolerated makespan regression. The proposal is ≤ 10%.
- Acceptance of the isolation trade-off, or a mitigation.
- Authorization to dispatch the experiment. The estimated cost is about 2 ×
  (40 singleton + 20 batched shards) at a median of about 20 runner-minutes
  each, roughly 2,400 runner-minutes. It is a cost, not a saving.

## Implementation sketch, once authorized

- **Batched shard.** Through `scripts/self-model/engine.py`'s `crates(w)`, an
  `experiment` workload renders the batched shard.
  `scripts/mir/ledger.py plan-crates` emits pairs under the handoff kernel's
  rules: at most two crates; previous full cost plus a 300-second reserve
  within budget; unknown cost runs alone.
- **Comparison.** A comparison script reads the two arms' admission receipts
  and the jobs API. It needs its own registered ID, tests and planted
  defects. Each of the five controls gets a plant, for example a forced
  digest mismatch or a partner failure that leaks.
