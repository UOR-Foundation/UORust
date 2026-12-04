# VR-01 holds: SB-05, SB-02 and D45-3 (lane HOLD-B)

Owner decisions (recorded in `docs/plans/accel-1-qualification-ledger.md`
section 7 on integration/accel-1 `f4ce20da`):

- **D-1204-1** (inventory decision `VR-01-SB-02`, limit 4): rewrite the two
  SB-05 helpers so they lift; the four SB-02 rows may be narrowly bounded
  exceptions only after their irreducibility is demonstrated.
- **D-1204-2** (inventory decision `VR-01-D45-3`, limit 3, status `effect`):
  D45-3 option A, at most three additional effect rows, with deep-call-chain
  safety and preserved semantics demonstrated.

Base: staging `7dd8a0a5`. Lane: `lane/hold-b`. Source lines below are at the
lane head that adds this file.

## 1. Measurement

Host measurement (pinned toolchain 1.97.1), each under
`flock /tmp/claude-0/measure.lock`: `uorust mir .` then `uorust project .
--name uorust --last-modified 2026-11-11T00:00:00Z --register --mir
--verdicts lift-verdicts.toml`, on a copy of the committed `frontier.toml`.
These are host measurements, not the pinned-SDK generate; no generated file
is edited.

| Tree | functions | lifted | residue | foreign | effect | total unlifted | translator rows | uncertified (UE-18) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| base `7dd8a0a5` | 1901 | 475 | 955 | 220 | 251 | 1426 | 676 | 495 |
| lane `415ef75c` (D45-3 + SB-02 reductions) | 1906 | 478 | 955 | 220 | 253 | 1428 | 676 | 495 |
| delta | +5 | +3 | 0 | 0 | +2 | +2 | 0 | 0 |

- New rows: `embed::bodies_under` (effect, `Fs effect: std::fs::read_dir`),
  `embed::on_embedding_stack` (effect, `calls uorust::embed::bodies_under,
  which performs a Fs effect: std::fs::read_dir`), `embed::embedding_stack`
  (lifted, `Behavior::embeddingStack`), `literal_macros::admits_rule` and
  `literal_macros::crate_alias` (lifted). No other row changed table; no
  function lifted at base is unlifted at the lane (VR-01/UE-16); no
  translator function was added or changed (UE-18 delta 0).
- VR-01 with the inventory applied (the six entries of section 5, held to
  both registers by `scripts/ci/ratchet_exceptions.py`'s `held` as
  `pr_ratchet.py frontier` applies it: no problem): 1422 unlifted at base,
  1422 at the lane, delta 0. Without the inventory: +2 (the two D45-3
  effect rows), within VR-01-D45-3's limit of 3.
- SB-05 (held branch `b4096507`): host probe only (a probe crate holding
  `lex.rs` and the helpers, measured with the base binary): the committed
  helpers reproduce their base residue cause, and all sixteen rewritten
  functions lift. Expected workspace delta if integrated: -2 residue, +14
  lifted.

## 2. SB-05: held for an owner question (not on this lane)

`project::expression_calls` and `project::surface_dependency_order`
(residue at base: `mir::TerminatorKind::Goto: a loop nested in a loop,
whose helpers would call each other`) are rewritten on
`lane/hold-b-sb05-held` (`b4096507`), not on `lane/hold-b`, because the
rewrite that lifts cannot preserve behaviour exactly on one input class:

- **What blocks an exact lift.** The committed `expression_calls` continues
  a head's name over every character `char::is_alphanumeric` accepts. That
  is the Unicode Alphabetic/Numeric property; the lift has no model of it
  (`crates/uorust/src/lift.rs:6046`, `unicode_property`: "no Unicode table
  is bound in LexLean or the SDK"). A host probe confirms it: one-loop
  scans using `is_alphanumeric`, `is_alphabetic` or `is_numeric` stay
  residue, the same scans with `is_ascii_alphanumeric` lift
  (`is_whitespace` is modelled and lifts). A residue callee keeps its
  caller residue ("whose translation is not admitted"), so
  `surface_dependency_order`, which applies `expression_calls`, cannot lift
  while `expression_calls` does not. No exact reformulation lifts.
- **The held rewrite.** `expression_calls` is one pass (string, escape and
  head are states of it) and continues a name over ASCII letters, digits,
  `_` and `:`, which is every character `lex::pascal` keeps in a name the
  projection writes. `surface_dependency_order` receives the texts
  `behavior` already renders (`rendered[..lifted.len()]`, the same
  `render_decl` strings it computed itself before) and decides the order
  on names and texts in fourteen helpers of one loop each; nothing moves
  into the caller but the slice of an existing value. All sixteen lift in
  the host probe; the held branch's measured rows are in section 1.
- **Equivalence evidence** (tests on the held branch, each run twice):
  `surface_dependencies_cross_files_without_splitting_mutual_groups_sb_05`
  unchanged in its assertions;
  `expression_calls_agrees_with_the_committed_scan_sb_05` (20000 generated
  texts with parentheses, quotes, escapes, ASCII and Unicode whitespace,
  non-ASCII punctuation, unclosed forms; plus fixed cases) and
  `surface_dependency_order_agrees_with_the_committed_order_sb_05` (3000
  generated definition sets: repeated names, mutual groups, cycles, calls
  inside and outside strings, unknown callees) compare against the
  committed implementation kept verbatim in the test module. Two planted
  mutations (dropping the cycle remainder; breaking the escape state) each
  fail one of them.
- **The divergence.** On a text where a non-ASCII letter or digit follows
  a head's ASCII name outside a string (`(f\u{e9}e)`), the committed scan
  reads `f\u{e9}e` and the rewrite reads `f`.

**OWNER question (D-1204-1, SB-05):** accept the ASCII name characters in
`expression_calls` (the only behaviour change: non-ASCII alphanumerics
outside string literals, which no projection-written name contains), so
that `lane/hold-b-sb05-held` integrates and both rows lift (VR-01 -2
residue); or keep both functions unlifted, which D-1204-1 does not
currently authorize as an exception.

## 3. SB-02: irreducibility per row

Reductions tried and kept (commit `415ef75c`): the two pure decisions inside
the SB-02 functions moved into helpers that lift (host probe), behaviour
unchanged (`tests/numeric_macros.rs`,
`a_literal_rule_is_an_empty_matcher_an_arrow_and_a_braced_body_sb_02`,
`a_dependency_alias_is_its_rename_or_name_with_underscores_sb_02`):

- `literal_macros::admits_rule` (`crates/uorust/src/literal_macros.rs:32`):
  the `() => { .. }` rule-shape decision, on bools and characters.
- `literal_macros::crate_alias` (`crates/uorust/src/literal_macros.rs:45`):
  a dependency's path name from its name and rename.

What remains in each SB-02 row is only its irreducible boundary:

| Function | file:line | Table | Measured blocker | Why no reformulation lifts | Why no smaller unlifted surface |
|---|---|---|---|---|---|
| `uorust::literal_macros::numeric` | `crates/uorust/src/literal_macros.rs:16` | foreign | takes `syn::Expr`, a type of the syn crate with no LexLean model | its whole body is a match on syn's `Expr`, `Lit` and `UnOp` variants; there is no plain value to decide on until syn has a model | it is already the minimal predicate; folding it into its caller would be flattening and removes no foreign signature |
| `uorust::literal_macros::exported_literals` | `crates/uorust/src/literal_macros.rs:49` | foreign | takes `syn::File` (and returns `syn::Expr` values) | it walks syn items and attributes, reads `proc_macro2::TokenTree`s and calls `syn::parse2`; its one pure decision is now `admits_rule` | its parameter and result are syn types by necessity: the result is substituted into the syntax the lift reads |
| `uorust::literal_macros::Expand<'_>::visit_expr_mut` | `crates/uorust/src/literal_macros.rs:109` | foreign | takes `&mut syn::Expr` | its signature is fixed by syn's `VisitMut` trait (and `&mut self`, which the lift does not thread); it rewrites the syn tree in place | the visitor is the only way syn walks every nested expression; its body is only the path-shape test and the substitution, both on syn values |
| `uorust::literal_macros::expand` | `crates/uorust/src/literal_macros.rs:142` | effect | Fs effect (`std::fs::read_to_string`, `Path::canonicalize`) | it reads each library's root file and each package file and canonicalizes declared dependency paths to match them to workspace packages; its pure parts operate on syn and serde_json values (foreign), so splitting them out would add foreign rows, not lifted ones; its one plain-value decision is now `crate_alias` | hoisting the reads into `ingest` would be flattening into the caller; the effect row is the I/O shell of SB-02 |

No SB-02 function was lifted at base (base rows: three foreign, one
effect), so none is a lifted-to-unlifted change.

## 4. D45-3: sized embedding stack (commit `6ad186bf`)

Ported from `d434b4e6` (lane/e45-stack-held), itself the port of PR #45's
`ac8a7701`, with two new effect rows instead of three:

| Function | file:line | Table | Purpose | Blocker |
|---|---|---|---|---|
| `uorust::embed::bodies_under` | `crates/uorust/src/embed.rs:4832` | effect | counts the `// MIR for` headers of the dumps under a directory | Fs effect: `std::fs::read_dir`, `std::fs::read_to_string`, `Path::is_dir` |
| `uorust::embed::on_embedding_stack` | `crates/uorust/src/embed.rs:4890` | effect | runs the linking and embedding of `embed_with`/`embed_each` on a thread whose stack is sized for the program | measured: calls `bodies_under` (Fs effect); also spawns the sized thread (`std::thread::Builder::spawn_scoped`) |

`uorust::embed::embedding_stack` (`crates/uorust/src/embed.rs:4857`), which
#45 wrote as an effect function (it counted the bodies itself), is now pure
(`bodies: u64, floor: u64 -> u64`, #45's saturating formula unchanged) and
lifts (measured: `Behavior::embeddingStack`). Merging the two effect rows into
one would pack a directory walk and a thread spawn into one function and is
not done. `embed_with` and `embed_each` were effect at base and stay effect.

**Bound argument.** The deep recursion of the embedding is
`derived_fuel`'s walk `go` (`crates/uorust/src/embed.rs:5778`): before
descending into a body's callees it pushes the body on its open path
(`:5821`), and a body already on the path returns at once (`:5788`), so the
path holds distinct bodies and its depth is at most the number of bodies
`B` of the program (the dumps' and the linked libraries'). `closure`
(`:5882`) is a worklist, not a recursion. One level takes under a page in a
debug build (a 5000-body chain held in the main thread's 8 MiB, 10000 did
not: 840 to 1680 bytes a level), so a stack of `(B + 1) * 4096` bytes,
never below the projection's 64 MiB, holds every call path; the arithmetic
saturates instead of wrapping, and a size the system cannot map is refused
as `the embedding's thread: ...`, never an overflow.

**Overflowed before, passes after.**
`lift_a_deep_call_chain_embeds_on_a_stack_sized_for_it` (a 600-body chain
embedded from a 256 KiB thread), on `7dd8a0a5` with the test alone:
`thread '<unknown>' has overflowed its stack ... fatal runtime error: stack
overflow, aborting` (SIGABRT, exit 101); on the lane: passes (twice).
`embedding_stack_is_a_page_per_body_over_the_floor` pins the bound.

**Preserved semantics.** `uorust embed` output is byte-identical between
the base and lane binaries (`diff -r` empty) on the core fixture
(`tests/fixtures/core`, 4 bodies) and on the 600-body chain (600 bodies, 600
evaluable), cases that did not overflow before. `uorust project` does not
reach `embed_with`/`embed_each`.

## 5. Inventory entries

Entered in `model/ratchet-exceptions.toml` (format of lane/hold-a
`3ef6fbed`, merged): the four SB-02 rows under `VR-01-SB-02` and the two
D45-3 effect rows under `VR-01-D45-3`. No SB-05 entry: D-1204-1 authorizes
none, and the SB-05 rows are the owner question above.
