# C47 writer migration checkpoint

Candidate only; not authorized for admission or deployment. All nine paths remain
open in #68 until independently verified. No provider credentials or settings
are changed.

## Ordinary generation

The main generate job runs all canonical writers at the event SHA with read-only
repository permissions and captures the whole non-ignored worktree in a temporary
Git index. The existing ordinary-output scope refuses unexpected changes, including
new files, locks, brand, workflow or source changes. It does not select a partial
subset of a mixed change. A separate runner signs the attempt-specific manifest;
the producer has no OIDC signing or App write credential. Branch-only dispatch
retains its prior route. No PR is admitted by either job.

This is not complete operational replacement: canonical generation also writes
mixed source/generated files (routes, Guide, System, fixtures, README, lock,
model and brand artifacts). Classify these against source semantics and explicit
authority before widening the consumer. The previous hourly brand-follow behavior
requires its own authorized proposal; do not silently lose it in final integration.
Full SDK generation and live signed artifact/PR verification are NOT_RUN.

## Remaining paths

| Path | Authority and remaining work |
| --- | --- |
| generate | Ordinary proposal and signature wired; mixed-scope and brand routes, provider qualification outstanding |
| core | Engine model + renderer; register/ledger scope and current-base census rules |
| std | Same model + renderer; separate register scope |
| crates | Same model + renderer; preserve shard admission and partial-failure verdict |
| certified | Certified artifacts and ratchet; preserve branch-only route, exact source-bound export |
| release-bump | Engine model + renderer; protected version authority, not ordinary output |
| translator-pin | Exact translator identity, never ordinary output |
| upstream | Audit upstream.py and repin.py independently; template/SDK/lock authority |
| release formula | Authorized release and checksum binding; separate scope from release publication |

Core, std, crates and release-bump are rendered by scripts/self-model/engine.py
from app/src/Engine.lex.tex. Change the model and renderer together and regenerate
under the pinned SDK, not by hand-editing generated workflow files. The existing
direct-main paths outside generate are not yet migrated. Do not advance this
candidate to admission until the remaining paths and final acceptance are satisfied.

## Library writer successor

Core and std now have a shared model-driven proposal route in the renderer and
separate trusted provider/workflow scopes. Scope is selected by the protected
adapter invocation, not a manifest field. Existing flat TOML register files
and the exact writer ledger are the only permitted changes. New/deleted module
files are deliberately refused and require an explicit route. The rendered
workflow files are NOT regenerated in this source-only commit; use the canonical
model writer before integration. The formal model must verify. Existing
CI-06 and #22 local census delivery tests are retained, not represented as
proof of the new path. Strict event-base delivery refuses any moved main;
restore moving-main progress via a reviewed retry/refresh design before
replacing the live census routes. No provider deployment or hosted test run.

## Crates transport scope

The crates writer has its own pinned workflow identity and permits only regular
flat TOML register modifications/additions/deletions and modification of its
existing ledger. Ordinary/core/std remain modification-only. Deletion carries
no ZIP entry, and reconstruction checks exact base objects and final commit.
This commit does not switch the crates workflow; partial refusal, admitted
receipt and failed-run custody still need a separate integration change.

## Crates renderer successor

The preparation job retains the existing shard reconciliation, receipt and
ledger generation. It validates the receipt before packaging, stores receipt
and plan, and emits an exact typed verdict. The independent signer runs only
on successful preparation. A separate read-only verdict job preserves a red
run for refusal. The trusted adapter reads the complete exact-attempt job
census; failed crates runs are eligible only when preparation and signer
succeeded and failures are confined to crate lift jobs or the verdict job.
Producer conclusion is retained separately from proposal and acceptance.
Partial proposals are not terminal acceptance. The existing 16 MiB/64 KiB
bounds remain; oversized runs fail closed. Re-run of partial attempts with
carried job identities, moved-base re-delivery, canonical rendering and live
qualification are not yet established. This does not authorize a live route.

PR metadata identifies the writer, provider conclusion, exact run attempt and
artifact. A failed census proposal is not relabeled as successful generation.

## Certified export successor

The main export sync now packages a separate certified proposal, allowing the
existing regular generated manifest, Cargo metadata, lib, adapter and named
root Rust files only (root additions/deletions permitted). No arbitrary source,
lock or target definition change. Existing branch dispatch remains separately
branch-bound. All four amd64/arm64 gate runs reconstruct the exact candidate
from the base-bound archive and manifest digest; strict ratchet compares a
changed candidate against the event base. No-change retains the parent ratchet.
Agreement includes identical proposal identity and output kappa; signing is
conditional on agreement and rechecks the manifest digest. PR strict ratchet
remains read-only. Main delivery still refuses failed workflow conclusions:
partial export/diagnosis behavior, moving-base refresh, manifest reuse and
representative size limits need qualification/reconciliation before cutover.
No live run or protected admission established.

Local qualification at candidate a8121a99: the producer, validation and policy
blobs were reconstructed byte-for-byte (Git blob IDs verified) and exercised
with the original 13 transport controls and 12 certified scope/transport smoke
checks, all passing. This is not execution of the expanded 23-control suite,
formal model verification, or actual SDK/provider qualification. The successor
adds exact matrix-artifact inventory and static CI-07 wiring assertions.

## Release-bump authority boundary (source component)

Separate release-bump producer workflow identity and exact path scope. A signed
manifest carries the exact successful Bootstrap run/attempt/head observation;
the protected adapter independently re-reads that run and attempt before
validation and before reservation. The release verifier recomputes cadence
from the ancestor's committed registers, enforces exact append-only history,
version-only hand-kept files, unchanged external Cargo dependencies and
unchanged LexLean package/compiler identities. install.sh retains mode 100755
only for this writer. No ordinary credential can be used for release-bump;
its dedicated PR-only credential is not provisioned. This does not grant tag
or publication authority. Renderer wiring, SDK verification and actual provider
permission enforcement remain outstanding. New offline tests are included in
the mandatory script suite inventory; no full suite result claimed here.

Release renderer successor: source-level Engine::proposalWorkloads and renderer
now include release. Exact event checkout, read-only Bootstrap metadata query,
ancestor check, distinct NO_CHANGE/DEFERRED, full candidate generation and local
semantic validation precede the separate digest-bound signing job. No direct
release-bump push or dispatch. Adapter isolation includes the separate release
credential and preserves the staging correction. Canonical workflow regeneration,
formal verification and actual SDK/provider qualification remain NOT_RUN.

## Translator pin proposal

The pin job checks out the exact main event, runs the existing locked-SDK app
verification, and packages only TRANSLATOR_REV. A changed pin must name the
built base exactly and carry a new well-formed BLAKE3 fingerprint. Identical
fingerprints retain the original pin and yield NO_CHANGE. A separate job
signs the digest-bound manifest. Consumer delivery requires its own pin PR
credential, separate from ordinary and release-bump authority. No direct
main push or moving-main rebase. Provider setup, full SDK run and live PR
qualification remain NOT_RUN. Corrected release-bump attestation subject to
manifest.json rather than the containing directory.

## Upstream authority

The scheduled watcher retains issue reporting and the protected template-update
proposal dispatch but has no contents-write or PR-write permission. Its repin
monitor reports green exact-head evidence and candidate patch rows without
editing, auto-merging, closing issues or dispatching post-merge actions. A
separate read-only frame job prepares at most one exact upstream patch removal,
validates unchanged frame inventory and byte hashes, and signs the manifest.
The protected upstream PR adapter independently checks merged fix ancestry,
canonical template default-branch ancestry and exact upstream lock bytes.
Frame additions/deletions or changed inventory require separate review; the
current frame inventory is explicit. SDK/brand/workflow changes are not granted
by this route. Dedicated upstream PR credential and live acceptance pending.

## Release formula

Separate read-only main-event workflow runs after release and daily, preserving
retry after an unrelated crates.io failure. Only Formula/uorust.rb may change.
The manifest carries the stable release ID, tag object, source and bounded
checksum table. Consumer reconstructs exact Ruby from canonical repository
metadata and independently matches the published checksum asset and every
required platform asset's provider digest, current release ID and tag object.
It refuses rollback, incomplete legacy assets and absent provider digests.
The new workflow ID is resolved by exact canonical path from the protected
provider (not from a manifest). Separate PR-only formula credential, no tag
or release permission, no direct main push. New workflow registration and
all live release/provider tests remain pending; do not claim publication.

Formula offline tests: exact helper blob 19b70f2ae2a8a6294fbde73236338534b0b1a758
and test blob 98c2454a93c6e48c73ff87f4c9b764c1689b9b9d; six tests passed,
log SHA256 dc845bfd240d3c5e026f8e96bc3eeeec612d689ac57bd279eb25abd7454e65a0.
Provider readback: latest v0.4.0 has four Unix archives and no platforms.json.
Only that historical version lacking its platform manifest is explicitly
DEFERRED; no formula or acceptance is emitted. New release evidence is not
weakened. Trigger restricts workflow_run to release.yml ID 415213708 and
same-repository source. Added cross-writer authority and environment isolation
controls (not yet executed at consolidated head).
