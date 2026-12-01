# `&mut T` translation blocker: root cause, shapes, and a bounded first slice (2026-12-01)

Read-only analysis of `main` at `ebfb8d94ffa3aff4d3ec25e93ca99a9d7570020c`, written for whoever eventually writes the translator change. It was done with Python and git only:

- no SDK and no cargo were run;
- no production file was changed;
- nothing here was reproduced natively.

Facts read directly from code or registers are cited by file and line. Inferences are labelled as inferences.

The analysis rests on these sources:

- **Translator source:** `crates/uorust/src/mir/link.rs` (blob `da7780fa`), `crates/uorust/src/mir/lower.rs` (blob `d2eaf2af`) and `crates/uorust/src/project.rs` (blob `ef8938e1`).
- **Registers:** the core register module files at the same commit, last regenerated in `6381b395` on 2026-11-16. That regeneration is older than later translator commits; see `census-reconciliation-20261201.md` on `wip/agent4-census`.
- **Core library source:** rust-src 1.97.1 from the host's rustup toolchain. It has the same version string as the pin, but I did not compare it byte for byte with the SDK's copy.

Fixture: [`fixtures/mut-ref-rows-ebfb8d94.json`](fixtures/mut-ref-rows-ebfb8d94.json) lists all 1,147 rows, each with its shape label, module, path, κ, cause and `at`.

## 1. Root cause

### The MIR path already handles `&mut T`

The cause text `mir::Ty: mut <T>` reads as if the translator refuses mutable references. It does not. The MIR path already lowers `&mut` parameters and locals as Aeneas-style backward functions:

- **Type.** `lower::ty` reads `&mut T` as the `T` it borrows (`lower.rs:7285-7299`: "A mutable borrow holds the value it borrows… the translation follows a borrow whose place it knows (`Val::Mut`, a `&mut` parameter)"). The signature of a translated function takes a `&mut T` parameter as its `T` (`project.rs:4513-4521`).
- **Threading.** `lower::threaded` (`lower.rs:346-395`) picks out the parameters that hold a mutable borrow. `lower::threaded_result` (`lower.rs:398-405`) makes the definition return `(ret, threaded params…)`. A threaded parameter that is rebound to another borrow is refused (`lower.rs:755-768`).
- **Place representation.**
  - `Val::Mut(IrPlace)` is "a mutable borrow of a place … a call that takes it returns the place's new value as well (its backward function, as in Aeneas)" (`lower.rs:131-134`).
  - `Fun::borrowed` (`lower.rs:1948-2000`) resolves a `&mut` place through reborrows, `&mut` parameters, field paths, raw pointers and lending locals.
  - `Fun::write` (`lower.rs:2005+`) writes through a `Val::Mut`, or rebuilds the local's value with the part replaced.
  - `Rvalue::Ref(Mut, p)` becomes `Val::Mut(borrowed(p))` (`lower.rs:4056`).
- **Calls.** `instance_called` gives back the callee's `&mut` arguments in its result tuple (`lower.rs:6466-6469`).

So the generalized machinery for "`&mut T` as threaded state" already exists on the MIR path. It is what UE-17 delivers.

### Where the `mut <T>` cause comes from

The cause is produced by a linker naming step, not by the type or place machinery.

1. `CoreLink::instance` (`link.rs:745`) resolves a call to the MIR text of a core body. When several bodies share one path (they are impls written by one macro), it names the instance by the types of *every* parameter. It does this by pushing `("Self", t)` for each parameter, with `t` cut from the signature text by `t.trim_start_matches('&')` (`link.rs:1033-1040`):

   ```rust
   // Impls a macro writes share its path: each is named by the types
   // its signature takes too.
   if self.bodies.get(&path).is_some_and(|b| b.len() > 1) {
       let (params, _) = signature(&out)?;
       for p in params {
           let (_, t) = p.split_once(": ")?;
           bound.push(("Self".to_string(), t.trim_start_matches('&').to_string()));
       }
   }
   ```

   For a parameter `_1: &mut u8`, this pushes the text `mut u8`, which is not a type. The `trim_start_matches('&')` strips `&` but never `mut `. Every other place in `link.rs` that strips a reference also strips `mut ` (`link.rs:524`, `link.rs:701`, `link.rs:950`, `link.rs:967`), and so do the certified `lower::mut_target` and `lower::referent`.
2. `Fun::shared` (`lower.rs:6397`) then requires every bound type to lift. At `lower.rs:6413-6415` it runs `if !is_const_argument(b) { ty(b, self.cx.types)?; }`. `ty("mut u8")` falls through to the path-type branch and returns `Residue::Type("mut u8")` (`lower.rs:7195`, `bad()` at `7197` or the `std_printed` fallbacks at `7531`/`7534`).
3. Because `ty` is applied with `?`, the residue propagates unwrapped. It is not wrapped as `TerminatorKind::Call: … stops at …`. `project::mir_residue` turns `Residue::Type(t)` into `Mir("Ty: {t}")` (`project.rs:4813-4818`). The row's cause is therefore the bare `mir::Ty: mut u8`.

**Consequence.** Any body that calls a macro-written core impl whose signature takes a `&mut` parameter becomes residue at that call, before the callee is ever lowered. This includes `&mut self`, `&mut Formatter` and `&mut H`. The named type in the cause is the callee's `&mut` parameter, not something in the caller's own signature.

**Evidence from the registers that this is the mechanism.** This is an inference, but it is consistent across all 1,147 rows.

- **Every row matches the pattern.** In each one the body passes a `&mut` through to a callee that is written by a macro, or reified from a trait object such as `<int as Debug>::fmt`. No row is a body whose own `&mut` use is refused.
- **The callees themselves translate.** 815 of 815 by-value op-assign impls translate: arith 80, bit 327, wrapping 216 and saturating 192 (`num`/`ops` module files). Yet 795 of the 815 `forward_ref_op_assign` forwarders (`library/core/src/internal_macros.rs:61`, `fn $method(&mut self, other: &$u) { $imp::$method(self, *other); }`) are residue, with `mut <self type>` as the cause.
- **Where linking succeeds, the forwarder translates.** 20 forwarders of the same macro (`core::arith::<impl at internal_macros.rs:61>::{add,sub,mul,div,rem}_assign#13-#16`) translate, with threaded result `(Unit, Nat)` (bridge `pending = signature: TupleUnitNat`). So passing `&mut self` through is not the obstacle once the call links. Why these 20 link is not established. Their `(Unit, Nat)` result suggests float types, held as `Nat`, whose by-value callee may be a single body at its path.
- **Formatter and Hasher rows have the same shape.**
  - Some pass `f` or `state` straight to a macro-written callee, for example `fmt::$Trait::fmt(&self.cast_unsigned(), f)` at `fmt/num.rs:54` and `Hash::hash(&self.as_inner(), state)` at `num/niche_types.rs:81`.
  - Others reach one through the format-argument path. `lower.rs:5650-5700` calls the reified `fmt` method with the argument text `"&mut fmt::Formatter<'_>"`. `lower.rs:4155-4170` lowers a `&dyn Debug` coercion into a call of `<source as Debug>::fmt`.

**Not established.** That every one of the 1,147 rows stops at exactly `link.rs:1039`. It is the only place in `mir/` that strips `&` without `mut ` and feeds the result to `ty()` through an `Instance`, which is why I attribute all 1,147 rows to it. A native replay of one row per shape (see T6) would settle it.

### What machinery would admit `&mut T` in these rows

**First slice.** It needs no new machinery: stop the naming device from feeding a non-type to the lift check. There are two options; B is recommended.

- **Option B.** Keep the bound text, which keeps instance names distinct. `lex::pascal("mut u8")` is `MutU8`, so a `&mut`-taking body and a by-value body at one path never share a LexLean name. Strip the `mut ` marker only for the lift check at `lower.rs:6413-6415` and the stdlib twin at `lower.rs:6625-6627`, for example `ty(b.strip_prefix("mut ").unwrap_or(b), …)`.
  - Instance texts are unchanged. Text substitution uses `generics` (`link.rs:1028-1031`), not the `Self` pushes.
  - So are names of instances that link today. The only bounds affected are ones starting `mut `, and those always failed.
- **Option A.** Normalize at `link.rs:1039` with `lower::mut_target(t).or_else(|| t.strip_prefix('&')).unwrap_or(t)`.
  - This drops the `Mut` marker from names, so names could collide. Low probability, but a naming test (T2) is needed.
  - `mut_target` is a certified root (`crates/certified/manifest.toml`), so calling it is fine. Changing it is not; see section 3.

**Later slices.** These are generalized machinery the remaining blockers will need. They are not part of the first slice.

1. **Mutable borrow of an indexed place, `&mut a[i]`.**
   - `Fun::borrowed` accepts only `Field`, `Deref` and `Downcast` steps (`lower.rs:1979-1993`). Anything else is "BorrowKind::Mut of a place behind a shared reference" (`lower.rs:1997`).
   - The fix is to extend the place language with `Index`/`ConstantIndex` and write back with a list update (cf. UE-22's `placeWrite` in #13, on the surface lift).
   - Measured: 42 core rows already name this cause, and shape S4 below is expected to land on it.
2. **A `&mut` held in an aggregate (Formatter builders).**
   - Refused at `lower.rs:4113-4143`: "a mutable borrow held in a value, whose writes would not reach the place it borrows".
   - `st.lends`, the lending locals, exists for some cases. Builders such as `DebugTuple` and `DebugStruct` need the lent value threaded back when the builder finishes.
3. **`&mut` into slice elements: `IterMut`.** 39 rows name `mir::Ty: slice::iter::IterMut<'_`. This is memory-model work and out of scope here.

## 2. The 1,147 rows by shape

Rows carry no item-kind or use-shape field. The shape is assigned from the row's path, which carries the impl span and function name, and from the core source at that span. The rules are in the fixture, which has one `shape` per row. Every row has exactly one shape, and the total is 1,147.

| Shape | What the body does with the `&mut` | Rows | Cause types | Callee and expected next blocker after slice 1 (prediction, not measured) |
|---|---|---:|---|---|
| S1 | Compound-assign forwarder `T op= &U` (`internal_macros.rs:61`): passes `&mut self` to the by-value `op_assign` | 795 | int 384, Wrapping 216, Saturating 192, bool 3 | All 815 by-value callees translate, and 20 sibling forwarders already translate, so **likely translated**. The bridge would then see `(Unit, T)` signatures |
| S2a | Integer radix/Display forwarder `fmt::$Trait::fmt(&x.cast_unsigned(), f)` (`fmt/num.rs:54`, `:83`) | 36 | `mut fmt::Formatter<'_>` | Depends on the callee `fmt` (core `fmt` rows: 60 translated, the rest residue on `Operand::Constant`, `exp_u64` and others). Mixed; unknown |
| S2b | Niche-type Debug forwarder (`num/niche_types.rs:88`) | 19 | same | Same as S2a |
| S2c | `impl Trait for &T` / `&mut T` blanket forwarder `$tr::fmt(&**self, f)` (`fmt/mod.rs:2871`, `:2875`) | 16 | same | Same as S2a |
| S2d | Other `fmt` impls: `#[derive(Debug)]` structs and adapters, tuple Debug (`fmt/mod.rs:3087`, 12), `NonZero`/`Wrapping`/`Saturating`/`Pin` fmt, and others. They pass `f` to a callee or a `&dyn Debug` field | 161 | same | Likely next: builders holding `&mut Formatter` (later slice 2) or callee residue. Unknown |
| S2e | Panic and failure paths that format arguments (`do_panic::runtime` ×24, `panic_*`, `assert_failed*`, `Result::{expect,unwrap,…}`, `slice_error_fail*`, `partition_at_index`, `pointer_fmt_inner`, `check_utf8_boundary`) | 42 | same | Reach `<T as Display/Debug>::fmt` through reified `rt::Argument`. Unknown |
| S3 | Hasher pass-through `Hash::hash(&x, state)` / `x.hash(state)` (`niche_types.rs:81` ×19, tuple `hash/mod.rs:890` ×12, others) | 40 | `mut u32` (H=u32) | **Likely still residue.** Under the canonical binding H=u32, the callee writes through `<u32 as Hasher>::write_*`, a bound u32 does not meet. This is an instantiation limit, not a `&mut` one |
| S4 | Ipv4/Ipv6 bit ops: `self.octets[idx].op_assign(rhs.octets[idx])` in a loop (`net/ip_addr.rs:2471`), and by-value ops via a local `lhs op= rhs` | 24 | `mut u8` 4, `mut Ipv4Addr` 10, `mut Ipv6Addr` 10 | **Likely still residue** at `&mut self.octets[idx]` (index place; later slice 1) |
| S5 | `&mut slice::Iter<'_, u32/u8>` passed to iterator-macro methods (`slice/iter/macros.rs`, `split_once`, `rsplit_once`, `slice_contains`, `round_up`, `fmt::str::fmt`) | 9 | `mut slice::iter::Iter<'_, …>` | Depends on Iter's pointer-based methods. Unknown |
| S6 | Other: `&mut [u32]` through `impl Debug for &mut T` (3: `SplitMut`, `SplitInclusiveMut`, `ChunkByMut`); `BorrowedBuf` fmt (1); `ByRefSized` fmt with `mut u32` (1) | 5 | as listed | Unknown |
| **Total** | | **1,147** | | |

The first slice removes the `mir::Ty: mut <T>` cause from all 1,147 rows, if the root cause above holds. That much is a prediction to verify (T6). How many rows then *translate* is not established.

- **S1 (795 rows) is the one shape with strong evidence for full translation.** Its callees translate, and so do sibling forwarders.
- **S3 and S4 (64 rows) are expected to stop at a later, different cause.**
- **S2 and S5–S6 (288 rows) are unknown.**

Rows that advance to a new cause are not regressions. The register records the next cause.

## 3. Interaction risks

### UE-18 translator ratchet

From `model/ids.toml`: "a commit under which more translator functions are uncertified than under its parent is refused". The translator scope is `certify::SCOPE` = `uorust::mir::`, `uorust::lift::`, `uorust::lex::` (`certify.rs:48`).

- **The functions slice 1 edits are already residue and uncertified** in `frontier.toml`:
  - `uorust::mir::lower::Fun::shared`;
  - `uorust::mir::link::CoreLink::instance`.

  Editing them gives them new κ (a changed function is a new question) but does not raise the uncertified count. Regenerate the register and the self projection; `CONFORMANCE.md` and the frontier are regenerated by tool, never by hand.
- **Do not add a helper function.** A new function in `uorust::mir::` that does not lift and certify raises the uncertified count, and the ratchet refuses the commit. Inline the strip (`strip_prefix("mut ")`), or call the existing certified `lower::mut_target`.
- **Do not modify `lower::mut_target` or `lower::referent`.** Both are certified roots (`manifest.toml`: `uorust_certified_mut_target`, `uorust_certified_referent`). A change alters their κ and breaks the manifest's root join. That trips `1b705b7c`'s "lost root" refusal and needs a fresh certified export (E1/Agent 2 territory). Changing visibility counts too, for example making `referent` `pub(crate)`, because the κ covers normalized tokens. `lower::threaded_result` is refused, not certified (LLB6005), and is also out of bounds for this slice.
- **The UE-18 equal-κ requirement.** The certified and hand-written translators must write equal-κ core registers on amd64 and arm64, twice each. Because the slice changes only residue functions that run hand-written in both modes, the certified packages are untouched. The new rows must still be produced identically by both translator modes, which the existing UE-18 gate checks. That needs the pinned SDK and is not run here.
- **Core register monotonicity.** No row recorded translated may regress. The slice affects only bound texts beginning `mut `, which always failed `ty()`. Callers translated today never carried such a bound (any such bound fails the caller via `?`), so their instance names and texts are unchanged under option B. T2 guards this.

### #13 UE-21 (state threading) overlap

- **#13's UE-21 is not the same machinery.** It lives on the *surface* (syn AST) lift of workspace product code. Per its description, its parts are:
  - `app/src/Threading.lex.tex`, which exports `threadedRecord` and `placeWrite`;
  - changes to `lift.rs` and `project.rs`.

  It lifts a `&mut self` method of a struct the lift names, returning unit, as old value to new value. A value-returning `&mut self` method stays residue there.
- **The MIR path's threading is separate code that predates #13:** `lower::threaded`, `Val::Mut` and `instance_called`. It already returns `(ret, threaded…)`, so it covers value-returning `&mut` functions too.
- **The slice proposed here touches neither #13's mechanism nor its files.** #13's file list has no `mir/link.rs` or `mir/lower.rs`. So it does not duplicate UE-21.
- **The overlap is conceptual.** Later slice 1 (indexed `&mut` place writes) is the MIR-path analogue of #13's UE-22 `placeWrite`. Whether to reuse `placeWrite`'s exported LexLean definition for list updates is an owner decision; I recommend raising it before writing later slice 1.
- **Textual conflict.** Both changes regenerate `frontier.toml` and `CONFORMANCE.md`; whichever lands second regenerates.

### Certified scope

- **`mir/link.rs` and `mir/lower.rs` are in `certify::SCOPE`.** The slice does not create or alter certified roots.
- **E1 (Agent 2) is exporting LLV7015 roots.** A concurrent certified sync could overlap with the register regeneration, so sequence after E1 lands, per the ledger's integration order.
- **Workspace ceilings must not grow:** residue 901, foreign 95, effect 190. If `Fun::shared`/`CoreLink::instance` change but stay residue, the counts are unchanged. Adding code to a lifted function could turn it to residue, so keep edits inside the two residue functions.

## 4. Proposed failing tests (text only; not added to production test files)

Each test should fail on `ebfb8d94` and pass after the slice. Each also gets a planted defect that it must catch. The MIR texts must be captured from the pinned toolchain's dumps, for example by copying from the census dump of the named κ. Do not hand-write them: MIR print details such as lifetimes and `#N` suffixes matter.

- **T1 (lowering, unit, `mir::lower` tests):** "a forwarder that passes its `&mut self` to a macro-written impl translates".
  - Fixture: the dumps of `core::bit::<impl at library/core/src/internal_macros.rs:61:9: 61:36>::shl_assign` (κ `11e760c5c38799115b93826e7f055803dcc689c8aba1357ef43040320b8973e2`, `mut u8`) and of its by-value callee, plus a second body at the callee's path so that `bodies[path].len() > 1`.
  - Assert: the forwarder lowers to a definition taking `(self: Nat, other: Nat)` and returning the threaded `(Unit, Nat)`. Its residue must not be `Ty: mut u8`.
  - Today it fails with `Residue::Mir("Ty: mut u8")`.
  - Planted defect: drop the threaded result (return the old `self`). T5 must catch it.
- **T2 (naming, unit):** "instances at one macro path stay distinctly named, and names that link today are unchanged".
  - Two bodies at one path: one takes `_1: &mut u8, _2: u32`, the other `_1: u8, _2: u32`. Their instance names differ.
  - A call that links today (e.g. the existing `bool` fixture's `then_some`) keeps its exact name.
  - Planted defect: normalize by dropping both `&` and `mut ` from the *name* (option A without a marker). T2 must fail if the two collide.
- **T3 (negative control, unit):** "a `&mut` parameter rebound to another borrow stays residue". A body that rebinds a threaded parameter still yields `Statement::Assign: a `&mut` parameter rebound to another borrow` (`lower.rs:755-768`). The slice must not bypass it.
- **T4 (bound control, unit):** "a mutable borrow of an indexed place stays residue". An S4-shaped body (`&mut self.octets[idx]` in a loop) still yields `Rvalue::Ref: BorrowKind::Mut of a place behind a shared reference`. This pins the slice as bounded. When later slice 1 lands, T4 inverts.
- **T5 (semantics, bridge/differential):** for the S1 forwarder `u8 <<= &u32`, the translated definition agrees with the by-value impl on concrete inputs. Example cases: `1 <<= &3` gives `8`, and a shift ≥ 8 produces the overflow panic obligation exactly as the by-value body does. The planted defect from T1 (returning the old `self`) must be refuted.
- **T6 (register control, pinned SDK, via `qualify.sh` only; the writer's acceptance, not run here):** regenerate the core register, then check:
  - (a) none of the 1,147 κ in `fixtures/mut-ref-rows-ebfb8d94.json` has a cause starting `mir::Ty: mut `;
  - (b) no κ recorded translated at `ebfb8d94` regresses;
  - (c) the new cause or translated status is reported per shape, with S1's translated count reported and not asserted;
  - (d) the UE-18 equal-κ check holds on both translator modes.

## 5. Nonclaims

- The root cause is inferred from code and a consistent register pattern. It was not reproduced natively.
- The next blockers after slice 1 are predictions.
- Shape assignment is from path, span and core source text, not from a register field.
- The registers are older than later translator commits (`1f008b09`…`38f2d2c8`). `git log -L` shows that both cited ranges, `link.rs:1033-1041` and `lower.rs:6406-6416`, were last changed in `8b147872` (2026-11-16). That is the same commit that regenerated the registers, and the core rows followed in `6381b395`. So the rows were produced by this code at these lines. Whether current code reproduces every row exactly is still not established.
