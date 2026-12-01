# Contributor integration analysis (Agent 5)

Date: 2026-12-01. Base: `origin/main` = `ebfb8d94`.

Scope: technical analysis only. Nothing was posted on GitHub. No contributor branch was pushed to, and no PR was opened. Candidate branches exist only under `wip/agent5-*`, which have no PR and so no hosted run.

Evidence labels used below:
- **[read]**: established by reading code, diffs, or logs at the exact SHAs named.
- **[hosted]**: a hosted check run, cited by job id.
- **[reported]**: the author's claim, not reproduced here.
- **[unverified]**: no run supports it.
- **[SDK]**: one bounded job through `qualify.sh`. Section 5 gives its log and result.

## Exact heads

| PR | Author | Head | State (REST `mergeable_state`) | Hosted acceptance at head |
|---|---|---|---|---|
| #86 | Knapp-Kevin | `f58d0e01` (lead candidate `f3a702b9` on `wip/85-ue29-register-pending`) | clean | success (job 142455880355) |
| #90 | humuhumu33 | `bcf8c12d` | blocked | failure at `self-model-check` (job 142539059385) |
| #70 | Knapp-Kevin | `1e6725e0` | behind; merges into main cleanly [read: merge-tree] | success (job 142109722732) |
| #89 | humuhumu33 | `5b03e910` | blocked | failure at `self-model-check` (job 142540225781) |
| #13 / #14 / #15 | humuhumu33 | `e498c4f5` / `781ccaef` / `96d06b23` | dirty; 171 behind main; 3 conflicts each | not current |
| #45 | afflom | `d0b3fca8`; recovery `f502f454` on `recover/45-onto-main` | dirty | recovery: `just vv` passes (lead's record) |
| #11 | afflom | `e7d21759` | dirty; 846 ahead and 173 behind main | not current |

Workspace ceilings (from the `frontier.toml` honesty line), against the counts each head commits:

| Ref | Lifted / total | Residue | Foreign | Effect | Within 901 / 95 / 190? |
|---|---|---|---|---|---|
| main | 348 / 1534 | 901 | 95 | 190 | yes |
| #86 `f58d0e01` | 349 / 1535 | 901 | 95 | 190 | yes |
| lead `f3a702b9` | 351 / 1537 | 901 | 95 | 190 | yes |
| #70 `1e6725e0` | 352 / 1537 | **900** | 95 | 190 | yes (regenerated) |
| #89, #90 | main's file, not regenerated | – | – | – | not established |
| #13 / #14 / #15 | 1498 / 1504 / 1504 functions | 882 / 885 / 885 | 98 / 100 / 100 | 174 | stale base: not comparable |
| #45 recovery `f502f454` | 389 / 1880 | 1032 | 203 | 256 | **no** (+131, +108, +66 = +305 unlifted) |
| #11 | 415 / 1928 | 1122 | 148 | 243 | **no** |

---

## 1. #85: #86 (refuse) versus #90 (link on Windows)

### What each does [read]

**#86** (Knapp-Kevin; lead's carried head `f3a702b9`):
- Replaces the four unconditional `std::os::unix::fs::symlink` calls with `link_dir(target, link, what, unix)`.
- `lift_crate` refuses embedding when `embedding_supported(library.is_some(), host_links())` is false. `host_links()` is `cfg!(unix)`, and only a test can withhold it, through a thread-local. The refusal comes right after name and version validation, before a work directory is made, anything is fetched, or the register is touched.
- Registers **UE-29**.
- Effect on Windows: `uorust` compiles, and `crate --library` is always refused.

**#90** (humuhumu33, `bcf8c12d`, +67/−8, two files):
1. `registry.rs`: one `link_dir` with cfg-gated tails: `symlink` on Unix, `symlink_dir` on Windows, `Unsupported` elsewhere. Errors map to `UorustError::Tool`.
2. `ingest.rs`: a named `path_text` that drops the `//?/` verbatim prefix and rewrites `//?/UNC/` to `//`. Windows `canonicalize` gives `\\?\C:\...`, cargo reports `C:\...`, and `rel` then never matched, so every span was absolute. It has a unit test that runs on every platform.
3. Native evidence [reported]: Windows 11 release build succeeds, and the thermostat projection equals the committed golden with `diff -r` exit 0, ignoring line endings. It does **not** report a registry embedding run, privileged or not.

### Do they conflict?

- **Textually:** yes, `registry.rs` only. Both define `link_dir` over the same four call sites [read: merge-tree `pr/86` × `pr/90`].
- **Semantically:** yes.
  - #86's UE-29 says embedding on *any* non-Unix host is refused. #90 makes it work on Windows.
  - #90 alone loses UE-29's ordering guarantee. On a Windows host without Developer Mode or elevation, `symlink_dir` fails inside `embed_crate`, after `fetch` and after census register work. The review of `bcf8c12d` on #90 states this, and the code agrees [read].
- **No overlap:** #90's `ingest.rs` path fix is independent of #86. #86 claims project and check "build" on such a host. Without #90's fix their output is not canonical on Windows [reported by #90].

### What #85 needs

| Need | Source |
|---|---|
| Compile on Windows (the #85 report) | either PR |
| Typed refusal *before any work* when links are unavailable | #86 (`embedding_supported`, `host_links`, early check, seeded-register test, six-argument public entry) |
| Embedding that actually works on a Windows host that grants links | #90 (`symlink_dir`) |
| Canonical projection output on Windows | #90 (`path_text` and its test) |

### Minimal consolidated design (candidate built)

Branch `wip/agent5-85-consolidated`, two commits on lead's `f3a702b9`:

**`86570331`**: #90's `ingest.rs` half, byte for byte.
- Author: **humuhumu33**. Committer: Claude.

**`a136da70`**: the merged registry design. Co-authored with humuhumu33.
- `link_dir` is #90's single function with cfg tails (`symlink` / `symlink_dir` / refusal). It keeps #86's `links: bool` second-line refusal. Callers pass `cfg!(any(unix, windows))`.
- `host_links()` is `cfg!(any(unix, windows))`. The test hook and the six-argument public `lift_crate` are unchanged, so no caller can claim the capability.
- **Modelled typed refusal for a missing Windows privilege.** On Windows, `lift_crate` makes one trial `symlink_dir` in a fresh temp directory, before the work directory, fetch, or register. A failure returns `Tool("library: <NO_DIRECTORY_LINKS> (<os error>)")`.
  - The trial is inline in the already effectful `lift_crate`, written without closures. It adds no function row, which keeps the effect ceiling (lead's `e30f6467` hit 191 with a second effectful entry).
- The message names Developer Mode, an elevated shell, and Linux, macOS or WSL. No copy fallback, and no automatic elevation.
- UE-29's statement and scenario now describe the Windows case. TEMPLATE-VERIFICATION's UE-29 section is rewritten; it was already stale at `f3a702b9`, describing the superseded `cfg!(unix)` argument design.
- Residual risk:
  - A later link can still fail after a successful trial, for example a different volume or filesystem.
  - Staging all registry writes until embedding succeeds is the stronger alternative. It is a larger change and is not done.

**Attribution:** humuhumu33 for `symlink_dir`, the single cfg-tailed `link_dir`, and `path_text`; Knapp-Kevin for the early-refusal boundary and its tests (`f3a702b9` lineage).

### Regeneration #90 needs (as-is, or as consolidated)

**Observed [hosted job 142539059385]:** `self-model-check` fails first, on `app/src/Security.lex.tex`. `ingest.rs:438` became `:449` in `modeledControlNoBuildExecution`'s evidence reference and in `sourcesOfControls`.

That is only the **first failing gate**. `just vv` fails fast, so the later gates did not run.

Writers needed, from `just generate`:
1. `just self-model-write`: `app/src/Security.lex.tex`, plus any other facet citing a moved line.
2. `just prove`: `lift-verdicts.toml` (new `path_text` and `link_dir`, changed `embed_crate`, `layouts`, `package`).
3. `just register`: `frontier.toml` (UE-16 self register). It must keep residue ≤ 901, foreign ≤ 95, effect ≤ 190. #90's own numbers are **not established**: it adds two functions (`path_text`, `link_dir`) and committed no regeneration.
4. For the consolidated candidate, also `just model-write` for `CONFORMANCE.md`, because UE-29's statement changed.

Not affected:
- `crates/certified/*`: `registry.rs` and `ingest.rs` are outside the certified scope (`uorust::mir`, `lift`, `lex`) [read].
- `thermostat-prism` golden on Linux: `path_text` is the identity there, except for a path starting with `//?/` [read].

### Decisions needed

- **Owner (afflom):**
  - Is native Windows embedding in scope for #85, or is #86's refuse-only behaviour enough for now?
  - Should UE-29 cover the Windows path, or should the `path_text` fix stand under UE-01 and UE-02 as #90 proposes?
- **Authors:** humuhumu33 and Knapp-Kevin to agree the consolidated attribution and which PR carries it. No replacement PR is to be opened by this lane.

### Sequence

1. Owner scope decision.
2. Take `wip/agent5-85-consolidated`, or its design, into the PR the owner chooses.
3. One `just generate` in the SDK.
4. Exact-head `just vv`.
5. A separate native Windows run of `uorust crate <x> --library`, privileged and unprivileged, recorded as evidence. **Not established anywhere today.**

---

## 2. #37: #70 versus #89

### Approaches [read]

**#70** (Knapp-Kevin, `1e6725e0`; plan v2.2 with audits committed):

- **Shared root cause:** both PRs identify that `Notes`' per-table maps let two cfg variants of one path land in different tables, giving two rows and the "has more than one row" refusal. #70 fixes **every** insert site:
  - `stopped` → effect (main inserted it unconditionally);
  - `record_residue` → foreign or residue;
  - surface lifted;
  - the MIR lift's residue and lifted inserts.
- **One guarded insert, `Notes::put` with `Row::yields`.** Precedence is residue > foreign > effect > lifted. Only the MIR lift replaces residue.
- **Undecided multi-definition paths (`Notes::multi`, from `multi_definition_paths`):**
  - always **one residue `Collision` row** and one `Refusal::Collision`;
  - never effect, foreign or lifted, since the source cannot say which body the build compiled;
  - skipped by the MIR residue loop, so the host's single dumped body is never translated under an ambiguous path.
- **Deterministic κ** for multi-definition paths: `kappa(path, sorted length-framed tokens)`. A single-definition path keeps `kappa(path, tokens)` exactly.
- `certify/profile.rs`: a duplicated `quoted` is replaced by `toml_quoted`, to stay within the unlifted counts.

**#89** (humuhumu33, `5b03e910`):

- **Effect-table dedup only.** `stopped` removes residue and foreign rows when it writes an effect row. `record_residue` returns early if the path has an effect row. Effect wins.
- **Paths not covered:**
  - the MIR-lift insert sites;
  - the surface lifted guard;
  - κ determinism. κ is still the last-visited variant's (`project.rs` κ map), so it depends on source order.
- **`--target <triple>`:**
  - It adds public type `uorust::Target`, built by `from_rustc` (runs `rustc --print cfg --target`) or `from_printed`.
  - It adds a public field `Options.target`, a struct-literal break for library callers.
  - `names::Config::dump` decides the target's options, so `stated` keeps the variant that target compiles.
  - The frontier writes `target = "<triple>"`.
- **`names.rs`:** `Target`, `BUILD_OPTIONS`, `Config.target`, and `Resolver::new` and `stated` gain a `target` parameter.
- Registers **UE-29**, which collides with #86's UE-29.

### Test coverage

**#70:**
- six `project.rs` unit tests:
  - effect + residue variant;
  - foreign + effect variant;
  - a lifting variant emits no declaration, in both orders;
  - variant order does not change κ;
  - a single definition keeps its κ;
  - guarded-insert precedence;
- one engine test, `a_cfg_pair_reaches_no_mir_translation`, on a new `split` pair in the `mir-path` fixture;
- plants (b)–(e) recorded.

**#89:**
- one engine test, `cfg_variants_follow_the_stated_target_ue_29`:
  - no target → `["effect"]`;
  - Linux and Windows targets via synthetic `from_printed`;
  - `mir: None` throughout;
- one plant recorded.

**Not tested by #89:**
- the MIR path;
- κ order independence;
- the foreign + effect case;
- `from_rustc`.

### Residue and ceiling impact

- **#70:** regenerated in the SDK. Residue 900, one fewer than main; foreign and effect unchanged [reported in commit `1e6725e0`; hosted acceptance green].
- **#89:** not regenerated. `from_rustc` runs a process, so it will likely be an effect row, which would push effect to 191, over 190 [unverified]. Its hosted failure is `self-model-check` on `Features.lex.tex` (main.rs line moves) and `Security.lex.tex` (`lib.rs:201` → `:202`) [hosted].

### Soundness issue in #89's `--target` [read]

- `mir/mod.rs` dumps with `cargo rustc` at the host target. It is not passed a target.
- `mir_lift` finds a body by crate and local path only, with no span or target check (main `project.rs` `mir_lift`: `dumps.crates.get(&krate).and_then(|c| c.get(&local))`).
- Consequence: with `--target T` ≠ the dump host and `--mir`, `stated` keeps T's variant, and the MIR lift can translate the host variant's body under T's source row and κ.
- This agrees with the exact-head review on #89. It is a source-confirmed missing check, not a reproduced false proof.

### Supersession and consolidation

- **#70 supersedes #89's change 1.** #70 is the superset fix for the duplicate row and also closes κ nondeterminism and the MIR ambiguity.
- **Contradictory expectations:** #89's no-target expectation (`effect`) and #70's (`residue` Collision) contradict each other. Both cannot merge. The merge-tree of the two heads conflicts in `project.rs`, ids, feature, CONFORMANCE, TEMPLATE-VERIFICATION and frontier [read].
- **Owner decision on precedence:** should an undecided effect-or-pure path show the **effect** (#89: the security facet names the capability the path may use) or the **least claim** (#70: Collision residue)?
  - A middle option is #70's Collision row with a detail naming the effect variant's capability. That would be a follow-up on #70.
- **#89's `--target` is a separate capability.** It needs its own ID (provisional UE-33+, owner allocation) and, before admission:
  1. dump provenance: `uorust mir --target T` passes `--target` and records the triple beside the dumps;
  2. a typed refusal when `project --target` differs from the dump's triple, with a cross-target negative and a matching-target positive using real MIR;
  3. its no-target test expectation rebased onto #70's Collision row;
  4. an `Options` constructor or `#[non_exhaustive]` decision for the public API;
  5. regeneration within the ceilings.

**Attribution:** #37 reporter and #89 humuhumu33; #70 Knapp-Kevin. #70's PR body credits the reproduction shape to #37.

### Sequence

1. Owner decides the effect-versus-Collision precedence.
2. Admit #70: exact-head `just vv`, then a regeneration commit if main moved. It only needs `frontier.toml` and `TEMPLATE-VERIFICATION.md` merged against #86 (merge-tree conflicts) [read].
3. #89 author rebases only the `--target` part onto main plus #70, with the four items above. Otherwise it stays as design input.
4. #89's UE-29 must change in any case, because UE-29 belongs to #86 per the allocation table.

---

## 3. #13 → #14 → #15 stack (humuhumu33)

### Shape [read]

- All three PRs target `main`. #14 is #13 plus `781ccaef`. #15 is #14 plus `96d06b23`.
- Merge-base `d76b9548`, 171 commits behind main.
- Merging any head into main conflicts in exactly three files:
  - `crates/uorust/src/lift.rs`: one hunk in `method_typed`. Main split the checked-arithmetic arms into `method_nat_checked_*` helpers, and the stack adds the `into` (UE-25) and `checked_div` arms. Resolve by keeping main's helpers and adding the two `into` arms.
  - `frontier.toml`: regenerate.
  - `model/ids.toml`: ID allocation.
- Sizes:
  - #13: 7 commits, +3751/−250, 21 files.
  - `781ccaef`: +520/−95.
  - `96d06b23`: +139/−2. Adds `.github/workflows/model-export.yml` and `crates/uorust/spec/foreign_model.rs`.

### Statements (from `pr/15:model/ids.toml`)

| ID | Statement |
|---|---|
| UE-21 | a `&mut self` method returning `()` lifts as state threading by `Threading::threadedRecord` |
| UE-22 | nested place writes thread by `Threading::placeWrite` |
| UE-23 | `to_le_bytes`, `from_le_bytes`, bool `as uN` by Prelude definitions; enum casts by index or literal discriminants |
| UE-24 | a crate reads the types of the workspace crates it depends on |
| UE-25 | `?` and `.into()` convert by the lifted `From` impl |
| UE-26 | `Self` and associated types; `T::m(x)` picks the impl by the argument's type |
| UE-27 | `match x { lits/ranges => unsafe { transmute::<uN, E>(x) } }` reads as variants |
| UE-28 | `AccountMeta::new` and `new_readonly`, pinocchio `likely` and `unlikely`; model export regenerated by `model-export.yml` |

### Admission blockers beyond conflicts

- **Certified-scope edits.** `lift.rs` (+542 in #15) and `lex.rs` are in the certified scope (`uorust::lift`, `uorust::lex`). Any certified function whose κ changes becomes uncertified, and the UE-18 ratchet refuses a commit with more uncertified translator functions than its parent. Impact is **not established**. It needs a regeneration plus a `just certified` re-export (Agent 2's lane).
- **New workflow.** `96d06b23` adds `.github/workflows/model-export.yml`. Workflow additions are owner-governed (bootstrap and template trust roots). Owner decision.

### UE-21 collision with #45 figures [read]

| Fact | Figures (afflom) | Stack (humuhumu33) |
|---|---|---|
| First commit using UE-21 | `b2a32191`, 2026-11-16 22:34:05 UTC | `7239b8cd`, 2026-11-17 23:57:47 UTC |
| First open PR carrying it | #11, created 2026-11-18 00:39 UTC; #11 contains `b2a32191` and its merge `994e23ca` | #13, created 2026-11-18 10:04 UTC |
| PR it is now in | #45, created 2026-11-21 | #13 |

- Neither is on main. By commit time and by PR-open time, figures used UE-21 first.
- The ledger already reserves **UE-32** for figures if renumbered.
- Renumbering figures touches one ID: `ids.toml`, the scenario, CONFORMANCE, and its TEMPLATE-VERIFICATION references. Renumbering the stack touches eight IDs across three PRs and their tests.
- This is an owner allocation decision. Priority favours figures; churn favours keeping the stack at UE-21–28 and moving figures to UE-32.

### UE-27 transmute identity defect: confirmed by reading, not by a run

The defect is in `lift.rs` at `781ccaef`:
- `transmute_in` accepts an `unsafe { f::<A, B>(x) }` when `f.segments.last().ident == "transmute"`, `A` is spelled `u8`…`u128`, `B` names a fieldless enum, and the argument is the scrutinee.
- `without_transmute` then replaces the whole `unsafe` block by the variant path whose discriminant equals the arm's value.
- Because the call is replaced before call lifting, **the callee is never resolved.** Any function named `transmute` (a local module's, a `use`d one, a workspace generic) is read as the intrinsic.

Concrete failing input:
```rust
pub mod local { pub unsafe fn transmute<A, B: Default>(_a: A) -> B { B::default() } }
impl Default for Code { fn default() -> Code { Code::A } }
pub fn shadowed(v: u8) -> Option<Code> { match v { 9 => Some(unsafe { local::transmute::<u8, Code>(v) }), _ => None } }
```
Rust returns `Some(Code::A)` for 9. The lift states `Code.B`. `unsafe` blocks are otherwise residue (`lift.rs` refused-forms list), so UE-27 is the only path that admits one, which makes this a soundness boundary.

**Checked and not defective** [read]:
- Guards are `Pat::Guard`, so `pattern_values` returns `None` and the arm is not read.
- A value naming no variant returns `None` and the function stays residue; the test's `wide` covers this.
- Negative or non-literal discriminants return `None`.
- A size mismatch with the real intrinsic is a compile error (E0512).

**Lesser issues:**
- No `#[repr(uN)]`-matches-width check. Ingest records no repr, and repr(Rust) layout is not guaranteed.
- The OR-pattern 4096 bound is checked after accumulating. Each range is bounded, and the file size bounds the rest.

**Candidate fix:** branch `wip/agent5-ue27-identity`, commit `26400354` on `781ccaef`.
- Accept only the full paths `core::mem::transmute` or `std::mem::transmute`, with no generic arguments on `core` or `mem`.
- It is a slice pattern, so it adds no closure row.
- It adds `codes::shadowed` to the UE-27 test, asserting it is not lifted and is a residue row.
- Conservative cost: a bare `transmute` imported with `use core::mem::transmute;` is no longer read.
- Residual: a local `mod core { pub mod mem { ... } }` could still shadow by text. The compiler-resolved fix is to confirm the callee from the MIR dump (`core::intrinsics::transmute`) when `--mir` is present.
- Not compiled or run: the stack is stale and host builds are barred.

### Decisions needed

- **Owner:**
  1. ID allocation: UE-21 for the stack or for figures.
  2. Whether `model-export.yml` and the vendored `spec/foreign_model.rs` are acceptable.
  3. Sign-off on transmute-safety scope.
- **Author:** keep the stack intact for attribution, as the backlog lane already asked. Rebase once onto current main after the small admissions, and take the UE-27 correction or an equivalent.

### Sequence

1. Small admissions first: #86 or the #85 consolidation, and #70.
2. One current-base rebase of the whole stack by the author, resolving the single `lift.rs` hunk by keeping main's helpers.
3. Apply the UE-27 identity fix.
4. Regenerate the frontier, verdicts, self model and model.
5. Certified re-export and ratchet check.
6. Exact-head `just vv`.

---

## 4. #11 and #45 (afflom): admissible portions

### Structure [read]

- **#45** (recovery `f502f454`): 726 commits ahead of main, +35777/−5244, 124 files.
  - Content: seven lane merges (join, amb2, projection, register, lift/ownership, stdlink, figures), then fixes `af0db66d` and `58a539df`, then figures-reads-lift (`aef5a21f`, `822e75bc`, `41882fb7`), then recovery merges.
  - UE-21 (figures) is its only new ID.
  - Fails the ceilings by +305 unlifted rows.
  - `git diff --check` reports a new blank line at EOF in 11 files under `thermostat-prism/library/thermo-core/language/prism.{arch,sec,qual}/entries/`. These are byte copies of SDK lexicon entries, and main's top-level `thermostat-prism/language/…` copies end the same way.
    - **Do not strip them.** That breaks byte equality with the SDK.
    - Exempt the path in `.gitattributes` (`-whitespace`) or have the check skip vendored lexicons. Owner decision; not template-locked.
- **#11** (`e7d21759`): contains all seven #45 lanes up to the figures merge `994e23ca` (merge-base with #45). It lacks #45's later fixes. It adds 135 native-MIR commits.
  - `ids.toml` adds UE-21…UE-135 and drops main's CI-01…CI-05, CM-01…03, PG-01 and SM-07, because its base is old.
  - Large edits to certified-scope files: `lift.rs` +6194/−2076, `mir/*`, `lex.rs`.
  - Over all three ceilings.
  - **Not admissible as a unit.** Every UE ID from UE-21 up collides with allocated IDs (#13–15, #86, #91, #93, and the UE-32 reservation).

### Independently valuable and admissible portions, in order

Each must be a separate small change on main. Each must stay within 901 / 95 / 190, with new functions lifting or replacing existing rows. Each needs a provisional ID only if it is a new capability.

1. **`58a539df` lift fix** (closure helpers read shared homonyms).
   - Applies to main: same code at main `lift.rs:10730` and `:10758` [read]. `lift.rs` merges cleanly; only the test location and the factory model conflict.
   - It is a latent ordering bug on main. Without it a helper can be placed before the homonym it calls, giving LLT4001.
   - `lift::lift_all` is a residue row on main, not certified, so the ratchet is unaffected.
   - Rewrite its new closure `meant` as a loop so it adds no closure residue row. No new ID (UE-17 correctness). About 25 lines plus one test.
2. **`34d32375`**: default `--name` is the root package's, never the directory's. +72/−3, one `lib.rs` conflict. Projection determinism.
3. **`bff84769`**: a path outside the root is written with `..` steps, never absolute. +125/−12, a `project.rs` conflict. It complements #90's `path_text`: both remove host-dependent absolute paths. Sequence it after the #85 consolidation.
4. **amb2 lane** (`6d6a4838`, +1122/−229): inline-module item keying. A correctness fix for calls inside inline modules read as the file's own function. Medium size; ceiling impact not established.
5. **The other lanes, each as its own capability:** join, projection-limits, register law, lift-ownership, stdlink. Each is 1.7k–2.8k lines, introduces new modules (`shard.rs`, `library.rs`, `project/library.rs`, `embedding.rs`, `ownership.rs`, `limits.rs`) and depends on earlier lanes. Only after the owner scopes them.
6. **Figures** (UE-21 → UE-32 per the ledger, if the owner keeps the stack at UE-21): last, because it depends on `library.rs` (stdlink) and is the largest single lane (+6628).
7. **#11's 135-commit native-MIR delta:** re-proposed per capability with fresh provisional IDs (UE-33+), only after #45's portions land. Its PR body itself says full release acceptance is pending.

**Attribution:** all #45 and #11 work is afflom's branches. The commits are authored "Claude" and requested by Alex, per the PR body. Ports must cite the source commit.

**Owner decisions:** whether to split #45 at all, versus closing it as superseded by per-portion changes; the figures ID; the lexicon whitespace exemption; and whether #11 is retained only as an evidence archive.

---

## 5. Candidate branches and bounded check

| Branch | Head | Base | Content |
|---|---|---|---|
| `wip/agent5-85-consolidated` | `7064a4bb` | lead `f3a702b9` | `86570331`: #90 `path_text` (author humuhumu33); `a136da70`: the merged link design with the Windows trial link; `7064a4bb`: CONFORMANCE.md and `app/src/Security.lex.tex` from the SDK writers |
| `wip/agent5-ue27-identity` | `26400354` | #14 `781ccaef` | intrinsic-path check and the `shadowed` negative test |
| `wip/agent5-integration` | (this report) | `origin/main` | this document only |

Bounded SDK check of `a136da70` (label `a5c85`), log `$S/bench/logs/a5c85-a136da70.log`, 2026-12-01 18:09–18:11 UTC, exit 0 [SDK]:

- `xtask check-model --write` and `just self-model-write` changed only `CONFORMANCE.md` (UE-29 row) and `app/src/Security.lex.tex` (`ingest.rs:438` → `:449`). Both are committed as `7064a4bb`, taken from the job's diff.
- `cargo clippy -p uorust --all-targets --locked -- -D warnings` on Linux: clean.
- `cargo clippy -p uorust --lib --locked --target x86_64-pc-windows-gnu -- -D warnings`: clean. This is a cross-compile; the target was added with rustup inside the container.
- `cargo test -p uorust --lib --locked -- registry:: path_text`: 9 passed. That covers the four UE-29 tests, `library_roots_link_the_sources_themselves`, and `path_text`.

What the candidate still needs:
- `just generate` for `frontier.toml` and `lift-verdicts.toml`, then a ceiling check.
- Exact-head `just vv`.
- A native Windows run.

The plants in the TEMPLATE-VERIFICATION table were not rerun.

`wip/agent5-ue27-identity` was not compiled. Its base is 171 commits behind main, and building it would invalidate the shared SDK cache.

---

## 6. Follow-up SDK evidence (2026-12-01, after the lead's request)

### 6a. `just generate` on `wip/agent5-85-consolidated` at `7064a4bb`: over the residue ceiling

**Job:** `gen85a`, log `$S/bench/logs/gen85a-7064a4bb.log`.

| Field | Value |
|---|---|
| Log sha256 | `2493f4951e8e8267b26c947c4845849e93f164621c6eb7c202767d6c1fae78f3` |
| Run | 19:59:03–20:15:40 UTC (16.6 min) |
| Exit | 0; `GENERATE_EXIT=0` |
| Disk guard | 9.46 GB free before the run, 9.33 GB after |
| Files changed | `frontier.toml`, `lift-verdicts.toml` |
| Patch | `evidence/gen-7064a4bb.patch`, sha256 `4f1f28749632e2efe6a29c548f95f27b33852062ec354116ba73ecfe13d0c700` |

**Result:** 351 of 1538 functions lifted. Residue **902**, foreign 95, effect 190. Main is 348 / 1534 with 901 / 95 / 190. **Residue is one row over the 901 ceiling.** Per the instruction, the output was not committed and no `just vv` was queued.

**What grew:** one new residue row, `uorust::ingest::path_text`, reason `mir`, detail `mir::Ty: std::path::Path` (it takes `&Path`). That is #90's function.

Rows whose κ changed but whose table did not:

| Function | Table |
|---|---|
| `ingest::package` | effect |
| `registry::embed_crate` | effect |
| `registry::layouts` | effect |
| `registry::lift_crate` | effect |
| `registry::embedding_supported` | lifted |
| `registry::host_links` | lifted |
| `registry::link_dir` | residue |

Lifted (351), foreign and effect are unchanged against `f3a702b9`. No translator (certified-scope) rows changed: the only modules touched are `ingest` and `registry`.

**Possible corrections:** these are suggestions only and are not applied.
- (a) Keep the verbatim-prefix logic inside `package`'s existing local closure, as main had it, so no new function row is added.
- (b) Have `path_text` take `&str`, with the caller passing `to_string_lossy()`, so it can lift. Whether it then lifts is not established.

Either needs another `just generate`.

### 6b. UE-27 identity defect: reproduced, and the fix is confirmed

**Job:** `ue27a`, log `$S/bench/logs/ue27a-670be5ed.log`.

| Field | Value |
|---|---|
| Log sha256 | `82defb49ed31d7d07532b6993b5cc22726802ab28d286491b0bd88a9b087cf16` |
| Run | 20:15:42–20:16:30 UTC (0.8 min) |
| Exit | 0; clean=0 |

**Commits under test:**
- `wip/agent5-ue27-plant` at `670be5ed`: `lift.rs` is #14's `781ccaef` byte for byte, and `engine.rs` is the fix's. This tree is exactly #14's head plus the new negative test, which makes it also the "fix reverted" plant.
- The fix's `lift.rs`, from `26400354`, was then checked out over it.

**Results:**
- **Plant / #14 head:** `an_integer_read_as_a_fieldless_enum_is_its_variant_ue_27` FAILED at `engine.rs:2275`, with `shadowed lifts: ["codes::Code::default", "codes::code", "codes::shadowed", "codes::value"]`. So #14 lifts a call to a same-named non-intrinsic `local::transmute` as the intrinsic. `PLANT_EXIT=101`.
- **With the fix:** 1 passed. `FIX_EXIT=0`.

#14's registers were not regenerated.

### SDK time used by this lane

| Job | Minutes |
|---|---|
| `a5c85` | 1.4 |
| `gen85a` | 16.6 |
| `ue27a` | 0.8 |
| **Total** | **18.8** |
