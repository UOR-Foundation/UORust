//! Evaluator controls for offsets of a pointer an array or slice pointer was
//! cast to (`UE-37`, a provisional ID pending owner allocation).
//!
//! `[T; N]::as_ptr`, `<[T]>::as_ptr` and core's `get_offset_len_noubcheck`
//! cast a pointer to an array or a slice to a pointer to its element type
//! (`PtrToPtr`) and then `offset` or `arith_offset` it. Rust defines such an
//! offset anywhere from element 0 to one past the array's end; only an
//! offset outside that range is undefined behavior, and `arith_offset`
//! (`wrapping_offset`) is never undefined behavior, only a pointer the
//! abstract machine may not dereference.
//!
//! The bodies are synthetic MIR dumps, written as rustc 1.97.1 prints
//! `ElaborateBoxDerefs.before` bodies of crate `core` (the form of the E2
//! controls on `wip/agent3-e2-controls`), embedded by `uorust::embed::embed`.
//! Each zero-argument wrapper states the outcome the evaluator must return:
//! the value the native build returns where Rust defines the program,
//! `Outcome.ub` only where Rust's contract makes the operation undefined,
//! and `Outcome.undefined` where the memory model does not place a defined
//! case. The test writes a theorem per wrapper beside the embedding and has
//! `lexlean lock && lexlean verify` decide every one of them.

use std::path::{Path, PathBuf};

/// The core declarations the bodies call, as `library/core/src/
/// intrinsics/mod.rs` declares them.
const INTRINSICS: &str = "#[rustc_intrinsic]
pub const unsafe fn aggregate_raw_ptr<P, D, M>(data: D, meta: M) -> P;
#[rustc_intrinsic]
pub const unsafe fn offset<Ptr, Delta>(dst: Ptr, offset: Delta) -> Ptr;
#[rustc_intrinsic]
pub const unsafe fn arith_offset<T>(dst: *const T, offset: isize) -> *const T;
";

/// The four elements every array control reads.
const ARRAY: &str = "_1 = [const 10_u32, const 20_u32, const 30_u32, const 40_u32];";
const RAW: &str = "_2 = &raw const _1;";
const CAST: &str = "_3 = copy _2 as *const u32 (PtrToPtr);";
/// The locals of a control that offsets the cast pointer once and reads.
const ONCE: &[&str] = &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const u32"];
/// The locals of a control that offsets it twice and reads.
const TWICE: &[&str] = &[
    "[u32; 4]",
    "*const [u32; 4]",
    "*const u32",
    "*const u32",
    "*const u32",
];
/// What an `offset` outside its allocation is: Rust's contract for it.
const OUTSIDE: &str = "a pointer offset outside its allocation";
/// What an `arith_offset` outside its allocation is: a pointer the memory
/// model does not place, never undefined behavior.
const WRAPPED: &str =
    "a wrapping offset outside its allocation, which the memory model does not place";
/// The E2a gap a subrange of a slice reaches (`UE-33`).
const SUBRANGE: &str = "intrinsic aggregate_raw_ptr: a subrange the memory model does not place";
/// An array pointer cast from an element other than element 0: a model
/// limit (review of #97).
const INTERIOR: &str =
    "an array pointer cast from an interior element, which the memory model does not place";
/// An element pointer cast to an array whose shape differs from the array
/// it is in (review of #97).
const SUBARRAY_VIEW: &str =
    "an array pointer cast to a shape other than its array's, which the memory model does not place";
/// A pointer cast between pointees of different known sizes (review of #97).
const SIZE_VIEW: &str =
    "a pointer cast to a pointee of another size, which the memory model does not place";
/// An offset whose pointee size the layout table does not hold.
const UNKNOWN_SIZE: &str =
    "an offset of a pointer whose pointee size the memory model does not hold";
/// The unit value a zero-sized read returns.
const UNIT: &str = "(ctor Mir::Value.unit)";

/// One synthetic body: its path in `core`, its parameters, its return
/// type, its other locals from `_{params + 1}`, its blocks, and, for a
/// wrapper of no parameters, the outcome the evaluator must give.
struct Case {
    path: &'static str,
    params: &'static [&'static str],
    ret: &'static str,
    locals: &'static [&'static str],
    blocks: &'static [&'static [&'static str]],
    outcome: Option<String>,
}

impl Case {
    /// The body as rustc prints it before `ElaborateBoxDerefs`.
    fn dump(&self) -> String {
        let params: Vec<String> = self
            .params
            .iter()
            .enumerate()
            .map(|(i, t)| format!("_{}: {t}", i + 1))
            .collect();
        let mut out = format!(
            "// MIR for `{}` before ElaborateBoxDerefs\n\nfn {}({}) -> {} {{\n    let mut _0: {};\n",
            self.path,
            self.path,
            params.join(", "),
            self.ret,
            self.ret
        );
        for (i, t) in self.locals.iter().enumerate() {
            out.push_str(&format!(
                "    let mut _{}: {t};\n",
                i + 1 + self.params.len()
            ));
        }
        for (b, lines) in self.blocks.iter().enumerate() {
            out.push_str(&format!("\n    bb{b}: {{\n"));
            for l in lines.iter() {
                out.push_str(&format!("        {l}\n"));
            }
            out.push_str("    }\n");
        }
        out.push_str("}\n");
        out
    }

    /// The dump's file name, as `scripts/mir/dump-lib.sh` keeps it.
    fn file(&self) -> String {
        format!(
            "core.{}.2-2-012.ElaborateBoxDerefs.before.mir",
            self.path.replace("::", "-")
        )
    }
}

/// `(ctor Mir::Value.int bits signed repr)`.
fn int(bits: u32, signed: bool, repr: u128) -> String {
    format!("(ctor Mir::Value.int {bits} {signed} {repr})")
}

fn u32_(n: u128) -> String {
    int(32, false, n)
}

fn usize_(n: u128) -> String {
    int(64, false, n)
}

fn tuple(items: &[String]) -> String {
    let mut out = "(nil Mir::Value)".to_string();
    for item in items.iter().rev() {
        out = format!("(cons {item} {out})");
    }
    format!("(ctor Mir::Value.tuple {out})")
}

fn returned(value: String) -> Option<String> {
    Some(format!("(ctor Mir::Outcome.returned {value})"))
}

/// Undefined behavior by Rust's own contract for the operation.
fn ub(cause: &str) -> Option<String> {
    Some(format!("(ctor Mir::Outcome.ub \"{cause}\")"))
}

/// A defined case the memory model does not place: never a claim of
/// undefined behavior.
fn undefined(cause: &str) -> Option<String> {
    Some(format!("(ctor Mir::Outcome.undefined \"{cause}\")"))
}

/// The controls: each defined offset returns what the native build
/// returns, each offset Rust makes undefined stays undefined behavior.
fn cases() -> Vec<Case> {
    vec![
        // The planted control: an offset of an element place, whose
        // outcome the evaluator already gives.
        Case {
            path: "offsets::of_an_element_place",
            params: &[],
            ret: "u32",
            locals: &["[u32; 2]", "usize", "*const u32", "*const u32"],
            blocks: &[
                &[
                    "_1 = [const 5_u32, const 6_u32];",
                    "_2 = const 0_usize;",
                    "_3 = &raw const _1[_2];",
                    "_4 = intrinsics::offset::<*const u32, usize>(copy _3, const 1_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_4);", "return;"],
            ],
            outcome: returned(u32_(6)),
        },
        // `arr.as_ptr().add(2)`: 30.
        Case {
            path: "offsets::forward",
            params: &[],
            ret: "u32",
            locals: ONCE,
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::offset::<*const u32, usize>(copy _3, const 2_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_4);", "return;"],
            ],
            outcome: returned(u32_(30)),
        },
        // `arr.as_ptr().wrapping_add(1)`: 20.
        Case {
            path: "offsets::wrapping_forward",
            params: &[],
            ret: "u32",
            locals: ONCE,
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::arith_offset::<u32>(copy _3, const 1_isize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_4);", "return;"],
            ],
            outcome: returned(u32_(20)),
        },
        // `p.add(3).offset(-2)`: 20.
        Case {
            path: "offsets::backward",
            params: &[],
            ret: "u32",
            locals: TWICE,
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::offset::<*const u32, usize>(copy _3, const 3_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = intrinsics::offset::<*const u32, isize>(copy _4, const -2_isize) -> [return: bb2, unwind unreachable];"],
                &["_0 = copy (*_5);", "return;"],
            ],
            outcome: returned(u32_(20)),
        },
        // Zero distance from an interior pointer: `p.wrapping_add(2).add(0)`, 30.
        Case {
            path: "offsets::zero_distance",
            params: &[],
            ret: "u32",
            locals: TWICE,
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::arith_offset::<u32>(copy _3, const 2_isize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = intrinsics::offset::<*const u32, usize>(copy _4, const 0_usize) -> [return: bb2, unwind unreachable];"],
                &["_0 = copy (*_5);", "return;"],
            ],
            outcome: returned(u32_(30)),
        },
        // One past the end is defined and not read: `p.add(4).offset(-1)`, 40.
        Case {
            path: "offsets::one_past",
            params: &[],
            ret: "u32",
            locals: TWICE,
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::offset::<*const u32, usize>(copy _3, const 4_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = intrinsics::offset::<*const u32, isize>(copy _4, const -1_isize) -> [return: bb2, unwind unreachable];"],
                &["_0 = copy (*_5);", "return;"],
            ],
            outcome: returned(u32_(40)),
        },
        // `p.wrapping_add(4).wrapping_sub(4)`: 10.
        Case {
            path: "offsets::wrapping_one_past",
            params: &[],
            ret: "u32",
            locals: TWICE,
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::arith_offset::<u32>(copy _3, const 4_isize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = intrinsics::arith_offset::<u32>(copy _4, const -4_isize) -> [return: bb2, unwind unreachable];"],
                &["_0 = copy (*_5);", "return;"],
            ],
            outcome: returned(u32_(10)),
        },
        // An element of a nested array, `[[1, 2], [3, 4]]` as `*const u32`
        // offset by 1: 2.
        Case {
            path: "offsets::nested",
            params: &[],
            ret: "u32",
            locals: &["[[u32; 2]; 2]", "[u32; 2]", "[u32; 2]", "*const [[u32; 2]; 2]", "*const u32", "*const u32"],
            blocks: &[
                &[
                    "_2 = [const 1_u32, const 2_u32];",
                    "_3 = [const 3_u32, const 4_u32];",
                    "_1 = [move _2, move _3];",
                    "_4 = &raw const _1;",
                    "_5 = copy _4 as *const u32 (PtrToPtr);",
                    "_6 = intrinsics::offset::<*const u32, usize>(copy _5, const 1_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_6);", "return;"],
            ],
            outcome: returned(u32_(2)),
        },
        // Across the rows of a nested array the offset is defined (4 in
        // the native build), but the memory model does not place it.
        Case {
            path: "offsets::nested_across_rows",
            params: &[],
            ret: "u32",
            locals: &["[[u32; 2]; 2]", "[u32; 2]", "[u32; 2]", "*const [[u32; 2]; 2]", "*const u32", "*const u32"],
            blocks: &[
                &[
                    "_2 = [const 1_u32, const 2_u32];",
                    "_3 = [const 3_u32, const 4_u32];",
                    "_1 = [move _2, move _3];",
                    "_4 = &raw const _1;",
                    "_5 = copy _4 as *const u32 (PtrToPtr);",
                    "_6 = intrinsics::offset::<*const u32, usize>(copy _5, const 3_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_6);", "return;"],
            ],
            outcome: undefined(
                "an offset past the end of an array inside its allocation, which the memory model does not place",
            ),
        },
        // Review controls: array -> element -> original array type is an
        // address-preserving round trip, not a pointer to a scalar.
        Case {
            path: "offsets::array_pointer_round_trip",
            params: &[],
            ret: "u32",
            locals: &[
                "[u32; 4]",
                "*const [u32; 4]",
                "*const u32",
                "*const [u32; 4]",
                "usize",
            ],
            blocks: &[&[
                ARRAY,
                RAW,
                CAST,
                "_4 = copy _3 as *const [u32; 4] (PtrToPtr);",
                "_5 = const 2_usize;",
                "_0 = copy (*_4)[_5];",
                "return;",
            ]],
            outcome: returned(u32_(30)),
        },
        // A nonzero element count has zero byte displacement for ().
        // The operation itself is defined even beyond the element count.
        Case {
            path: "offsets::zero_sized_offset",
            params: &[],
            ret: "u32",
            locals: &["[(); 1]", "usize", "*const ()", "*const ()"],
            blocks: &[
                &[
                    "_1 = [const (); 1];",
                    "_2 = const 0_usize;",
                    "_3 = &raw const _1[_2];",
                    "_4 = intrinsics::offset::<*const (), usize>(copy _3, const 2_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = const 7_u32;", "return;"],
            ],
            outcome: returned(u32_(7)),
        },
        // The pointer derives from the whole allocation. After selecting
        // the second row, moving back one scalar reaches the first row.
        // Like nested_across_rows, the bounded model may refuse this defined
        // case, but must not classify it as Rust UB.
        Case {
            path: "offsets::nested_backward_across_rows",
            params: &[],
            ret: "u32",
            locals: &[
                "[[u32; 2]; 2]",
                "[u32; 2]",
                "[u32; 2]",
                "*const [[u32; 2]; 2]",
                "*const [u32; 2]",
                "*const [u32; 2]",
                "*const u32",
                "*const u32",
            ],
            blocks: &[
                &[
                    "_2 = [const 1_u32, const 2_u32];",
                    "_3 = [const 3_u32, const 4_u32];",
                    "_1 = [move _2, move _3];",
                    "_4 = &raw const _1;",
                    "_5 = copy _4 as *const [u32; 2] (PtrToPtr);",
                    "_6 = intrinsics::offset::<*const [u32; 2], usize>(copy _5, const 1_usize) -> [return: bb1, unwind unreachable];",
                ],
                &[
                    "_7 = copy _6 as *const u32 (PtrToPtr);",
                    "_8 = intrinsics::offset::<*const u32, isize>(copy _7, const -1_isize) -> [return: bb2, unwind unreachable];",
                ],
                &["_0 = copy (*_8);", "return;"],
            ],
            outcome: undefined(
                "an offset before the start of an array inside its allocation, which the memory model does not place",
            ),
        },
        // A write through `arr.as_mut_ptr().add(2)`: [10, 20, 99, 40].
        Case {
            path: "offsets::mutable",
            params: &[],
            ret: "[u32; 4]",
            locals: &["[u32; 4]", "*mut [u32; 4]", "*mut u32", "*mut u32"],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = &raw mut _1;",
                    "_3 = copy _2 as *mut u32 (PtrToPtr);",
                    "_4 = intrinsics::offset::<*mut u32, usize>(copy _3, const 2_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["(*_4) = const 99_u32;", "_0 = copy _1;", "return;"],
            ],
            outcome: returned(tuple(&[u32_(10), u32_(20), u32_(99), u32_(40)])),
        },
        // The start of core's `get_offset_len_noubcheck`: the slice pointer
        // cast to its element and offset.
        Case {
            path: "offsets::element_at",
            params: &["*const [u32]", "usize"],
            ret: "*const u32",
            locals: &["*const u32"],
            blocks: &[
                &[
                    "_3 = copy _1 as *const u32 (PtrToPtr);",
                    "_0 = intrinsics::offset::<*const u32, usize>(copy _3, copy _2) -> [return: bb1, unwind unreachable];",
                ],
                &["return;"],
            ],
            outcome: None,
        },
        // Through it, of `&arr[..]`: 20.
        Case {
            path: "offsets::through_element_at",
            params: &[],
            ret: "u32",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const [u32]", "*const u32"],
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    "_3 = move _2 as *const [u32] (PointerCoercion(Unsize, Implicit));",
                    "_4 = offsets::element_at(copy _3, const 1_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_4);", "return;"],
            ],
            outcome: returned(u32_(20)),
        },
        // Core's `slice::index::get_offset_len_noubcheck`.
        Case {
            path: "offsets::get_offset_len_noubcheck",
            params: &["*const [u32]", "usize", "usize"],
            ret: "*const [u32]",
            locals: &["*const u32", "*const u32"],
            blocks: &[
                &[
                    "_4 = copy _1 as *const u32 (PtrToPtr);",
                    "_5 = intrinsics::offset::<*const u32, usize>(copy _4, copy _2) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, usize>(copy _5, copy _3) -> [return: bb2, unwind unreachable];"],
                &["return;"],
            ],
            outcome: None,
        },
        // The whole slice through it, of `slice::from_raw_parts(arr.as_ptr(),
        // 4)`: (4, 40).
        Case {
            path: "offsets::through_get_offset_len_whole",
            params: &[],
            ret: "(usize, u32)",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const [u32]", "*const [u32]", "usize", "usize", "u32"],
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, usize>(copy _3, const 4_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = offsets::get_offset_len_noubcheck(copy _4, const 0_usize, const 4_usize) -> [return: bb2, unwind unreachable];"],
                &[
                    "_6 = PtrMetadata(copy _5);",
                    "_7 = const 3_usize;",
                    "_8 = copy (*_5)[_7];",
                    "_0 = (move _6, move _8);",
                    "return;",
                ],
            ],
            outcome: returned(tuple(&[usize_(4), u32_(40)])),
        },
        // An interior subrange through it is defined, (2, 20, 30) natively;
        // its offset is placed, and the subrange is E2a's gap.
        Case {
            path: "offsets::through_get_offset_len_interior",
            params: &[],
            ret: "usize",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const [u32]", "*const [u32]"],
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, usize>(copy _3, const 4_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = offsets::get_offset_len_noubcheck(copy _4, const 1_usize, const 2_usize) -> [return: bb2, unwind unreachable];"],
                &["_0 = PtrMetadata(copy _5);", "return;"],
            ],
            outcome: undefined(SUBRANGE),
        },
        // Negative: an offset before element 0.
        Case {
            path: "offsets::before_start",
            params: &[],
            ret: "u32",
            locals: ONCE,
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::offset::<*const u32, isize>(copy _3, const -1_isize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = const 7_u32;", "return;"],
            ],
            outcome: ub(OUTSIDE),
        },
        // Negative: an offset beyond one past the end, never read.
        Case {
            path: "offsets::beyond_one_past",
            params: &[],
            ret: "u32",
            locals: ONCE,
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::offset::<*const u32, usize>(copy _3, const 5_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = const 7_u32;", "return;"],
            ],
            outcome: ub(OUTSIDE),
        },
        // Negative: back inside after going beyond one past is still the
        // first offset's undefined behavior.
        Case {
            path: "offsets::beyond_one_past_and_back",
            params: &[],
            ret: "u32",
            locals: TWICE,
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::offset::<*const u32, usize>(copy _3, const 6_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = intrinsics::offset::<*const u32, isize>(copy _4, const -3_isize) -> [return: bb2, unwind unreachable];"],
                &["_0 = copy (*_5);", "return;"],
            ],
            outcome: ub(OUTSIDE),
        },
        // Negative: one past the end is defined, its read is not.
        Case {
            path: "offsets::one_past_read",
            params: &[],
            ret: "u32",
            locals: ONCE,
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::offset::<*const u32, usize>(copy _3, const 4_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_4);", "return;"],
            ],
            outcome: ub("a read of a place that holds no value"),
        },
        // Negative: two past a scalar, whose allocation is the one value.
        Case {
            path: "offsets::two_past_a_scalar",
            params: &[],
            ret: "u32",
            locals: &["u32", "*const u32", "*const u32"],
            blocks: &[
                &[
                    "_1 = const 5_u32;",
                    "_2 = &raw const _1;",
                    "_3 = intrinsics::offset::<*const u32, usize>(copy _2, const 2_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = const 7_u32;", "return;"],
            ],
            outcome: ub(OUTSIDE),
        },
        // A wrapping offset before element 0 is defined but unplaced:
        // never undefined behavior.
        Case {
            path: "offsets::wrapping_before_start",
            params: &[],
            ret: "u32",
            locals: ONCE,
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::arith_offset::<u32>(copy _3, const -1_isize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = const 7_u32;", "return;"],
            ],
            outcome: undefined(WRAPPED),
        },
        // An array pointer cast from an interior element starts at that
        // element, a place the memory model does not hold: a model limit,
        // never undefined behavior.
        Case {
            path: "offsets::array_pointer_from_an_interior_element",
            params: &[],
            ret: "u32",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const u32", "*const [u32; 4]"],
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::offset::<*const u32, usize>(copy _3, const 1_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = copy _4 as *const [u32; 4] (PtrToPtr);", "_0 = const 7_u32;", "return;"],
            ],
            outcome: undefined(INTERIOR),
        },
        // Review of #97: an offset of a zero-sized element does not move
        // the pointer and is not bounded by the element count, so
        // `(&z[0] as *const ()).add(2)` on `z = [(); 1]` is defined and
        // reads `()`.
        Case {
            path: "offsets::zero_sized_forward",
            params: &[],
            ret: "()",
            locals: &["[(); 1]", "usize", "*const ()", "*const ()"],
            blocks: &[
                &[
                    "_1 = [const ()];",
                    "_2 = const 0_usize;",
                    "_3 = &raw const _1[_2];",
                    "_4 = intrinsics::offset::<*const (), usize>(copy _3, const 2_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_4);", "return;"],
            ],
            outcome: returned(UNIT.to_string()),
        },
        // Review of #97 (Codex, 6c869074): zero size is the pointee's, not
        // the first field's. In `t = ((), 123_u32)`, `&raw const t.1`
        // points to a `u32`, so `p.offset(-2)` leaves the allocation:
        // undefined behavior, never a kept pointer.
        Case {
            path: "offsets::heterogeneous_tuple_is_not_zero_sized",
            params: &[],
            ret: "u32",
            locals: &["((), u32)", "*const u32", "*const u32"],
            blocks: &[
                &[
                    "_1 = (const (), const 123_u32);",
                    "_2 = &raw const (_1.1: u32);",
                    "_3 = intrinsics::offset::<*const u32, isize>(copy _2, const -2_isize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_3);", "return;"],
            ],
            outcome: ub(OUTSIDE),
        },
        // Review of #97 (Codex, 5f5afefb): zero size is recursive. The
        // pointee `[(); 1]` of `&raw const z[0]` in `z = [[(); 1]; 1]` is
        // zero-sized, so `p.add(2)` is defined and keeps the address.
        Case {
            path: "offsets::composite_zero_sized_offset",
            params: &[],
            ret: "u32",
            locals: &["[[(); 1]; 1]", "[(); 1]", "usize", "*const [(); 1]", "*const [(); 1]"],
            blocks: &[
                &[
                    "_2 = [const ()];",
                    "_1 = [move _2];",
                    "_3 = const 0_usize;",
                    "_4 = &raw const _1[_3];",
                    "_5 = intrinsics::offset::<*const [(); 1], usize>(copy _4, const 2_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = const 7_u32;", "return;"],
            ],
            outcome: returned(u32_(7)),
        },
        // Review of #97 (Codex, 5f5afefb): an element pointer cast to an
        // array shorter than the one it is in is a subarray view. It must
        // never address the whole parent: a write through it would replace
        // all of `a`. The memory model does not place the view, so this is a
        // model limit, never undefined behavior.
        Case {
            path: "offsets::subarray_view_is_a_model_limit",
            params: &[],
            ret: "u32",
            locals: &["[u32; 4]", "usize", "*mut u32", "*mut [u32; 1]", "[u32; 1]", "usize"],
            blocks: &[&[
                ARRAY,
                "_2 = const 0_usize;",
                "_3 = &raw mut _1[_2];",
                "_4 = copy _3 as *mut [u32; 1] (PtrToPtr);",
                "_5 = [const 99_u32];",
                "(*_4) = move _5;",
                "_6 = const 1_usize;",
                "_0 = copy _1[_6];",
                "return;",
            ]],
            outcome: undefined(SUBARRAY_VIEW),
        },
        // Review of #97 (Codex, 3c932abf): an offset's step is the pointer
        // type's pointee, not the value in memory, which a cast does not
        // change. `(&raw const a[0]) as *const ()` over `[7_u32]` has a
        // zero-sized pointee, so `p.add(2)` is defined.
        Case {
            path: "offsets::cast_to_a_zero_sized_pointee",
            params: &[],
            ret: "u32",
            locals: &["[u32; 1]", "usize", "*const u32", "*const ()", "*const ()"],
            blocks: &[
                &[
                    "_1 = [const 7_u32];",
                    "_2 = const 0_usize;",
                    "_3 = &raw const _1[_2];",
                    "_4 = copy _3 as *const () (PtrToPtr);",
                    "_5 = intrinsics::offset::<*const (), usize>(copy _4, const 2_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = const 7_u32;", "return;"],
            ],
            outcome: returned(u32_(7)),
        },
        // And the converse: an element of `[(); 1]` cast to `*const u32`
        // steps four bytes, so `offset(-1)` leaves the allocation.
        Case {
            path: "offsets::cast_from_a_zero_sized_pointee",
            params: &[],
            ret: "u32",
            locals: &["[(); 1]", "usize", "*const ()", "*const u32", "*const u32"],
            blocks: &[
                &[
                    "_1 = [const ()];",
                    "_2 = const 0_usize;",
                    "_3 = &raw const _1[_2];",
                    "_4 = copy _3 as *const u32 (PtrToPtr);",
                    "_5 = intrinsics::offset::<*const u32, isize>(copy _4, const -1_isize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = const 7_u32;", "return;"],
            ],
            outcome: undefined(SIZE_VIEW),
        },
        // Review of #97 (Codex, 0044d750): a pointer cast between pointees
        // of different known sizes is a view the memory model does not place.
        // `(&raw const a[0]) as *const u8` over `[7_u32]` then `add(2)` is
        // defined natively; refused as a model limit, never undefined behavior.
        Case {
            path: "offsets::size_changing_view_is_a_model_limit",
            params: &[],
            ret: "u32",
            locals: &["[u32; 1]", "usize", "*const u32", "*const u8", "*const u8"],
            blocks: &[
                &[
                    "_1 = [const 7_u32];",
                    "_2 = const 0_usize;",
                    "_3 = &raw const _1[_2];",
                    "_4 = copy _3 as *const u8 (PtrToPtr);",
                    "_5 = intrinsics::offset::<*const u8, usize>(copy _4, const 2_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = const 7_u32;", "return;"],
            ],
            outcome: undefined(SIZE_VIEW),
        },
        // And an offset whose pointee size the layout table does not hold is
        // refused before the pointer moves, never claimed defined or UB.
        Case {
            path: "offsets::unknown_size_offset_is_a_model_limit",
            params: &[],
            ret: "u32",
            locals: &["[u32; 2]", "usize", "*const u32", "*const Opaque", "*const Opaque"],
            blocks: &[
                &[
                    "_1 = [const 5_u32, const 6_u32];",
                    "_2 = const 0_usize;",
                    "_3 = &raw const _1[_2];",
                    "_4 = copy _3 as *const Opaque (PtrToPtr);",
                    "_5 = intrinsics::offset::<*const Opaque, usize>(copy _4, const 1_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = const 7_u32;", "return;"],
            ],
            outcome: undefined(UNKNOWN_SIZE),
        },
        // And backward from element 0: `p.offset(-1)` keeps the address.
        Case {
            path: "offsets::zero_sized_backward",
            params: &[],
            ret: "()",
            locals: &["[(); 1]", "usize", "*const ()", "*const ()"],
            blocks: &[
                &[
                    "_1 = [const ()];",
                    "_2 = const 0_usize;",
                    "_3 = &raw const _1[_2];",
                    "_4 = intrinsics::offset::<*const (), isize>(copy _3, const -1_isize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_4);", "return;"],
            ],
            outcome: returned(UNIT.to_string()),
        },
    ]
}

/// Where the fixture and the embedding are kept.
fn work() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("offset-controls")
}

/// The fixture tree: the declarations, the target and each body's dump
/// under its module.
fn write_fixture(dir: &Path, cases: &[Case]) {
    let _ = std::fs::remove_dir_all(dir);
    let src = dir.join("library/core/src");
    std::fs::create_dir_all(src.join("intrinsics")).expect("the library");
    std::fs::write(src.join("intrinsics/mod.rs"), INTRINSICS).expect("the intrinsics");
    let mir = dir.join("mir");
    std::fs::create_dir_all(&mir).expect("the dumps");
    std::fs::write(
        mir.join("target.toml"),
        "triple = \"x86_64-unknown-linux-gnu\"\npointer_width = 64\ndata_layout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n",
    )
    .expect("the target");
    for case in cases {
        let module = case.path.split("::").next().expect("a module");
        std::fs::create_dir_all(mir.join(module)).expect("the module");
        std::fs::write(mir.join(module).join(case.file()), case.dump()).expect("the dump");
    }
}

/// The module of theorems: each wrapper's outcome when the evaluator runs
/// its embedded body, against a program of every body embedded.
fn theorems(out: &Path, cases: &[Case]) -> String {
    let mut terms = Vec::new();
    let mut parts: Vec<PathBuf> = std::fs::read_dir(out.join("src/CoreMir"))
        .expect("the bodies")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    parts.sort();
    for part in parts {
        let text = std::fs::read_to_string(&part).expect("a part");
        for decl in text.split("definition{\n").skip(1) {
            let at = decl.find("  body: ").expect("a body") + "  body: ".len();
            let end = decl.rfind("\n}").expect("its end");
            terms.push(decl[at..end].to_string());
        }
    }
    let mut decls = Vec::new();
    let mut bodies = "(nil Mir::Body)".to_string();
    for (i, term) in terms.iter().enumerate().rev() {
        decls.push(format!(
            "definition{{\n  name: cOffsetBody{i},\n  parameters: [],\n  result: Mir::Body,\n  body: {term}\n}}"
        ));
        bodies = format!("(cons (cOffsetBody{i}) {bodies})");
    }
    decls.reverse();
    decls.push(format!(
        "definition{{\n  name: pOffsetControls,\n  parameters: [],\n  result: Mir::Program,\n  body: (record Mir::Program {{bodies := {bodies}, dictionary := (nil Mir::Binding), ubChecks := false, contractChecks := false, overflowChecks := false, pointerWidth := 64, bigEndian := false, globals := 0}})\n}}"
    ));
    for case in cases {
        let Some(outcome) = &case.outcome else {
            continue;
        };
        decls.push(format!(
            "theorem{{\n  name: t{},\n  parameters: [],\n  statement: ((Mir::evaluate 1000 (pOffsetControls) \"{}\" (nil Mir::Value)) = {outcome}),\n  proof: reflexivity{{}}\n}}",
            theorem_name(case.path),
            case.path
        ));
    }
    format!(
        "\\begin{{lexlean}}{{OffsetControls}}\n\\useglossary{{lexlean.std.bool@1.2.0}}\n\\useglossary{{lexlean.std.nat@1.2.0}}\n\\useglossary{{uorust.mir@1.0.0}}\n\\importmodule{{Mir}}\n\\importmodule{{Prelude}}\n\\title{{Embedded MIR checks}}\n\\begin{{semanticmodule}}\n{}\n\\end{{semanticmodule}}\n\\end{{lexlean}}\n",
        decls.join("\n\n")
    )
}

/// A wrapper's theorem name: its path's words, capitalized.
fn theorem_name(path: &str) -> String {
    path.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut cs = w.chars();
            cs.next()
                .map(|c| c.to_ascii_uppercase().to_string() + cs.as_str())
                .unwrap_or_default()
        })
        .collect()
}

/// Add the theorems' module to the project's entrypoints, which lexlean
/// requires unique and sorted (LLC0101).
fn add_entrypoint(out: &Path, module: &str) {
    let config = std::fs::read_to_string(out.join("lexlean.toml")).expect("the project");
    let config: String = config
        .lines()
        .map(|line| match line.strip_prefix("entrypoints = [") {
            Some(rest) => {
                let mut entries: Vec<String> = rest
                    .trim_end_matches(']')
                    .split(", ")
                    .map(str::to_string)
                    .collect();
                entries.push(format!("\"{module}\""));
                entries.sort();
                entries.dedup();
                format!("entrypoints = [{}]\n", entries.join(", "))
            }
            None => format!("{line}\n"),
        })
        .collect();
    std::fs::write(out.join("lexlean.toml"), config).expect("the project with its theorems");
}

/// UE-37: an `offset` or `arith_offset` of a pointer an array or slice
/// pointer was cast to counts that array's elements from element 0: every
/// defined offset, one past the end included, returns the native build's
/// value; an `offset` before element 0 or beyond one past the end is
/// undefined behavior, as is a read one past the end; an `arith_offset`
/// outside the array is a model limit, never undefined behavior. Every
/// theorem is decided by `lexlean verify`.
#[test]
fn array_element_offsets_count_from_element_zero_ue_37() {
    let dir = work();
    let cases = cases();
    write_fixture(&dir, &cases);
    let out = dir.join("embed");
    let census = uorust::embed::embed(
        "core",
        &dir.join("library"),
        &dir.join("mir"),
        &out,
        &[],
        &uorust::embed::Outputs::default(),
    )
    .expect("the embedding");
    assert_eq!(census.bodies, cases.len(), "every body is embedded");
    // Only the bodies that build a slice by `aggregate_raw_ptr` are
    // blocked, by E2a's gaps (UE-33); no offset blocks a body.
    for blocked in census.blocked.keys() {
        assert!(
            blocked.starts_with("intrinsic aggregate_raw_ptr: "),
            "{blocked} blocks a body: {:?}",
            census.blocked
        );
    }
    std::fs::write(
        out.join("src/OffsetControls.lex.tex"),
        theorems(&out, &cases),
    )
    .expect("the theorems");
    add_entrypoint(&out, "src/OffsetControls.lex.tex");
    let refused = uorust::certify::verify_project(&out).expect("lexlean runs");
    assert!(
        refused.is_none(),
        "a control's theorem does not hold (decide again with `lexlean lock && lexlean verify` in {}): {}",
        out.display(),
        refused.unwrap_or_default()
    );
}
