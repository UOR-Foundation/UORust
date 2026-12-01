# E2 shared pointer invariants: design input for the evaluator writer

This is a work-in-progress design note on the `wip/agent3-e2-controls` branch.
It is not an accepted architecture, it does not designate the evaluator
writer (D5 is still open), and it changes no production semantics. It is
input for whoever D5 designates, under AGENTS.md R3 and LANES.md, and it
comes with:

- the provisional capability rows `UE-33` to `UE-36` in `model/ids.toml`
  (each says "provisional ID, pending owner allocation"), with scenarios in
  `features/suites/engine.feature`;
- the failing evaluator controls in `crates/uorust/tests/e2.rs`, one test
  named for each ID.

Every line number below is in `crates/uorust/assets/embed/src/Mir.lex.tex`
("Mir") or `crates/uorust/src/embed.rs` ("embed") at `origin/main`
`ebfb8d94`. The E2 machinery is the same on main and on the #45 recovery,
so the citations hold for both.

## 1. How pointers are represented today

| Concern | Today | Where |
|---|---|---|
| Location | `Value.pointer frame base steps`: a frame index, a local of that frame, and a path of field or element indices into the local's value. | Mir 137 (the `Value` inductive starts at 127); `Location` 430 adds `root : Option Value` |
| Allocation identity | Implicit. It is `(frame, base)`, and through a pinned root it is a by-value copy of the referent. There is no allocation id, no liveness and no generation. | `pinnedAt` 1283, `locateSteps` deref 1296-1309, `pointerTo` 1414 |
| Metadata kind | Not stored. A slice pointer and a thin pointer are the same value. `PtrMetadata` is computed as the field count of whatever value the pointer reaches. | `metadataOf` 1523-1538; the `UnOp.ptrMetadata` dispatch 1560 |
| Extent (slice length) | Not stored. A slice pointer must address a whole array, so its length is that array's length. | `wholeArrayPointer` 2481-2499 |
| Element pointer vs. array pointer | Not distinguished. `PtrToPtr` and `PointerCoercion` are the identity, so `*const [T; N] as *const T` still addresses the array, not element 0. | `evalCast` 1033 and 1038; `evalCastAssign` 1844 and 1849 |
| Element size, bytes | Not modelled. An offset counts in steps, with no layout, and a cast to `*const u8` changes nothing. | `offsetPointer` 2054-2064; `pointerOffset` 2466-2477 |
| Address | None. An exposed address is an index into a root table plus 1, not an address. | `evalExpose` 1788, `evalWithExposed` 1816 |
| Provenance | Equal to the location. No pointer exists that is outside every allocation, apart from integers (`Value.int`). | `placeOfPointer` 2193 |
| Vtable | A location whose value is a tuple is read as a vtable: entry 1 is the size and entry 2 the alignment. No coercion builds one. | `vtableEntry` 2525-2549, dispatched from 2556 |
| Subslice place | A subslice projection copies the selected elements into a pinned root, so a write through it is lost. | `locateSteps` 1322-1327; `writeAt` 1230 refuses pinned roots |

How the census gets from this to "blocked": an intrinsic named in any
`Outcome.undefined "intrinsic NAME[, NAME]: why"` string of Mir blocks every
body that calls it, statically, whatever its arguments are at run time. This
is `intrinsic_gaps` (embed 715) applied at the intrinsic callee (embed
3380-3390), over the strings `read_undefined` (embed 701) collects. That is
why all ten core bodies are blocked even though some of their calls already
evaluate. For example, `pointerOffset` returns the right distance for two
element places of one array; only other pairs reach its gap string.

## 2. The shared invariants

Every E2 family depends on the following invariants. They have to hold
together, so they belong in one representation, not four.

- **I1. Location, metadata and allocation are separate components.** A
  pointer value is `(allocation, path, metadata)`, where:
  - `allocation` is identity, for example `(frame, base)` plus a liveness
    generation, or a static or global id;
  - `path` is the element or field position inside the allocation;
  - `metadata` is one of `thin`, `length n` or `vtable v`.

  `PtrMetadata` reads `metadata`, never the pointee's shape. Today the
  metadata is derived from the pointee (Mir 1523), which breaks I1.
- **I2. A thin data pointer addresses an element.** A cast from an array or
  slice pointer to an element pointer (`PtrToPtr` whose target pointee is the
  element type) yields the path of element 0. Offsets move the last index.
  Today the cast is the identity (Mir 1038 and 1849), so `offset(p, k)` with
  `k > 0` on a pointer straight from an array is reported as UB "a pointer
  offset outside its allocation" (Mir 2064, the `lastStep` = `none` arm).
  This includes core's own `get_offset_len_noubcheck`, which casts and then
  offsets. **This is a wrong UB claim on defined Rust,** not only a
  refusal. `e2a::through_get_offset_len` and the `e2c::*` wrappers that are
  built with `offset` pin it.
- **I3. Extent is metadata, not the pointee's size.** A slice pointer of
  length `n` at element `i` of an array of `N` is representable for any `n`,
  including `0`, `n > N - i` and `usize::MAX`. Constructing one is defined
  even where reading through it is not. Reads and writes through it check
  `i + k < N`; a projection beyond `n` but inside `N` is UB by the slice
  contract. Today only `n == N` at `i == 0` is accepted (Mir 2499).
- **I4. Element size comes from rustc's layout.** Distances, byte offsets
  and alignment come from `crate::layouts` / `Generic.layout` of the type
  argument the call prints. The ordinal of a field is never used for this.
  A cast to `*const u8` keeps the allocation and path and changes the stride
  in which later offsets and distances count. Then `byte_offset_from` is the
  element distance times the element size, and a pointer between elements
  (a byte offset that is not a whole element) is representable as a byte
  position.
- **I5. Provenance is never forged.** A pointer that comes out of
  `ptr_mask`, a cast or an offset keeps the allocation of its input. An
  integer address is not a pointer. The evaluator never invents an address.
  Where a result depends on an address the abstract machine chooses, it
  answers `Outcome.undefined` with a cause that does **not** start with
  `intrinsic NAME:`. That keeps the case a model limit at run time without
  blocking every caller in the census.
- **I6. Undefined behavior versus a model limit.** `Outcome.ub` is used only
  where Rust's contract for the operation makes the case undefined: a read
  outside an allocation or view, different allocations in `offset_from`, a
  partial element, an unsigned backward distance, a pointer that is not a
  vtable. A case the model cannot place uses `Outcome.undefined`. An unknown
  or abstract address is never classified as proven UB.
- **I7. A vtable is built, never inferred.** An unsizing coercion
  (`PointerCoercion(Unsize)` to a `dyn Trait`) attaches `vtable v`, where `v`
  names the concrete type, and its size and alignment come from rustc's
  layout of that type. `vtable_size` and `vtable_align` read `v`. Memory that
  happens to hold a tuple is never a vtable. Today `vtableEntry` reads any
  tuple (Mir 2546-2548), and `e2d::not_a_vtable` pins this: it returns 8
  today.
- **I8. Every pointer path agrees.** Reads, writes (including through a
  subslice place), reborrows, calls and `Copy` preserve
  `(allocation, path, metadata)`. The pinned-root copy in the subslice
  projection (Mir 1322-1327) and in `Value.reference` (1299) breaks
  write-through for anything other than constants.

## 3. Each family's current refusal and the smallest change

### E2a: `aggregate_raw_ptr` (4 core bodies: `from_raw_parts`, `from_raw_parts_mut`, `get_offset_len_noubcheck`, `get_offset_len_mut_noubcheck`)

**Today.** `sliceFromParts` (Mir 2503-2523) returns the data pointer
unchanged for unit metadata. For length metadata it calls
`wholeArrayPointer` (2481-2499), which succeeds only if the pointee is a
tuple of exactly that length. Every other case gives
`undefined "intrinsic aggregate_raw_ptr: a subrange the memory model does not place"`,
and non-integer metadata gives `"... metadata the memory model does not place"`.
`get_offset_len*` additionally runs into I2 at its `offset`.

**Smallest change.**
1. Add a metadata component to `Value.pointer` (I1).
2. Make the element cast produce element 0 (I2).
3. Make `sliceFromParts` attach `length n` with no bound check (I3).
4. Make `metadataOf` read the component.
5. Make deref plus index through a length pointer check `i + k < N` and
   `k < n`. If either fails, the outcome is `ub "a read of a place that
   holds no value"`.
6. Make non-length metadata for a slice pointee
   `ub "an aggregate_raw_ptr whose metadata is not its pointee's kind"`.
7. Remove the two gap strings.

**Controls.**
- The full case already evaluates. Its theorem verifies today if the harness
  is sound.
- Prefix, interior, empty one-past, mutable interior, `u16` width, overlong
  and `usize::MAX` metadata, and the subrange through core's own
  `get_offset_len_noubcheck` must return the native values.
- `overlong_read`, `beyond_view_read` and `metadata_kind` must give the
  stated UB.
- Out of scope here (they need a null pointer value, which today exists only
  as `Value.int` through transmute): the fixture's `null_metadata_only`,
  `mutable_null_metadata_only`, and the `ptr::eq` halves of
  `overlong_metadata_only` and `empty_at_end`. Equality of pointers is
  `undefined "BinOp on a pointer"` today (Mir 857-858).

### E2b: `ptr_mask` (2 bodies: const and mut `mask`)

**Today.** `maskPointer` (Mir 2072-2093) keeps the pointer for the all-ones
mask. Any other mask on a placed pointer gives
`undefined "intrinsic ptr_mask: an address bit of a pointer the memory model places by its place"`
(2078). Integers are masked bitwise.

**Smallest change.**
1. Embed `ptr_mask::<T>` with `T`'s layout (as `Callee.metadata` does at
   embed 3361).
2. If `mask | (align_of::<T>() - 1)` is all ones, return the pointer
   unchanged (I5).
3. Otherwise answer `undefined "ptr_mask: an address bit its pointee's
   alignment does not fix"`. This is a model limit, not UB, and not a census
   gap.
4. Remove the gap string.

Alignment from the path is not enough on its own. An interior element is
only as aligned as its element type and its array, which is why the
`interior_aligned_pointer` control uses the element type's alignment.

**Controls.**
- `identity` verifies today.
- `known_alignment` and `interior_aligned_pointer` must return the read
  value.
- `unknown_alignment` must give the model-limit refusal.
- Left to the native fixture only, because they are `map_addr` OR and
  address arithmetic, not `ptr_mask`: tag round trip, masked-to-null, and
  integer address only (which works today through the `Value.int` arm).

### E2c: `ptr_offset_from`, `ptr_offset_from_unsigned` (2 bodies)

**Today.** `pointerOffset` (Mir 2466-2477) subtracts the final path indices
of two places with the same frame, base and leading path. Any other pair
gives
`undefined "intrinsic ptr_offset_from, ptr_offset_from_unsigned: pointers the memory model does not place in one array"`.
`finalStep` (2387) of an empty path is 0, so a pointer to the whole array
and a pointer to its element 0 compare as equal. The function has no element
size, no byte stride and no `isize` bound. Wrappers built as the native
fixture builds them (`as_ptr().add(k)`) stop earlier, at I2's wrong UB in
`offset`.

**Smallest change.**
1. Use I2 and I4.
2. With the same allocation, compute the distance as
   `(byte position a - byte position b) / size_of::<T>()`, where `T` comes
   from the call's type argument.
3. Answer `ub "a ptr_offset_from of a distance that is not a multiple of
   its element's size"` when the division is not exact.
4. Answer `ub "a ptr_offset_from of pointers into different allocations"`
   for two allocations that are both known.
5. Keep the existing unsigned-backward UB.
6. Bound the distance to `isize`.
7. Remove the gap string.

**Controls.**
- `element_places` (3) and `unsigned_backward` hold today.
- Signed forward and backward, unsigned forward, zero, one past the end,
  element and byte distance, and the nested array must return the native
  values.
- `distinct_allocations` and `nonintegral_distance` must give the stated UB.
- Left to the writer, because they need struct layouts the synthetic fixture
  does not carry (no `layouts.json`): the fixture's `fields_in_one_allocation`.
  The fixture's ZST case is a wrapper panic, not the intrinsic's
  precondition.

### E2d: `vtable_size`, `vtable_align` (2 bodies: `DynMetadata::size_of` and `align_of`)

**Today.** `vtableEntry` (Mir 2525-2549) reads the place the pointer
reaches. A tuple there is taken as a vtable. Anything else gives
`undefined "intrinsic vtable_size, vtable_align: a vtable the memory model does not build"`.
No coercion builds a vtable value. Core's bodies also pass through
`transmute::<DynMetadata, *const VTable>`.

**Smallest change.**
1. Make `PointerCoercion(Unsize)` to `dyn Trait` attach `vtable v` (I7).
   `v` holds the concrete type's size and alignment from `crate::layouts`;
   no physical slot layout is assumed.
2. Make `PtrMetadata` of a dyn pointer give `DynMetadata(v)`.
3. Make the transmute of `DynMetadata` to a pointer, the
   `vtable_size`/`vtable_align` reads, and `size_of_val`/`align_of_val` of a
   `dyn` read `v`.
4. A pointer that does not carry `vtable v` gives `ub "a vtable read of a
   pointer that is not a vtable"`.
5. Remove the gap string.

**Controls.**
- `byte` must return (1, 1).
- `not_a_vtable` must give the stated UB. Today it returns 8, and that is the
  defect to fix.
- The fixture's padded, empty, aligned-empty, Pair, dynamic-selection,
  mutable and boxed cases need struct layouts and `Box`. Add them when the
  writer's harness carries `layouts.json` for the synthetic types.

## 4. What the controls are and are not

- The census assertion (`census.evaluable == census.bodies`, with no
  blocking construct) is a static gate. Deleting a gap string would satisfy
  it without implementing anything. The semantic controls are the theorems
  that each test writes to `target/tmp/e2-controls/ue-3N/embed/src/E2Controls.lex.tex`,
  and `lexlean lock && lexlean verify` in that directory decides them. The
  designated writer should make them part of the gate, either by running
  `verify` from the test or by adding a `just` recipe, before claiming any
  family.
- The UB and undefined cause strings in the negative controls are proposals.
  The writer may reword them, but only in the same change that edits the
  controls, and the class (UB or model limit) is what is fixed.
- Expected positive values are the native outcomes the plan-branch fixtures
  record: E2a 10/10 at O0 and O3; E2b/c/d at plan `e75e7dd3`; E2d with the
  Pair correction at `7ba7e8ee`. The synthetic wrappers drop the parts of a
  case that need a construct outside the family (pointer equality,
  `is_null`, struct layouts). Those parts are listed under each family
  above.
- Solving these ten bodies is not ten new translations: four are already
  translated (see the plan's E2 census). Requalify the core register with
  the same κ, and the native differential, under UE-19 through LANES.md.

## 5. Observed status (one SDK job, `a3e2` at `bdbb88df`)

- `cargo test -q --locked -p uorust --test e2 -- --test-threads=1`: 4 failed,
  0 passed, 0 ignored. In every test the planted control (`e2ctl`) embedded
  as 1 of 1 evaluable. The family assertions then failed:
  - UE-33: 1 of 17 evaluable. Blocked by
    `aggregate_raw_ptr: a subrange ...` 16 and `... metadata ...` 16.
  - UE-34: 1 of 7. Blocked by `ptr_mask: an address bit ...` 6.
  - UE-35: 1 of 14. Blocked by `ptr_offset_from, ...` 13.
  - UE-36: 1 of 5. Blocked by `vtable_size, vtable_align: ...` 3, plus
    `intrinsic size_of_val` 1 and `intrinsic align_of_val` 1. The evaluator
    defines no `size_of_val`/`align_of_val` of an unsized `dyn` pointee,
    which is part of E2d's change.
- The CM-02 meta-gate test (`repo-conformance` `bdd`) passed with the four
  rows. `check-model --write` regenerated CONFORMANCE.md, which is committed.
- In that job, `lexlean verify` of the theorem modules was not observed:
  lexlean refused the unsorted entrypoints (LLC0101). The harness was fixed
  at `108e0381`.

### Second job, `a3e2v` at `108e0381` (20:24-20:29Z)

- `cargo test -p uorust --test e2`: the same 4 failures, for the same
  blocked constructs.
- `lexlean lock && lexlean verify` ran in each embedding. Every error was
  `LLV7002` (`rfl` failed). There was no parse, glossary or elaboration
  error, so no fixes to the theorem module's syntax were needed.

These theorems verify today:
- the control `e2ctl::offset_only`, in all four modules;
- `e2a::full`;
- `e2b::identity`;
- `e2c::element_places`;
- `e2c::unsigned_backward`.

These theorems fail today; each one is a control the writer must make
verify:
- UE-33: `e2a::` prefix, interior, empty_at_end, mutable_interior,
  different_element_width, overlong_metadata_only, huge_metadata_only,
  through_get_offset_len, overlong_read, beyond_view_read, metadata_kind.
- UE-34: `e2b::` known_alignment, interior_aligned_pointer,
  unknown_alignment.
- UE-35: `e2c::` signed_forward, signed_backward, unsigned_forward,
  zero_distance, one_past, element_and_byte_distance, nested_array,
  distinct_allocations, nonintegral_distance.
- UE-36: `e2d::` byte, not_a_vtable.

An `rfl` failure does not print the value the evaluator actually returned.

### I2 probe

Copies of the UE-33 and UE-35 embeddings were made, and in them the
statements for `e2a::interior`, `e2a::through_get_offset_len` and
`e2c::signed_forward` were rewritten to
`= Outcome.ub "a pointer offset outside its allocation"`. In those copies
these three theorems **verified**: they are absent from the probe runs'
errors, and every other failure stayed the same.

This confirms I2. On defined Rust, an `offset` or `arith_offset` of a
pointer cast from an array returns that UB:
- `arith_offset(p, 1)` in `e2a::interior`;
- core's `get_offset_len_noubcheck` doing `offset(p, 1)` in
  `e2a::through_get_offset_len`;
- `offset(p, 3)` in `e2c::signed_forward`.
