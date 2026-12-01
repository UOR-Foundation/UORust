# E1 candidate identity audit, 2026-12-01

Independent connector read-only inspection; no native execution or new proof replay.

- Base: `ebfb8d94ffa3aff4d3ec25e93ca99a9d7570020c`.
- Candidate: `872bd9e1f381739b248f4ed6a02802f67dae07c8`, branch `wip/agent2-refusal-closure`.
- Candidate manifest blob: `b6ea84f61bbf29fcda267b2ca32edfc9ccddc1f4`.
- Candidate frontier blob: `bf1221bc2c99baf1d6b55eb1ec876799ee9676c7`.
- Scope: exact prefixes in certify.rs::SCOPE (uorust::mir::, uorust::lift::, uorust::lex::).

| Check | Observed |
|---|---|
| Current scoped rows | 674 = 183 lifted + 453 residue + 9 foreign + 29 effect |
| Candidate root count | 175, unique function names and κ |
| Exact manifest-to-lift join | 175/175 κ, function and Behavior definition match |
| Lifted rows not exported | 8, all accounted for in refused rows |
| Orphan or root-overlapping refusals | 0 |
| Unaccounted lifted rows | 0 |
| Uncertified scope | 499, down from 507 |
| Previously exported roots | All 167 retained, same function, κ, definition, package and source field |
| Incumbent manifest field changes | 23 closure fields; no other inspected string field changes |
| Existing generated root source files modified | 0 in exact base-to-candidate compare |
| New generated root source files | 8; each referenced by certified/src/lib.rs |

New roots (each κ was previously refused):

| Function suffix (uorust::lift::) | κ |
|---|---|
| advance | bb0e9ee4917461bfeee904cf8f0a81d762155fc976f35ca537a1c3cf0d7791fc |
| default_entry | 657c6ede2afce13b299afe133dff562d43ee0ddc27f834ea005bc4c8744e366a |
| hex_of | a494753839e902f04ac21bb67009f22acd4fcb8cd90a8db434d671c03de1af64 |
| is_empty_vec | 0bd257c18e1a137976f064f13724a3ecaf23ca3e1d4e8bcef8056a06f9cfc4c6 |
| is_rest | d9da1f4f565f64a4a3fbf1230d43eddfd109a1b4db9696eccf88a4871147b64c |
| range_bounds | f33ab30ae423bef6a769290a8c65756c4ba850bea06b55ab7033a7c253b18719 |
| slice_head | e8ca2d397bfb150c978838d1ab10804415422ac9a48f432d8da0357e39ef8a21 |
| tail_type | 6d971932d213a34f41223d7a54ee6f390a634005f34dedca1347a2fae7fcd693 |

Remaining lifted refusals: Acc::saw, positive, nested_ok, Types::tuple, Ty::mentions, mir::lower::threaded_result (LLB6005); update_target (LLS8002); walk (function parameter). All eight have a closure identity. Candidate source change binds prior refusals to closure κ including compiler statement, target descriptor, effects, files and source packages; the compiler version alone is insufficient.

**Nonclaims:** source inspection and manifest row join, not an independent replay or proof of runtime adapter agreement. No full SDK, ratchet, hosted or owner admission claim beyond Agent 2's existing reported evidence. Reachability remains unknown. Current main remains 167 certified roots. Historical commissioning contract still unconfirmed.

**Next:** complete Agent 2's existing final qualification, retain the exact eight new root exports and closure identities; obtain owner decision on admitting regenerated files in the same PR versus authorized post-merge delivery. Do not repeat successful production builds merely to produce another report. Revalidate on changed base, using current CI Guard policy.
