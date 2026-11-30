# CI Guard measurements, 2026-11-30 (#28)

Every figure below is a timestamp duration (`completed_at − started_at`) from
the GitHub jobs and steps API, or log timestamps, not billed minutes. No
hosted run was dispatched to produce any of them.

## 1. C3 after merge (`main` `8ac55497`)

| Job | Revision | Writer attempts | GH013 refusals | Total | After first refusal | Ends |
| --- | --- | --- | --- | --- | --- | --- |
| 140963108244 (#66 cohort) | `f1282355` | 4 | 4 | 73.07 min | 39.05 min | success (false green) |
| 140944449319 (#66 cohort) | `f1282355` | 5 | 5 | 76.82 min | 45.85 min | success (false green) |
| **141579753755** (post-C3) | `8ac55497` | **1** | **1** | **24.88 min** | **0.05 min** | **failure, exit 4** |

- **Measured:** the post-C3 job ran the writers once and ended at its first
  refusal: `##[error]push: … failed without losing a race`, then
  `generate: … the writers do not run again on it`.
- **Projection, not a measurement:** the old code would have run 3–4 more
  writer attempts, as its cohort did. That projects about 42 avoided minutes
  per refused generate run, the mean post-refusal tail of the two matched
  jobs.
- **Not comparable:** the post-C3 first attempt (24.83 minutes) and the
  cohort's (30.98 and 34.02 minutes) ran on different triggers and caches.
  The 6–9 minute difference is not attributed to C3.
- **All post-merge runs on `8ac55497`:** 132.65 runner-minutes over 10 runs.
  That is bootstrap 72.87, generate 24.88, install 13.52, pages 10.18,
  translator-pin 9.08, and the rest under 2.
- **No AFTER cohort exists yet.** Scheduled runs of every workflow stopped
  after 2026-11-28 13:44 UTC, though every workflow is `active`, so there
  has been no hourly generate since.

## 2. Bootstrap proof-cache reuse

There are 49 `acceptance` jobs in the last 40 bootstrap runs (2026-11-20 to
11-30; 39 amd64, 10 arm64).

- **Reuse:** every completed acceptance job restored the cache key
  `prism-proof-<OS>-<arch>-sdk-<digest>-lean-<version>-<inputs>` and logged
  `app: reused attestation <64 hex>: it resolves and binds these exact proof
  inputs`. There were 0 misses and 0 fresh verifications in the window.
- **Exceptions:** run 45057325423 failed at 856 s, before reuse; run
  45000447231 was cancelled.
- **Exact inputs:** the key binds the SDK digest, the Lean version and the
  proof-input digest. `xtask proof-reuse` re-resolves and binds the inputs
  before accepting. A change to any input is a new key and a fresh
  `prismpm --project app verify`.
- **Not measurable from this window:** the saving per hit, because no miss
  occurred to compare with. Its negative controls are unit tests
  (`xtask/src/proof.rs`). A hosted miss has not been observed.
- **Gate step** (successful jobs): amd64 median 1,523 s (n=37); arm64 median 1,922 s (n=10).

## 3. Chromium installation

**try-page** "Install Chromium": median 27 s, mean 29.5 s, max 45 s (n=34).
Job 141579753921 on `8ac55497` splits as follows:

| Part | Time | Share | Cacheable? |
| --- | --- | --- | --- |
| apt dependencies | 24.6 s | 75% | No: system packages, not the browser cache |
| browser downloads (Chrome for Testing, FFmpeg, headless shell, about 280 MB) | 7.6 s | 25% | Yes |

- **The apt part is needed.** It installs 9 packages the runner image lacks:
  `libasound2t64`, which Chromium needs to launch, and the fonts the
  screenshots and content checks render with.
- **Conclusion: no change.** A browser cache could save at most the 7.6 s,
  less the restore time of about 280 MB, and adds a save on every miss plus
  cache storage. There is no evidence of a net benefit worth the complexity.
- **pages:** the install is inside "Assemble the page", median 25 s for the
  whole step (n=32). The same conclusion holds.

## 5. Runner disk

From the `df -h /` that `bootstrap.yml`'s "Reserve disk for the locked SDK"
prints after it deletes `/usr/local/lib/android`, `/usr/share/dotnet`,
`/opt/ghc` and CodeQL:

| Runner | Root size | Free after reclaim | Reclaim step |
| --- | --- | --- | --- |
| ubuntu-24.04 | 145 GB | 104–107 GB (38 jobs) | median 91 s, mean 92.5 s, 46–164 s; 3,609 s over 39 jobs |
| ubuntu-24.04-arm | 145 GB | 113 GB (10 jobs) | median 8 s, 3–16 s |

- **Evidence the reclaim is unneeded.** The core, std and crates shards and
  generate run the same 21.6 GB SDK image through `scripts/ci/sdk.sh`
  without any reclaim.
- **Not established:** free space before the reclaim, and peak usage during
  the gate. Neither is logged.
- **Projection, not a measurement:** dropping the reclaim on amd64 would save
  about 92 s per amd64 acceptance job.
- **Blocked:** the step lives in `bootstrap.yml`, a template-locked file
  (`template.lock`). Changing it needs the #69 authorization, so this is
  recorded, not done.

## 6. Crates-merge artifact retrieval (for CI-03, #78 review)

- **Download.** The old merge's "Fetch every crate's register" step ran the
  same pinned pattern download that CI-03 now uses. Over 13 runs from
  2026-11-17 to 11-28, each with 256 shards, it took 2–5 s, in merge jobs of
  25–43 s. Runs with 29 shards took 1–3 s.
- **Jobs read.** The run attempt's jobs listing for a 258-job run
  (46117428696) is 3 API pages. It took 10.0–10.7 s over 3 reads from a
  cloud container through its proxy; it is unmeasured on a runner.
- **What reconciliation must handle.** That inventory held 255 successful
  shards and 1 failure, the HTTP 429 shard.
- **The design #78's review held.** A per-crate `gh run download` loop,
  estimated at about 7 s per crate at 256 crates by the review, is replaced
  by this one download and one jobs read.
