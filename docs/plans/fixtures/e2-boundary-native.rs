//! Native Rust oracles for the three UE-37 review controls.
//! This is a standalone review fixture, not a second evaluator or admission gate.
//! Compile with the exact pinned rustc identified by the SDK and run twice
//! at -C opt-level=0 and -C opt-level=3. Do not execute undefined-behavior
//! negative controls natively. Kernel controls remain in offsets.rs.
//! Expected: all three tests pass; no result is claimed until executed.
use std::hint::black_box;

#[test]
fn array_pointer_round_trip() {
    let a = black_box([10_u32, 20, 30, 40]);
    let whole = &raw const a;
    let elem = black_box(whole as *const u32);
    let restored = elem as *const [u32; 4];
    assert_eq!(restored, whole);
    // SAFETY: restored has the same address, alignment and allocation
    // provenance as whole; the original array remains live.
    assert_eq!(unsafe { (*restored)[2] }, 30);
}

#[test]
fn zero_sized_offset() {
    let a = [(); 1];
    let elem = black_box(&raw const a[0]);
    let count = black_box(2_usize);
    // SAFETY: size_of::<()>() is zero, hence the displacement is zero.
    // No dereference of an out-of-bounds element is performed.
    let shifted = unsafe { elem.add(count) };
    assert_eq!(shifted, elem);
    assert_eq!(black_box(7_u32), 7);
}

#[test]
fn nested_backward_across_rows() {
    let a = black_box([[1_u32, 2], [3, 4]]);
    let whole = &raw const a;
    let rows = black_box(whole as *const [u32; 2]);
    // SAFETY: both rows belong to the original live array allocation.
    let second = unsafe { rows.add(1) };
    let first_scalar_of_second = second as *const u32;
    // SAFETY: moving back one u32 stays inside that same allocation,
    // reaches its second scalar, and preserves alignment.
    let previous = unsafe { first_scalar_of_second.offset(black_box(-1)) };
    assert_eq!(unsafe { *previous }, 2);
}
