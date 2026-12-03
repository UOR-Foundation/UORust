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
| CI-08 | C47 clearance lane (provisional allocation pending integration confirmation) | Ordinary generated-output proposal producer and independent validator; no provider or admission authority |
| VR-01 | Lane B, #65 | Workspace frontier: lifted, residue and total unlifted, each independent |
| UE-21 | #45 | As claimed on #45 |
| UE-22 to UE-28, UT-01 | #15 stack (`wip/agent7-contrib-13-15`) | As claimed there |
| UE-39 to UE-41 | #12 lane (`lane/d12-solana`) | Solana lift: slice extension, `&mut` buffer threading, unnamed generic parameters |
| SB-01 to SB-77 | #11 | #11's capabilities beyond main, renumbered from its UE-21..UE-29 and UE-32..UE-99 in order; lane D maps each one |

## Rule

#11 claims the whole remaining two-digit UE range (UE-21 to UE-99). It is
the furthest from integration, so it takes the new SB prefix, and every
other candidate keeps its existing claim. A new capability takes the next
free number in its family as recorded here, never a number some in-flight
branch already uses. This table is updated in the same change that adds an ID.
