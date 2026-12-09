# PR #45 reconciliation against staging (lane E45)

| | |
|---|---|
| Source | PR #45, head `d0b3fca8124e82de858ca8d3b07469113406bbf9` (branch `claude/project-thread-hboh76`), base `28926f95` |
| Staging | `integration/accel-1` at `29401555` |
| Lane | `lane/e45` (local, not pushed); held port on `lane/e45-stack-held` |
| Decisions read | PR #45 comments 7066101626 .. 7368477935, in particular owner batch 7366707657 (D45-4A..D45-7) and the execution direction 7368477935 |
| Status | Inventory and host-side implementation only. No SDK run, hosted run, push or GitHub write. Not an admission |

Every class below is a statement about behaviour, not about branch
differences. Most of #45's 680 commits are not ancestors of staging
because staging ported them (cherry-pick or re-implementation), so each
row maps by behaviour and names the staging commit, the code and the test.

## Classes

- **equivalent**: staging has the behaviour and a test that holds it.
- **partial**: the behaviour or its claim is incomplete; the row says
  exactly what was missing.
- **missing**: not on staging.
- **superseded**: replaced by an owner decision or a stronger staging
  requirement.
- **blocked**: needs an owner decision or an external step (named).

"Implemented" in the last column means this lane closed the gap, with the
commit on `lane/e45`.

## 1. Model rows #45 adds or amends

#45's model diff against its base touches exactly two rows: it amends
UE-16 and adds UE-21 (`git diff 28926f95 d0b3fca8 -- model features`).

| # | #45 requirement | Class at staging | Evidence | Lane result |
|---|---|---|---|---|
| M1 | UE-21: figures extract, write, rewrite, check; the lift reads a figure's call as its literal | equivalent | `model/ids.toml` UE-21 statement byte-equal to #45's head; scenario equal. `crates/uorust/src/figures.rs` (tests `figures_*_ue_21`, figures.rs:5611 .. 7907); CLI `the_cli_extracts_and_rewrites_the_figures_of_a_workspace` (tests/cli.rs:654). Merge `d48a1880` (e3b85d70, 827c4c20, e9fb2ff3, 7324b3a4, 29d43a78, cd77a50b) | none needed |
| M2a | UE-16: `uorust admit --parent` holds a register against its parent per function | partial: law and unit tests present; #45's end-to-end conformance test on a tool-written register absent | Law: `8c3c456f` (adapted from 4fa98dc8, 235913fc, 2998742b), `register.rs` `admit(.., per_function)`; tests register.rs:1116 `a_function_moves_on_only_when_its_construct_is_shown_gone`, project.rs `register_kai_*`; CLI test covers only the lifted law. #45's `a_function_stays_under_its_construct_while_it_stops_one_ue_16` (from 4fa98dc8) not ported | implemented `d048e95e`: the test, through the binary (staging folded `admit_register` into `main.rs`); planted control (lifted law only) fails it |
| M2b | UE-16: every function has a row of its own path, the inline modules around it included | partial: behaviour present, clause absent from staging's UE-16 statement and scenario | Code `90c29363`, `c340e3c3` (ports of 137dbeb0, 4fc74bfc); tests project.rs `inline_*`, `register_kai_an_inline_homonym_is_a_row_of_its_own` | implemented `e81a64e3`: statement and scenario clause, test `every_function_has_a_row_of_its_own_path_inline_modules_included_ue_16`, CONFORMANCE.md by `check-model --write` |
| M2c | UE-16: a type construct row carries the sites of the declarations its chain means | equivalent (staging's wording is stronger: every cfg variant's declaration) | `d742e443` (69660f68 + sites half of 235913fc); test `register_a_type_construct_of_cfg_variants_names_every_declaration_ue_16` (project.rs:8076) | none needed |

## 2. Owner decision items

| # | Item | Class at staging | Evidence | Lane result |
|---|---|---|---|---|
| D45-1 | Figures slice (UE-21) | equivalent | as M1 | none |
| D45-2 | Inline-module naming (amb2), homonym by path, closure helper order | equivalent (code); the claim is M2b | `90c29363`, `c340e3c3`, `38cecf1a`, `8d96c4ef`; tests `amb2_a_call_of_a_homonym_by_its_path_is_not_the_callers_recursion` (project.rs:11199), `amb2_a_closure_reading_a_shared_constant_is_defined_after_it` (project.rs:11225) | M2b |
| D45-3 | Per-module embedding by parts, linked once (join) | partial: one commit missing | All 12 join commits matched (25ade53a .. 242b46b9 by subject on staging); shard.rs review-note assertions identical (shard.rs:1645-1675 = #45 shard.rs:1630-1660). **Missing:** ac8a7701 "Run the embedding on a stack sized for the program it embeds" (f9dd9b76 records it as not ported) | **blocked (VR-01)**: ported on `lane/e45-stack-held` `d434b4e6` with #45's resolution; its test aborts with a stack overflow on base and passes with it, but the port adds three effect rows (section 5). Held for the owner |
| D45-4A | Library route, one native-library project per library package | partial: no-repository negative case untested; slot-check homonym (R1) | UE-43, lane D merge `1375143a` (5982c742, dcbb7315, 143dfcb1, 4e5a6f58, 0a65b15e, fd15acec), lane D2 `71dab15a`; tests `library_route_*_ue_43` (project.rs:11431 ..), `library_a_unit_root_is_refused_without_losing_supported_roots_ue_43` | implemented `a81a8954`: #45's no-repository negative case as `library_route_a_package_with_no_repository_is_refused_naming_the_field_ue_43` |
| D45-4 (rest) | Given name only; root package's name; declared limits; non-UTF-8 limits refused; PP1003 note | equivalent | `9866ee64`, `a1f88b6d` (test lib.rs:537); `073c72b7` (35a1d2d7, 031788b3, 0a91c7bd), `86a84af7`; tests project.rs `limits_*` 9837 .. 10346, non-UTF-8 at project.rs:9966 | none |
| D45-4B | External paths: preserve UE-33 | superseded (#45's bff84769 relative `..` paths) | `83b1bb53` keeps absolute paths; test `projection_a_member_outside_the_root_keeps_its_absolute_paths_ue_33` (project.rs:8112). #45 tests `a_path_outside_the_root_is_relative_by_dot_dot_steps`, `projection_name_a_member_outside_the_root_projects_alike_anywhere` superseded | none |
| D45-5 | Retain type-construct sites, per-function law, #70 cfg variants | equivalent | as M2a, M2c; `complementary_cfg_variants_are_one_fact_not_a_collision` (project.rs:10761) | M2a test |
| D45-6 | Embedded-closed rows as an independent measure | equivalent per the decision | UE-42 (`1ec7a9b6`); `20312f37` (f404f27b, f67f776f, stated-count part of d662bd3c), `8bcd28d0`, `35fe8675`, `8001da1d`, `f5117a70`, `2168b3b7`; tests `closure_is_a_measure_apart_and_leaves_every_lift_count_as_it_was_ue_42` (register.rs:1706), `closure_negative_controls_are_refused` (register.rs:1768). | none |
| D45-6r | #45's `admit` hold of an embedded-closed kappa (f404f27b, d662bd3c; test `lift_an_embedded_closed_row_is_counted_apart_and_held_by_admit`) | blocked (owner scope) | Not ported by `20312f37`: refusing a re-opened closed kappa is a lift-like acceptance rule beyond D45-6, which keeps closure apart from the lift | not implemented |
| D45-7 | stdlink with an isolated acquisition boundary | equivalent | `5bd74509` (34dd7d78), `f9dd9b76` (412637cb, 6450d95c, 48cc4ff5, 40f46daa, resolution 00b60ec2), `62873fb9` (acquisition in `registry/library.rs`); tests `stdlink_acquisition_failures_are_typed` (registry/library.rs:1029), `the_cli_refuses_a_library_dump_of_a_crate_that_is_no_standard_library` (cli.rs:753) | none |

## 3. Reported regressions

| # | Report | Class | Evidence | Lane result |
|---|---|---|---|---|
| R1 | A lifted kappa decided otherwise at staging (UE-16) | **missing fix at base; implemented** | Host measurement at `29401555`: `uorust::lift::refused` (kappa 6de4c8ec..) lifted in main's and staging's committed `frontier.toml`, residue "mir::Verdict: a translation the verifier has not decided yet" in the measured register. Cause: UE-43's `project::library::refused` is a homonym, so the projection qualifies the root's definition name by its module (`project::homonym_fns`), and its proved verdict and certified package (definition `refused`) no longer match. The only lifted kappa of main's frontier decided otherwise | implemented `5dd105a4`: the slot check is `refused_slot` as in #45 af0db66d; test-first `a_certified_root_keeps_its_definition_name_ue_18` failed naming exactly `uorust::lift::refused`; measured: lifted again under `Behavior::refused`, UE-18 500 to 499 |
| R2 | F45-7: `uorust::ingest::rel` lifted to residue (from bff84769) | superseded | bff84769 not ported (D45-4B); measured base: `ingest::rel` lifted | none |
| R3 | D45-1..D45-3 workspace growth (F45-2) | blocked (owner) | Measured, section 5. Figures rows at base: 29 lifted, 34 residue, 103 foreign, 16 effect | report only |
| R4 | #15 UE-16 regression | not established in #45 scope | No #45 requirement maps to it. Host measurement: no lifted kappa of main's `frontier.toml` is decided otherwise at the lane head (section 5), so no such regression is visible in the workspace register at this tree. Belongs to the #15 reconciliation | none |
| R5 | F45-1: 11 copied lexicon entries end with a blank line (hosted `git diff --check`) | blocked (owner gate-scope decision) | Staging's `tests/fixtures/thermostat-prism/library/` is not yet generated (UE-43 fixture regeneration owed to the SDK writer); the byte-identity question returns when it is. Do not trim or relax the check | none |

## 4. PR description capabilities not covered above

| # | Capability | Class | Evidence | Lane result |
|---|---|---|---|---|
| P1 | "plus the ownership reading": `[[holding]]` rows (owned / shared / interior-mutable) from the dump, ownership.rs (4eca3790, 30bf9327) | **missing; blocked (owner scope and ID)** | No `ownership.rs` on staging; `8001da1d` records it as not ported, outside D45-6/D45-7. #45 has no model row for it; it changes `frontier.toml`'s format and adds new product functions under VR-01. #45 tests `lift_each_type_is_read_by_how_the_program_holds_it`, `lift_the_frontier_states_how_each_type_is_held`, `lift_a_type_holds_what_its_fields_hold_and_a_crate_cell_is_no_cell` absent | not implemented |
| P3 | CLI tests for admit, figures, figures extract/rewrite, library-mir | equivalent | `30e6f548`, `38cecf1a`; cli.rs:654, 718, 753 | none |
| P4 | toml 1.2 whole-document reads | equivalent | `29d43a78` | none |
| P5 | Review note: the trait's crate may hold the impl (`core` for `<inner::Num as From<i32>>`) | equivalent | shard.rs:1656 identical to #45 | none |

## 5. Host measurement (UE-18, VR-01 inputs)

Built with the pinned toolchain 1.97.1 on the host, `uorust mir .` then
`uorust project . --register --mir --verdicts lift-verdicts.toml`. These are
host measurements, not the pinned-SDK `just generate`; the committed
`frontier.toml` is stale on staging (it reports 520 uncertified) and is not
edited here.

| Tree | functions | lifted | residue | foreign | effect | total unlifted | translator rows | uncertified (UE-18) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| main `9447f81e` committed frontier | 1537 | 353 | 899 | 95 | 190 | 1184 | 674 | 499 |
| staging base `29401555` (measured) | 1878 | 465 | 947 | 217 | 249 | 1413 | 674 | 500 |
| `lane/e45-stack-held` `d434b4e6` (measured) | 1881 | 466 | 946 | 217 | 252 | 1415 | 674 | 499 |
| `lane/e45` `a81a8954` (measured) | 1878 | 466 | 946 | 217 | 249 | 1412 | 674 | 499 |

- Lane head against staging base: +1 lifted, -1 residue, 0 foreign, 0 effect, -1 total unlifted, same 1878 functions. The only changed rows are
  `uorust::lift::refused` (residue to lifted, `Behavior::refused`) and the
  slot check's row (`project::library::refused`, residue, now
  `project::library::refused_slot`, residue with the same cause).
- Held stack port: three new effect rows, `embed::bodies_under`,
  `embed::embedding_stack`, `embed::on_embedding_stack` (a thread spawn and
  a directory walk are operating-system effects). Total unlifted +3 against
  the lane head; VR-01 refuses any growth.
- No lifted kappa of main's committed frontier, nor of the measured staging
  base, is decided otherwise at the lane head (UE-16).
- UE-18 delta: 500 to 499; no translator function was added.

## 6. Totals

23 rows (sections 1 to 4, each counted once; #45's `refused_slot` rename
is R1, and the D45-6 admit hold is counted as its own row D45-6r), by
their class at staging before this lane:

| Class | Rows | Which |
|---|---:|---|
| equivalent | 11 | M1, M2c, D45-1, D45-2 (code; its claim is M2b), D45-4 rest, D45-5, D45-6 (measure), D45-7, P3, P4, P5 |
| partial | 4 | M2a (end-to-end test), M2b (UE-16 clause), D45-3 (sized stack), D45-4A (no-repository case) |
| missing | 2 | R1 (lift::refused regression / `refused_slot`), P1 (ownership reading) |
| superseded | 2 | D45-4B (bff84769 by UE-33), R2 (F45-7) |
| blocked (owner) | 3 | D45-6r (admit hold of a closed kappa), R3 (workspace growth), R5 (F45-1 whitespace) |
| not established in #45 scope | 1 | R4 (#15 UE-16 regression) |
| externally blocked (upstream) | 0 | only generated outputs are owed to the pinned SDK (section 8) |

After this lane: R1, M2a, M2b and D45-4A are closed on `lane/e45`
(`5dd105a4`, `d048e95e`, `e81a64e3`, `a81a8954`). D45-3's remaining commit
is ported but held for the owner under VR-01 (`d434b4e6` on
`lane/e45-stack-held`). Outstanding functionality: P1 (ownership reading)
and the D45-3 sized stack, both behind owner decisions.

## 7. Open owner decisions

1. **Sized embedding stack (ac8a7701).** The port as #45 wrote it adds three
   effect rows. Alternatives: (a) admit it with a bounded, recorded
   exception of +3 effect / +3 total unlifted; (b) place the thread spawn
   and the body count inside `embed_with` and `embed_each` (no new rows,
   but that is the packing of code into existing functions D45-4A
   cautions against); (c) leave deep call chains to the caller's stack
   (today's behaviour: a chain of about 10000 bodies overflows 8 MiB in a
   debug build).
2. **Ownership reading (P1).** Whether it is in scope; if so, a capability
   ID (none in #45's model) and its measured residue.
3. **Admit hold of an embedded-closed kappa (D45-6 remainder).** Whether a
   closed kappa that re-opens is refused by `admit`; D45-6 keeps closure
   apart from the lift, so this is an acceptance-rule decision.
4. **F45-1** byte-identical lexicon copies under `git diff --check` (R5),
   and **R3** workspace growth, as already recorded on #45.

## 8. Generated outputs owed to the SDK writer

- `frontier.toml` and `lift-verdicts.toml`: `lift::refused` back to lifted
  (`Behavior::refused`, verdict kappa 6de4c8ec.. already proved), the slot
  check's row under its new name; stale on staging in any case.
- `crates/certified/**`: unchanged by this lane (the root keeps its package).
- The thermostat fixture projection (UE-43 library project; R5 applies).
- CONFORMANCE.md was written here by `check-model --write` for the UE-16
  amendment; regenerate with the final model.

## 9. Coordination

- UE-16 own-path / inline-module clause: lane E11 made an overlapping
  statement and scenario edit (`ec46b152` on `lane/e11`) with its own
  engine test `every_function_has_a_row_of_its_own_inline_module_path_ue_16`.
  Orchestrator decision: this lane owns the clause; integration keeps this
  lane's statement and scenario (`e81a64e3`) and E11's test. E11 does not
  touch UE-16 further. Expect a textual conflict on the UE-16 lines of
  `model/ids.toml`, `features/suites/engine.feature` and CONFORMANCE.md;
  resolve to this lane's lines and regenerate CONFORMANCE.md.
- Lane I (std iterators, `mir/lower.rs`): no file in common.
- No new capability ID was allocated; `id-allocation.md` is unchanged.
- No independent workstream remains that a parallel lane could start
  without an owner decision: the two outstanding items (sized stack,
  ownership reading) and D45-6r wait on the questions in section 7.

## Consolidated candidate reconciliation (2026-12-04)

Supersedes the historical missing/held status in sections 2 and 7 only where exact source evidence now exists; no execution or ratchet pass is implied.

- D45-3: `embed.rs` already includes `bodies_under`, pure `embedding_stack`, `on_embedding_stack` and the deep-chain regression. The existing named VR-01 inventory covers the two effect functions, subject to fresh measurement; no extra exception. The test fixture is now copied on every host rather than using unconditional Unix symlink calls, so the test does not require Windows link privileges. Production registry link semantics remain unchanged.
- D45-6r: D-1204-3 already authorizes exact per-kappa reopening only. `register::admit_closure` and `closure_admit_holds_a_closed_kappa_and_reopens_it_only_by_name_ue_42` exist. Verify actual prospective merge ratchet; no additional decision on this scope needed.
- P1: UT-02 authorized by D-1204-30 and source reconciled in e9aed205. Fresh lift/foreign/effect measurement is still required; no inferred exception.
- R3/R5 remain subject to actual strict frontier and whitespace gates. No manual generated-output changes.
