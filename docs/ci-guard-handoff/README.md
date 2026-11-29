# CI Guard #28 integration handoff

This branch is an evidence and implementation handoff, **not a merge candidate**. It carries the exact consolidated offline package containing the matrix, regeneration, release reconciliation and provider/artifact adapters with test and mutation evidence, baseline and integration instructions. No production workflow or locked file is changed.

- Base: `f128235548381e83418f045b8a6d7460839a9a53`
- Archive: `uorust-ci-adapters.zip`
- SHA-256: `e25d402427a4dfd14f4c5a6e359b254bcb5d31d8618c9d0a8a7a7afae37cbd3e`
- Git blob: `85943e1b0d88675541675a85c28d0027bb52ffae`
- Size: 58,837 bytes
- Recorded fixture result: 152/152 (104 prior policy fixtures + 48 adapter fixtures); native/production qualification NOT_ESTABLISHED.

## Handoff to the local operator

Fetch this branch without checking it out in an active worktree. Verify the archive hash and unpack outside the repository. In PowerShell use a binary-safe extraction method (e.g. Python subprocess.check_output with git show; do not pipe binary ZIP data through older PowerShell redirection). Read the package README and integration/README.md, rerun the included suites, and adapt components into canonical repository-owned code in separately reviewed branches. Do not merge the archive branch or copy synthetic trust callbacks into production.

Prioritize C3 (#66); #47 automated delivery, #48 release authority, and #69 lock exception remain separate owner decisions. Remain on template contract 1. Qortara Logic #476 requires a qualified correction. Preserve complete pinned-SDK just vv and Qortara gates. Scope is CI optimization, not a replacement architecture. No new hosted CI intentionally dispatched for this transfer. See issue #28 for the recorded evidence and admission conditions.
