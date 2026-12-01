//! Evaluator controls for the raw-pointer families E2a..E2d (`UE-33` ..
//! `UE-36`, provisional IDs pending owner allocation).
//!
//! Each family is driven through the path the core census uses: synthetic
//! MIR dumps, written as rustc 1.97.1 prints `ElaborateBoxDerefs.before`
//! bodies of crate `core`, are embedded by `uorust::embed::embed`, and the
//! census must count every body evaluable. The bodies are of two kinds:
//!
//! * core-shaped bodies, one per shape of the ten core bodies the core
//!   register records as blocked (`crates/uorust/core/ptr.toml`,
//!   `crates/uorust/core/slice.toml`), at `T = u32` as the register
//!   instantiates them;
//! * zero-argument wrappers of the natively qualified reference cases
//!   (`docs/plans/fixtures/e2{a,b,c,d}-*.rs` on the plan branch), with the
//!   value the native build returned, and evaluator-only negative controls
//!   with the outcome class the model gives them (UB only where Rust's own
//!   contract makes the operation undefined; a model limit is
//!   `Outcome.undefined`, never UB).
//!
//! Each test also writes, beside the embedding, the module
//! `src/E2Controls.lex.tex`: a theorem per wrapper that the evaluator, run
//! on the embedded body, returns that outcome, which `lexlean lock &&
//! lexlean verify` in the embedding's directory decides. The census
//! assertion is the gate here; the theorems are the semantic controls the
//! designated evaluator writer must make verify.

use std::path::{Path, PathBuf};

/// The core declarations the bodies call, as `library/core/src/
/// intrinsics/mod.rs` declares them: `#[rustc_intrinsic]` without a body,
/// so that a call prints as core's own bodies print it.
const INTRINSICS: &str = "#[rustc_intrinsic]
pub const unsafe fn aggregate_raw_ptr<P, D, M>(data: D, meta: M) -> P;
#[rustc_intrinsic]
pub const unsafe fn offset<Ptr, Delta>(dst: Ptr, offset: Delta) -> Ptr;
#[rustc_intrinsic]
pub const unsafe fn arith_offset<T>(dst: *const T, offset: isize) -> *const T;
#[rustc_intrinsic]
pub fn ptr_mask<T>(ptr: *const T, mask: usize) -> *const T;
#[rustc_intrinsic]
pub const unsafe fn ptr_offset_from<T>(ptr: *const T, base: *const T) -> isize;
#[rustc_intrinsic]
pub const unsafe fn ptr_offset_from_unsigned<T>(ptr: *const T, base: *const T) -> usize;
#[rustc_intrinsic]
pub unsafe fn vtable_size(ptr: *const ()) -> usize;
#[rustc_intrinsic]
pub unsafe fn vtable_align(ptr: *const ()) -> usize;
#[rustc_intrinsic]
pub const unsafe fn size_of_val<T: ?Sized>(ptr: *const T) -> usize;
#[rustc_intrinsic]
pub const unsafe fn align_of_val<T: ?Sized>(ptr: *const T) -> usize;
";

/// The trait E2d's wrappers coerce to, as the reference fixture declares it.
const SAMPLE: &str = "pub trait Sample {
    fn marker(&self) -> u8;
}

impl Sample for u8 {
    fn marker(&self) -> u8 {
        *self
    }
}
";

/// The causes the evaluator answers a valid call with where its memory
/// model does not place the case (`Outcome.undefined "intrinsic ..: .."`
/// in `Mir.lex.tex`), by family: what blocks the ten core bodies today.
const GAPS: [&[&str]; 4] = [
    &[
        "intrinsic aggregate_raw_ptr: a subrange the memory model does not place",
        "intrinsic aggregate_raw_ptr: metadata the memory model does not place",
    ],
    &["intrinsic ptr_mask: an address bit of a pointer the memory model places by its place"],
    &["intrinsic ptr_offset_from, ptr_offset_from_unsigned: pointers the memory model does not place in one array"],
    &["intrinsic vtable_size, vtable_align: a vtable the memory model does not build"],
];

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

/// `usize` and `isize` at the 64-bit target the dumps are built for.
fn usize_(n: u128) -> String {
    int(64, false, n)
}

fn isize_(n: i128) -> String {
    int(64, true, (n as u128) & u128::from(u64::MAX))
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

/// A refusal of the model: never a claim of undefined behavior.
fn undefined(cause: &str) -> Option<String> {
    Some(format!("(ctor Mir::Outcome.undefined \"{cause}\")"))
}

/// A body that only offsets an element pointer, whose every construct the
/// evaluator defines: the planted control that the harness counts an
/// evaluable body as evaluable, and whose theorem verifies today.
fn control() -> Vec<Case> {
    vec![Case {
        path: "e2ctl::offset_only",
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
        outcome: returned(int(32, false, 6)),
    }]
}

/// E2a: `aggregate_raw_ptr` of a thin pointer and a length, `PtrMetadata`
/// and element reads through the slice pointer it builds.
fn e2a() -> Vec<Case> {
    const ARRAY: &str = "_1 = [const 11_u32, const 22_u32, const 33_u32, const 44_u32];";
    vec![
        // `ptr::metadata::from_raw_parts` and `from_raw_parts_mut`.
        Case {
            path: "e2a::from_raw_parts",
            params: &["*const u32", "usize"],
            ret: "*const [u32]",
            locals: &["*const u32", "usize"],
            blocks: &[
                &[
                    "_3 = copy _1;",
                    "_4 = copy _2;",
                    "_0 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, usize>(move _3, move _4) -> [return: bb1, unwind unreachable];",
                ],
                &["return;"],
            ],
            outcome: None,
        },
        Case {
            path: "e2a::from_raw_parts_mut",
            params: &["*mut u32", "usize"],
            ret: "*mut [u32]",
            locals: &["*mut u32", "usize"],
            blocks: &[
                &[
                    "_3 = copy _1;",
                    "_4 = copy _2;",
                    "_0 = intrinsics::aggregate_raw_ptr::<*mut [u32], *mut u32, usize>(move _3, move _4) -> [return: bb1, unwind unreachable];",
                ],
                &["return;"],
            ],
            outcome: None,
        },
        // `slice::index::get_offset_len_noubcheck` and its `_mut`.
        Case {
            path: "e2a::get_offset_len_noubcheck",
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
        Case {
            path: "e2a::get_offset_len_mut_noubcheck",
            params: &["*mut [u32]", "usize", "usize"],
            ret: "*mut [u32]",
            locals: &["*mut u32", "*mut u32"],
            blocks: &[
                &[
                    "_4 = copy _1 as *mut u32 (PtrToPtr);",
                    "_5 = intrinsics::offset::<*mut u32, usize>(copy _4, copy _2) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = intrinsics::aggregate_raw_ptr::<*mut [u32], *mut u32, usize>(copy _5, copy _3) -> [return: bb2, unwind unreachable];"],
                &["return;"],
            ],
            outcome: None,
        },
        // full: (4, 44), the whole array, which the evaluator places today.
        Case {
            path: "e2a::full",
            params: &[],
            ret: "(usize, u32)",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const [u32]", "usize", "usize", "u32"],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const u32 (PtrToPtr);",
                    "_4 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, usize>(copy _3, const 4_usize) -> [return: bb1, unwind unreachable];",
                ],
                &[
                    "_5 = PtrMetadata(copy _4);",
                    "_6 = const 3_usize;",
                    "_7 = copy (*_4)[_6];",
                    "_0 = (move _5, move _7);",
                    "return;",
                ],
            ],
            outcome: returned(tuple(&[usize_(4), int(32, false, 44)])),
        },
        // prefix: (2, 22).
        Case {
            path: "e2a::prefix",
            params: &[],
            ret: "(usize, u32)",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const [u32]", "usize", "usize", "u32"],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const u32 (PtrToPtr);",
                    "_4 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, usize>(copy _3, const 2_usize) -> [return: bb1, unwind unreachable];",
                ],
                &[
                    "_5 = PtrMetadata(copy _4);",
                    "_6 = const 1_usize;",
                    "_7 = copy (*_4)[_6];",
                    "_0 = (move _5, move _7);",
                    "return;",
                ],
            ],
            outcome: returned(tuple(&[usize_(2), int(32, false, 22)])),
        },
        // interior: (2, 22, 33), from `wrapping_add(1)`.
        Case {
            path: "e2a::interior",
            params: &[],
            ret: "(usize, u32, u32)",
            locals: &[
                "[u32; 4]", "*const [u32; 4]", "*const u32", "*const u32", "*const [u32]", "usize",
                "usize", "u32", "usize", "u32",
            ],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const u32 (PtrToPtr);",
                    "_4 = intrinsics::arith_offset::<u32>(copy _3, const 1_isize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, usize>(copy _4, const 2_usize) -> [return: bb2, unwind unreachable];"],
                &[
                    "_6 = PtrMetadata(copy _5);",
                    "_7 = const 0_usize;",
                    "_8 = copy (*_5)[_7];",
                    "_9 = const 1_usize;",
                    "_10 = copy (*_5)[_9];",
                    "_0 = (move _6, move _8, move _10);",
                    "return;",
                ],
            ],
            outcome: returned(tuple(&[usize_(2), int(32, false, 22), int(32, false, 33)])),
        },
        // empty_at_end: an empty view at the one-past pointer, length 0.
        Case {
            path: "e2a::empty_at_end",
            params: &[],
            ret: "usize",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const u32", "*const [u32]"],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const u32 (PtrToPtr);",
                    "_4 = intrinsics::arith_offset::<u32>(copy _3, const 4_isize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, usize>(copy _4, const 0_usize) -> [return: bb2, unwind unreachable];"],
                &["_0 = PtrMetadata(copy _5);", "return;"],
            ],
            outcome: returned(usize_(0)),
        },
        // mutable_interior: (2, [11, 91, 92, 44]), written through the view.
        Case {
            path: "e2a::mutable_interior",
            params: &[],
            ret: "(usize, [u32; 4])",
            locals: &[
                "[u32; 4]", "*mut [u32; 4]", "*mut u32", "*const u32", "*const u32", "*mut u32",
                "*mut [u32]", "usize", "usize", "usize", "[u32; 4]",
            ],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = &raw mut _1;",
                    "_3 = copy _2 as *mut u32 (PtrToPtr);",
                    "_4 = copy _3 as *const u32 (PtrToPtr);",
                    "_5 = intrinsics::arith_offset::<u32>(copy _4, const 1_isize) -> [return: bb1, unwind unreachable];",
                ],
                &[
                    "_6 = copy _5 as *mut u32 (PtrToPtr);",
                    "_7 = intrinsics::aggregate_raw_ptr::<*mut [u32], *mut u32, usize>(copy _6, const 2_usize) -> [return: bb2, unwind unreachable];",
                ],
                &[
                    "_8 = PtrMetadata(copy _7);",
                    "_9 = const 0_usize;",
                    "(*_7)[_9] = const 91_u32;",
                    "_10 = const 1_usize;",
                    "(*_7)[_10] = const 92_u32;",
                    "_11 = copy _1;",
                    "_0 = (move _8, move _11);",
                    "return;",
                ],
            ],
            outcome: returned(tuple(&[
                usize_(2),
                tuple(&[
                    int(32, false, 11),
                    int(32, false, 91),
                    int(32, false, 92),
                    int(32, false, 44),
                ]),
            ])),
        },
        // different_element_width: (1, 303), a count of u16, not of bytes.
        Case {
            path: "e2a::different_element_width",
            params: &[],
            ret: "(usize, u16)",
            locals: &["[u16; 4]", "*const [u16; 4]", "*const u16", "*const u16", "*const [u16]", "usize", "usize", "u16"],
            blocks: &[
                &[
                    "_1 = [const 101_u16, const 202_u16, const 303_u16, const 404_u16];",
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const u16 (PtrToPtr);",
                    "_4 = intrinsics::arith_offset::<u16>(copy _3, const 2_isize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = intrinsics::aggregate_raw_ptr::<*const [u16], *const u16, usize>(copy _4, const 1_usize) -> [return: bb2, unwind unreachable];"],
                &[
                    "_6 = PtrMetadata(copy _5);",
                    "_7 = const 0_usize;",
                    "_8 = copy (*_5)[_7];",
                    "_0 = (move _6, move _8);",
                    "return;",
                ],
            ],
            outcome: returned(tuple(&[usize_(1), int(16, false, 303)])),
        },
        // overlong_metadata_only: 5 over a four-element array, no access.
        Case {
            path: "e2a::overlong_metadata_only",
            params: &[],
            ret: "usize",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const [u32]"],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const u32 (PtrToPtr);",
                    "_4 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, usize>(copy _3, const 5_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = PtrMetadata(copy _4);", "return;"],
            ],
            outcome: returned(usize_(5)),
        },
        // huge_metadata_only: usize::MAX, no arithmetic and no access.
        Case {
            path: "e2a::huge_metadata_only",
            params: &[],
            ret: "usize",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const [u32]"],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const u32 (PtrToPtr);",
                    "_4 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, usize>(copy _3, const 18446744073709551615_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = PtrMetadata(copy _4);", "return;"],
            ],
            outcome: returned(usize_(u128::from(u64::MAX))),
        },
        // A subrange taken through core's own body: (2, 22, 33).
        Case {
            path: "e2a::through_get_offset_len",
            params: &[],
            ret: "(usize, u32, u32)",
            locals: &[
                "[u32; 4]", "*const [u32; 4]", "*const u32", "*const [u32]", "*const [u32]", "usize",
                "usize", "u32", "usize", "u32",
            ],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const u32 (PtrToPtr);",
                    "_4 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, usize>(copy _3, const 4_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = e2a::get_offset_len_noubcheck(copy _4, const 1_usize, const 2_usize) -> [return: bb2, unwind unreachable];"],
                &[
                    "_6 = PtrMetadata(copy _5);",
                    "_7 = const 0_usize;",
                    "_8 = copy (*_5)[_7];",
                    "_9 = const 1_usize;",
                    "_10 = copy (*_5)[_9];",
                    "_0 = (move _6, move _8, move _10);",
                    "return;",
                ],
            ],
            outcome: returned(tuple(&[usize_(2), int(32, false, 22), int(32, false, 33)])),
        },
        // Negative: a read past the allocation through an overlong view.
        Case {
            path: "e2a::overlong_read",
            params: &[],
            ret: "u32",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const [u32]", "usize"],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const u32 (PtrToPtr);",
                    "_4 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, usize>(copy _3, const 5_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = const 4_usize;", "_0 = copy (*_4)[_5];", "return;"],
            ],
            outcome: ub("a read of a place that holds no value"),
        },
        // Negative: a read inside the allocation but past the view.
        Case {
            path: "e2a::beyond_view_read",
            params: &[],
            ret: "u32",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const [u32]", "usize"],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const u32 (PtrToPtr);",
                    "_4 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, usize>(copy _3, const 2_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = const 2_usize;", "_0 = copy (*_4)[_5];", "return;"],
            ],
            outcome: ub("a read of a place that holds no value"),
        },
        // Negative: metadata of another kind than the pointee's (a slice's
        // is a length).
        Case {
            path: "e2a::metadata_kind",
            params: &[],
            ret: "usize",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const [u32]"],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const u32 (PtrToPtr);",
                    "_4 = intrinsics::aggregate_raw_ptr::<*const [u32], *const u32, bool>(copy _3, const true) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = PtrMetadata(copy _4);", "return;"],
            ],
            outcome: ub("an aggregate_raw_ptr whose metadata is not its pointee's kind"),
        },
    ]
}

/// E2b: `ptr_mask` of a placed pointer.
fn e2b() -> Vec<Case> {
    vec![
        // `ptr::const_ptr::<impl *const T>::mask` and `mut_ptr`'s.
        Case {
            path: "e2b::mask",
            params: &["*const u32", "usize"],
            ret: "*const u32",
            locals: &[],
            blocks: &[
                &["_0 = intrinsics::ptr_mask::<u32>(copy _1, copy _2) -> [return: bb1, unwind unreachable];"],
                &["return;"],
            ],
            outcome: None,
        },
        Case {
            path: "e2b::mask_mut",
            params: &["*mut u32", "usize"],
            ret: "*mut u32",
            locals: &["*const u32", "*const u32"],
            blocks: &[
                &[
                    "_3 = copy _1 as *const u32 (PtrToPtr);",
                    "_4 = intrinsics::ptr_mask::<u32>(copy _3, copy _2) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy _4 as *mut u32 (PtrToPtr);", "return;"],
            ],
            outcome: None,
        },
        // identity: the all-ones mask keeps the pointer, 41.
        Case {
            path: "e2b::identity",
            params: &[],
            ret: "u32",
            locals: &["u32", "*const u32", "*const u32"],
            blocks: &[
                &[
                    "_1 = const 41_u32;",
                    "_2 = &raw const _1;",
                    "_3 = intrinsics::ptr_mask::<u32>(copy _2, const 18446744073709551615_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_3);", "return;"],
            ],
            outcome: returned(int(32, false, 41)),
        },
        // known_alignment: `u32`'s alignment fixes the two low bits.
        Case {
            path: "e2b::known_alignment",
            params: &[],
            ret: "u32",
            locals: &["u32", "*const u32", "*const u32"],
            blocks: &[
                &[
                    "_1 = const 41_u32;",
                    "_2 = &raw const _1;",
                    "_3 = intrinsics::ptr_mask::<u32>(copy _2, const 18446744073709551612_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_3);", "return;"],
            ],
            outcome: returned(int(32, false, 41)),
        },
        // interior_aligned_pointer: an aligned element keeps its place, 22.
        Case {
            path: "e2b::interior_aligned_pointer",
            params: &[],
            ret: "u32",
            locals: &["[u32; 2]", "usize", "*const u32", "*const u32"],
            blocks: &[
                &[
                    "_1 = [const 11_u32, const 22_u32];",
                    "_2 = const 1_usize;",
                    "_3 = &raw const _1[_2];",
                    "_4 = intrinsics::ptr_mask::<u32>(copy _3, const 18446744073709551612_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_4);", "return;"],
            ],
            outcome: returned(int(32, false, 22)),
        },
        // Negative: bits the pointee's alignment does not fix depend on an
        // address the abstract machine chooses; refused, never UB.
        Case {
            path: "e2b::unknown_alignment",
            params: &[],
            ret: "u8",
            locals: &["[u8; 2]", "usize", "*const u8", "*const u8"],
            blocks: &[
                &[
                    "_1 = [const 11_u8, const 22_u8];",
                    "_2 = const 1_usize;",
                    "_3 = &raw const _1[_2];",
                    "_4 = intrinsics::ptr_mask::<u8>(copy _3, const 18446744073709551600_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = copy (*_4);", "return;"],
            ],
            outcome: undefined("ptr_mask: an address bit its pointee's alignment does not fix"),
        },
    ]
}

/// E2c: `ptr_offset_from` and `ptr_offset_from_unsigned` of pointers into
/// one allocation.
fn e2c() -> Vec<Case> {
    const ARRAY: &str = "_1 = [const 10_u32, const 20_u32, const 30_u32, const 40_u32];";
    const RAW: &str = "_2 = &raw const _1;";
    const CAST: &str = "_3 = copy _2 as *const u32 (PtrToPtr);";
    vec![
        // `ptr::const_ptr::<impl *const T>::offset_from` and `_unsigned`.
        Case {
            path: "e2c::offset_from",
            params: &["*const u32", "*const u32"],
            ret: "isize",
            locals: &[],
            blocks: &[
                &["_0 = intrinsics::ptr_offset_from::<u32>(copy _1, copy _2) -> [return: bb1, unwind unreachable];"],
                &["return;"],
            ],
            outcome: None,
        },
        Case {
            path: "e2c::offset_from_unsigned",
            params: &["*const u32", "*const u32"],
            ret: "usize",
            locals: &[],
            blocks: &[
                &["_0 = intrinsics::ptr_offset_from_unsigned::<u32>(copy _1, copy _2) -> [return: bb1, unwind unreachable];"],
                &["return;"],
            ],
            outcome: None,
        },
        // signed_forward: 3.
        Case {
            path: "e2c::signed_forward",
            params: &[],
            ret: "isize",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const u32"],
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::offset::<*const u32, usize>(copy _3, const 3_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = intrinsics::ptr_offset_from::<u32>(copy _4, copy _3) -> [return: bb2, unwind unreachable];"],
                &["return;"],
            ],
            outcome: returned(isize_(3)),
        },
        // signed_backward: -3.
        Case {
            path: "e2c::signed_backward",
            params: &[],
            ret: "isize",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const u32"],
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::offset::<*const u32, usize>(copy _3, const 3_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = intrinsics::ptr_offset_from::<u32>(copy _3, copy _4) -> [return: bb2, unwind unreachable];"],
                &["return;"],
            ],
            outcome: returned(isize_(-3)),
        },
        // unsigned_forward: 3.
        Case {
            path: "e2c::unsigned_forward",
            params: &[],
            ret: "usize",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const u32"],
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::offset::<*const u32, usize>(copy _3, const 3_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_0 = intrinsics::ptr_offset_from_unsigned::<u32>(copy _4, copy _3) -> [return: bb2, unwind unreachable];"],
                &["return;"],
            ],
            outcome: returned(usize_(3)),
        },
        // zero_distance: (0, 0) of one interior pointer.
        Case {
            path: "e2c::zero_distance",
            params: &[],
            ret: "(isize, usize)",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const u32", "isize", "usize"],
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::arith_offset::<u32>(copy _3, const 2_isize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = intrinsics::ptr_offset_from::<u32>(copy _4, copy _4) -> [return: bb2, unwind unreachable];"],
                &["_6 = intrinsics::ptr_offset_from_unsigned::<u32>(copy _4, copy _4) -> [return: bb3, unwind unreachable];"],
                &["_0 = (move _5, move _6);", "return;"],
            ],
            outcome: returned(tuple(&[isize_(0), usize_(0)])),
        },
        // one_past: (4, -4, 4).
        Case {
            path: "e2c::one_past",
            params: &[],
            ret: "(isize, isize, usize)",
            locals: &["[u32; 4]", "*const [u32; 4]", "*const u32", "*const u32", "isize", "isize", "usize"],
            blocks: &[
                &[
                    ARRAY,
                    RAW,
                    CAST,
                    "_4 = intrinsics::offset::<*const u32, usize>(copy _3, const 4_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = intrinsics::ptr_offset_from::<u32>(copy _4, copy _3) -> [return: bb2, unwind unreachable];"],
                &["_6 = intrinsics::ptr_offset_from::<u32>(copy _3, copy _4) -> [return: bb3, unwind unreachable];"],
                &["_7 = intrinsics::ptr_offset_from_unsigned::<u32>(copy _4, copy _3) -> [return: bb4, unwind unreachable];"],
                &["_0 = (move _5, move _6, move _7);", "return;"],
            ],
            outcome: returned(tuple(&[isize_(4), isize_(-4), usize_(4)])),
        },
        // element_and_byte_distance: (3, 6), `u16`'s count and its bytes.
        Case {
            path: "e2c::element_and_byte_distance",
            params: &[],
            ret: "(isize, isize)",
            locals: &[
                "[u16; 4]", "*const [u16; 4]", "*const u16", "*const u16", "isize", "*const u8",
                "*const u8", "isize",
            ],
            blocks: &[
                &[
                    "_1 = [const 10_u16, const 20_u16, const 30_u16, const 40_u16];",
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const u16 (PtrToPtr);",
                    "_4 = intrinsics::offset::<*const u16, usize>(copy _3, const 3_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_5 = intrinsics::ptr_offset_from::<u16>(copy _4, copy _3) -> [return: bb2, unwind unreachable];"],
                &[
                    "_6 = copy _4 as *const u8 (PtrToPtr);",
                    "_7 = copy _3 as *const u8 (PtrToPtr);",
                    "_8 = intrinsics::ptr_offset_from::<u8>(copy _6, copy _7) -> [return: bb3, unwind unreachable];",
                ],
                &["_0 = (move _5, move _8);", "return;"],
            ],
            outcome: returned(tuple(&[isize_(3), isize_(6)])),
        },
        // nested_array: (1, 2), in the outer array and in an inner one.
        Case {
            path: "e2c::nested_array",
            params: &[],
            ret: "(isize, isize)",
            locals: &[
                "[[u32; 3]; 2]", "[u32; 3]", "[u32; 3]", "*const [[u32; 3]; 2]", "*const [u32; 3]",
                "*const [u32; 3]", "isize", "usize", "*const [u32; 3]", "*const u32", "*const u32",
                "isize",
            ],
            blocks: &[
                &[
                    "_2 = [const 1_u32, const 2_u32, const 3_u32];",
                    "_3 = [const 4_u32, const 5_u32, const 6_u32];",
                    "_1 = [move _2, move _3];",
                    "_4 = &raw const _1;",
                    "_5 = copy _4 as *const [u32; 3] (PtrToPtr);",
                    "_6 = intrinsics::offset::<*const [u32; 3], usize>(copy _5, const 1_usize) -> [return: bb1, unwind unreachable];",
                ],
                &["_7 = intrinsics::ptr_offset_from::<[u32; 3]>(copy _6, copy _5) -> [return: bb2, unwind unreachable];"],
                &[
                    "_8 = const 1_usize;",
                    "_9 = &raw const _1[_8];",
                    "_10 = copy _9 as *const u32 (PtrToPtr);",
                    "_11 = intrinsics::offset::<*const u32, usize>(copy _10, const 2_usize) -> [return: bb3, unwind unreachable];",
                ],
                &["_12 = intrinsics::ptr_offset_from::<u32>(copy _11, copy _10) -> [return: bb4, unwind unreachable];"],
                &["_0 = (move _7, move _12);", "return;"],
            ],
            outcome: returned(tuple(&[isize_(1), isize_(2)])),
        },
        // Element places the evaluator places in one array today: 3.
        Case {
            path: "e2c::element_places",
            params: &[],
            ret: "isize",
            locals: &["[u32; 4]", "usize", "usize", "*const u32", "*const u32"],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = const 3_usize;",
                    "_3 = const 0_usize;",
                    "_4 = &raw const _1[_2];",
                    "_5 = &raw const _1[_3];",
                    "_0 = intrinsics::ptr_offset_from::<u32>(copy _4, copy _5) -> [return: bb1, unwind unreachable];",
                ],
                &["return;"],
            ],
            outcome: returned(isize_(3)),
        },
        // Negative: an unsigned distance backwards is UB by the contract;
        // the evaluator says so today.
        Case {
            path: "e2c::unsigned_backward",
            params: &[],
            ret: "usize",
            locals: &["[u32; 4]", "usize", "usize", "*const u32", "*const u32"],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = const 0_usize;",
                    "_3 = const 3_usize;",
                    "_4 = &raw const _1[_2];",
                    "_5 = &raw const _1[_3];",
                    "_0 = intrinsics::ptr_offset_from_unsigned::<u32>(copy _4, copy _5) -> [return: bb1, unwind unreachable];",
                ],
                &["return;"],
            ],
            outcome: ub("a ptr_offset_from_unsigned of a pointer before its base"),
        },
        // Negative: two live locals are two allocations.
        Case {
            path: "e2c::distinct_allocations",
            params: &[],
            ret: "isize",
            locals: &["[u32; 4]", "[u32; 4]", "usize", "*const u32", "*const u32"],
            blocks: &[
                &[
                    ARRAY,
                    "_2 = [const 50_u32, const 60_u32, const 70_u32, const 80_u32];",
                    "_3 = const 0_usize;",
                    "_4 = &raw const _2[_3];",
                    "_5 = &raw const _1[_3];",
                    "_0 = intrinsics::ptr_offset_from::<u32>(copy _4, copy _5) -> [return: bb1, unwind unreachable];",
                ],
                &["return;"],
            ],
            outcome: ub("a ptr_offset_from of pointers into different allocations"),
        },
        // Negative: one byte is no whole `u16`.
        Case {
            path: "e2c::nonintegral_distance",
            params: &[],
            ret: "isize",
            locals: &[
                "[u16; 4]", "*const [u16; 4]", "*const u16", "*const u8", "*const u8", "*const u16",
            ],
            blocks: &[
                &[
                    "_1 = [const 10_u16, const 20_u16, const 30_u16, const 40_u16];",
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const u16 (PtrToPtr);",
                    "_4 = copy _3 as *const u8 (PtrToPtr);",
                    "_5 = intrinsics::offset::<*const u8, usize>(copy _4, const 1_usize) -> [return: bb1, unwind unreachable];",
                ],
                &[
                    "_6 = copy _5 as *const u16 (PtrToPtr);",
                    "_0 = intrinsics::ptr_offset_from::<u16>(copy _6, copy _3) -> [return: bb2, unwind unreachable];",
                ],
                &["return;"],
            ],
            outcome: ub("a ptr_offset_from of a distance that is not a multiple of its element's size"),
        },
    ]
}

/// E2d: `vtable_size` and `vtable_align` of a vtable the program's
/// coercions build, and the dynamic layout `size_of_val` reads from it.
fn e2d() -> Vec<Case> {
    vec![
        // `ptr::metadata::DynMetadata::size_of` and `align_of`, past the
        // transmute of the metadata to its vtable pointer.
        Case {
            path: "e2d::vtable_size_of",
            params: &["*const ()"],
            ret: "usize",
            locals: &[],
            blocks: &[
                &["_0 = intrinsics::vtable_size(copy _1) -> [return: bb1, unwind unreachable];"],
                &["return;"],
            ],
            outcome: None,
        },
        Case {
            path: "e2d::vtable_align_of",
            params: &["*const ()"],
            ret: "usize",
            locals: &[],
            blocks: &[
                &["_0 = intrinsics::vtable_align(copy _1) -> [return: bb1, unwind unreachable];"],
                &["return;"],
            ],
            outcome: None,
        },
        // byte: (1, 1) of `&11u8 as &dyn Sample`.
        Case {
            path: "e2d::byte",
            params: &[],
            ret: "(usize, usize)",
            locals: &["u8", "&u8", "&dyn e2d::Sample", "*const dyn e2d::Sample", "usize", "usize"],
            blocks: &[
                &[
                    "_1 = const 11_u8;",
                    "_2 = &_1;",
                    "_3 = move _2 as &dyn e2d::Sample (PointerCoercion(Unsize, Implicit));",
                    "_4 = &raw const (*_3);",
                    "_5 = intrinsics::size_of_val::<dyn e2d::Sample>(copy _4) -> [return: bb1, unwind unreachable];",
                ],
                &["_6 = intrinsics::align_of_val::<dyn e2d::Sample>(copy _4) -> [return: bb2, unwind unreachable];"],
                &["_0 = (move _5, move _6);", "return;"],
            ],
            outcome: returned(tuple(&[usize_(1), usize_(1)])),
        },
        // Negative: three words that are no vtable the program built are
        // not read as one.
        Case {
            path: "e2d::not_a_vtable",
            params: &[],
            ret: "usize",
            locals: &["[usize; 3]", "*const [usize; 3]", "*const ()"],
            blocks: &[
                &[
                    "_1 = [const 7_usize, const 8_usize, const 9_usize];",
                    "_2 = &raw const _1;",
                    "_3 = copy _2 as *const () (PtrToPtr);",
                    "_0 = intrinsics::vtable_size(copy _3) -> [return: bb1, unwind unreachable];",
                ],
                &["return;"],
            ],
            outcome: ub("a vtable read of a pointer that is not a vtable"),
        },
    ]
}

/// Where a family's fixture and embedding are kept, so that `lexlean
/// verify` can be run on the embedding after the test.
fn work(id: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("e2-controls")
        .join(id)
}

/// The fixture tree: the declarations, the target and each body's dump
/// under its module.
fn write_fixture(dir: &Path, cases: &[Case]) {
    let _ = std::fs::remove_dir_all(dir);
    let src = dir.join("library/core/src");
    std::fs::create_dir_all(src.join("intrinsics")).expect("the library");
    std::fs::write(src.join("intrinsics/mod.rs"), INTRINSICS).expect("the intrinsics");
    std::fs::write(src.join("e2d.rs"), SAMPLE).expect("the trait");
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
            "definition{{\n  name: cE2Body{i},\n  parameters: [],\n  result: Mir::Body,\n  body: {term}\n}}"
        ));
        bodies = format!("(cons (cE2Body{i}) {bodies})");
    }
    decls.reverse();
    decls.push(format!(
        "definition{{\n  name: pE2Controls,\n  parameters: [],\n  result: Mir::Program,\n  body: (record Mir::Program {{bodies := {bodies}, dictionary := (nil Mir::Binding), ubChecks := false, contractChecks := false, overflowChecks := false, pointerWidth := 64, bigEndian := false, globals := 0}})\n}}"
    ));
    for case in cases {
        let Some(outcome) = &case.outcome else {
            continue;
        };
        let name: String = case
            .path
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(|w| {
                let mut cs = w.chars();
                cs.next()
                    .map(|c| c.to_ascii_uppercase().to_string() + cs.as_str())
                    .unwrap_or_default()
            })
            .collect();
        decls.push(format!(
            "theorem{{\n  name: t{name},\n  parameters: [],\n  statement: ((Mir::evaluate 1000 (pE2Controls) \"{}\" (nil Mir::Value)) = {outcome}),\n  proof: reflexivity{{}}\n}}",
            case.path
        ));
    }
    format!(
        "\\begin{{lexlean}}{{E2Controls}}\n\\useglossary{{lexlean.std.bool@1.2.0}}\n\\useglossary{{lexlean.std.nat@1.2.0}}\n\\useglossary{{uorust.mir@1.0.0}}\n\\importmodule{{Mir}}\n\\importmodule{{Prelude}}\n\\title{{Embedded MIR checks}}\n\\begin{{semanticmodule}}\n{}\n\\end{{semanticmodule}}\n\\end{{lexlean}}\n",
        decls.join("\n\n")
    )
}

/// Embed the control and the family's bodies, write the theorems beside
/// the embedding, and require every body evaluable: no construct of the
/// evaluator's own source blocks it, the family's gaps above all.
fn family(id: &str, module: &str, cases: Vec<Case>, gaps: &[&str]) {
    let dir = work(id);
    let mut all = control();
    let wrappers = cases.iter().filter(|c| c.outcome.is_some()).count();
    all.extend(cases);
    write_fixture(&dir, &all);
    let library = dir.join("library");
    let dumps = dir.join("mir");
    let outputs = uorust::embed::Outputs::default();
    // The planted control: a body whose every construct the evaluator
    // defines is counted evaluable, so the family's count below can pass.
    let planted = uorust::embed::embed(
        "core",
        &library,
        &dumps,
        &dir.join("control"),
        &["e2ctl".to_string()],
        &outputs,
    )
    .expect("the control's embedding");
    assert_eq!(
        (planted.bodies, planted.evaluable),
        (1, 1),
        "{:?}",
        planted.blocked
    );
    let out = dir.join("embed");
    let census = uorust::embed::embed(
        "core",
        &library,
        &dumps,
        &out,
        &[module.to_string(), "e2ctl".to_string()],
        &outputs,
    )
    .expect("the family's embedding");
    std::fs::write(out.join("src/E2Controls.lex.tex"), theorems(&out, &all)).expect("the theorems");
    // lexlean refuses entrypoints that are not unique and sorted
    // (LLC0101), so the theorems' module joins the list in its order.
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
                entries.push("\"src/E2Controls.lex.tex\"".to_string());
                entries.sort();
                entries.dedup();
                format!("entrypoints = [{}]\n", entries.join(", "))
            }
            None => format!("{line}\n"),
        })
        .collect();
    std::fs::write(out.join("lexlean.toml"), config).expect("the project with its theorems");
    assert_eq!(census.bodies, all.len(), "every body is embedded");
    let gapped: Vec<&String> = census
        .blocked
        .keys()
        .filter(|b| gaps.contains(&b.as_str()))
        .collect();
    assert!(
        census.blocked.is_empty() && census.evaluable == census.bodies,
        "{id}: {} of {} bodies evaluable; blocked by the family's gaps {gapped:?}; every blocking construct {:?}; \
         the {wrappers} wrappers' theorems are in {} (decide with `lexlean lock && lexlean verify` there)",
        census.evaluable,
        census.bodies,
        census.blocked,
        out.display()
    );
}

/// E2a (UE-33): `aggregate_raw_ptr` builds a slice pointer of any length
/// over any start inside one allocation, its metadata reads back, and its
/// elements read and write in place.
#[test]
fn raw_slice_pointers_carry_their_extent_ue_33() {
    family("ue-33", "e2a", e2a(), GAPS[0]);
}

/// E2b (UE-34): `ptr_mask` keeps a placed pointer where the mask clears
/// only bits its pointee's alignment fixes.
#[test]
fn pointer_masks_keep_aligned_places_ue_34() {
    family("ue-34", "e2b", e2b(), GAPS[1]);
}

/// E2c (UE-35): `ptr_offset_from` and `_unsigned` of two pointers into one
/// allocation are their distance in elements.
#[test]
fn pointer_distances_count_elements_ue_35() {
    family("ue-35", "e2c", e2c(), GAPS[2]);
}

/// E2d (UE-36): a vtable is the one a coercion built, its size and
/// alignment the concrete type's layout.
#[test]
fn vtables_carry_their_types_layout_ue_36() {
    family("ue-36", "e2d", e2d(), GAPS[3]);
}
