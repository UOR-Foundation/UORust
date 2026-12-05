# Capability ID allocation (accelerated delivery, batch 1)

Central allocation, owner decision of 2026-12-03: allocate unique capability
IDs centrally and preserve admitted identities. Integration base: main
`9447f81e8dfd17f574a6569a423a13d0ab23b741`. IDs have the register's form, two
capital letters, a hyphen and two digits.

## Admitted (unchanged)

Every ID in `model/ids.toml` on main keeps its number and meaning. These
include UE-01 to UE-20, UE-30 (#83) and UE-31 (#87).

## In-flight allocation

| ID | Owner | Capability |
| --- | --- | --- |
| UE-29 | #86 (fixes #85) | Registry links refused on a host without directory links. An amendment for supported Windows behavior is carried by lane C. |
| UE-32, UE-33 | Lane C, #90 | Native directory links with early refusal and atomicity; Windows path normalization and membership |
| UE-37 | #97 (E2) | Offsets of an array's element pointer (provisional until admitted) |
| CI-08 | C47 clearance lane (confirmed at integration 266ca18c: unique across main, staging and every remote branch; registered in model/ids.toml with its scenario, conformance test and CONFORMANCE.md row) | Ordinary generated-output proposal producer and independent validator; no provider or admission authority |
| CI-09 | C47 clearance lane (confirmed at integration 4cb00712: unique across main, staging, every remote branch and the active lane worktrees; registered in model/ids.toml with its scenario, conformance test and CONFORMANCE.md row) | Offline provider-evidence consistency and bounded outer-archive verification, not live authentication or admission |
| VR-01 | Lane B, #65 | Workspace frontier: lifted, residue and total unlifted, each independent |
| UE-21 | #45 | As claimed on #45 |
| UE-22 to UE-28, UT-01 | #15 stack (`wip/agent7-contrib-13-15`) | As claimed there |
| UE-39 to UE-41 | #12 lane (`lane/d12-solana`) | Solana lift: slice extension, `&mut` buffer threading, unnamed generic parameters |
| SB-01 to SB-77 | #11 | Preserve the original reservation: UE-21..UE-29 and UE-32..UE-99 |
| SB-78 to SB-99; SC-01 to SC-16 | #11 (proposed extension, pending integration confirmation) | Reserve remaining IDs for UE-30..UE-31 and UE-100..UE-135; no change to registered IDs |
| UE-43 to UE-45 | D45-4A / D2 / C | Native-library projects, inert dependency resources, qualified library claims and shared-name resolution; already present in staging |
| UT-02 | Lane E45b, #45 ownership reading (4eca3790, 30bf9327), owner decision D-1204-3 | How the program holds each type (owned, shared, interior-mutable) read from the embedding and stated as `[[holding]]` rows of frontier.toml. Checked 2026-12-04 against model/ids.toml, this file, every remote branch, every local branch (lane/*) and integration/accel-1 f4ce20da: UE-01 to UE-99 are each registered in model/ids.toml on some branch (UE-34 to UE-36 on wip/agent3-e2-controls, UE-46 to UE-99 in #11's numbering), and the model refuses an ID of more than two digits (GATE-09), so no collision-free UE ID exists; UT-02 is free everywhere and joins UT-01 in the engine suite. Owner confirmed UT-02 in D-1204-30; preserve exact measured ratchet limits and required lifting rewrites; qualification pending |

## Rule

Preserve the existing reservations. New allocations must be checked against
the exact candidate and all active lanes before integration. No existing
registered identity, test, scenario, or accepted requirement is renumbered.

## Q18: exact #11 reconciliation inventory (2026-12-03)

Source PR head `e7d21759a6836473861189fe51fd1212460fdcb3`, model blob
`f66697122659aa5802a942ba3e3165a524c4a4c7`. Staging snapshot `e26ab59e253c7ff5afdcbeafd11c7531540fbc98`,
model blob `764a88b37d6c8f308ccc0cad92a9d3ab322118ca`.

The source register contains 141 IDs (6 SM and 135 UE); 115 UE rows
(UE-21..UE-135) are beyond UE-20. These are reservations, not a count
of distinct new capabilities or evidence of implementation acceptance.
The old 77-slot plan omitted UE-30/31 and UE-100..135. Preserve its
existing assignments and extend rather than renumber them:

| Source interval | Reserved target interval | Rows |
| --- | --- | ---: |
| UE-21..UE-29 | SB-01..SB-09 | 9 |
| UE-32..UE-99 | SB-10..SB-77 | 68 |
| UE-30..UE-31 | SB-78..SB-79 | 2 |
| UE-100..UE-119 | SB-80..SB-99 | 20 |
| UE-120..UE-135 | SC-01..SC-16 | 16 |

The extension is provisional. At this snapshot all 115 targets are
unique, valid two-digit IDs and absent from the staging model. Do not
expand the model's ID grammar or blindly replace numeric tokens.

Shared or overlapping source requirements need semantic reconciliation
before any new ID is registered:

- UE-16: preserve the current UE-16 and VR-01, plus reconcile #11's explicit
  per-function own-path/inline-module clause. Do not import its older
  aggregate wording over VR-01.
- Source UE-21: figures is already UE-21 in staging, with additional
  behavior. Retain SB-01 as a reservation until equivalence/delta review;
  do not duplicate the claim or replace the stronger staged wording.
- Source UE-26: overlaps staging UE-44 (inert dependency resource).
  Retain SB-06 reservation pending equivalent behavior and test review.
- Source UE-27: overlaps staging UE-45 (qualified library claims).
  Retain SB-07 reservation pending equivalent behavior and test review.
- Source UE-30/31 are distinct from admitted UE-30/31; use their reserved
  SB-78/79 rather than overwriting existing IDs.
- Source UE-62 (SB-40): retired 2026-12-04 under owner decision D-1204-6. Its
  delivery-policy authority duplicated CI-06, CI-08, CI-09, VR-01 and GOVERNANCE.md, and none
  of its controls is both unique and necessary (comparison: docs/plans/reconcile-11.md,
  "Round 2 evidence"). SB-40 stays retired and is not reallocated. Qortara Logic defines repository governance; the listed CI rows are project-specific evidence/enforcement, not a competing governance engine.

For every source row, record admitted-equivalent, staging-equivalent,
new implementation, or blocked with exact evidence. A row already
covered may map to the existing ID only after its entire requirement,
test coverage and failure semantics are reconciled. Keep unused
reservations rather than shifting later IDs. Preserve original authorship,
map test suffixes and scenarios consistently, and generate all derived
outputs through canonical tooling. No admission, scope waiver, or
ratchet exception follows from this inventory.

### Q18 accepted equivalence mappings (2026-12-04)

Owner accepted SB-01 → UE-21, SB-06 → UE-44, and SB-07 → UE-45. These are historical mappings, not available IDs for reallocation and not additional SB/SC rows. SB-01 retains the explicit documented column non-behavior declaration, movement records, line-movement refusal and lifting identity; resolve the test-count discrepancy during qualification. Keep 115 historical slots and SB-40 retired. All acceptance gates remain in force. See accel-1-final-source-reconciliation.md.
