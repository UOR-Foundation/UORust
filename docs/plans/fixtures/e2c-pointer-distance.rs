//! Research-only UE-19 reference fixture: E2c pointer distance.
//! rustc --edition=2021 --test e2c-pointer-distance.rs -o e2c-oracle
//! Repeat with -C opt-level=3; execute each binary twice with --test-threads=1.
//! All unsafe calls below use pointers derived from one live allocation,
//! with a nonzero pointee size and an in-bounds or one-past endpoint.
//! Never turn the evaluator-only invalid cases into native executions.

#[inline(never)]
pub fn signed_forward() -> isize {
    let data = [10u32, 20, 30, 40];
    let base = data.as_ptr();
    // SAFETY: both pointers derive from data; distance is 3 elements.
    unsafe { base.add(3).offset_from(base) }
}

#[inline(never)]
pub fn signed_backward() -> isize {
    let data = [10u32, 20, 30, 40];
    let base = data.as_ptr();
    // SAFETY: both endpoints are in data; signed distance may be negative.
    unsafe { base.offset_from(base.add(3)) }
}

#[inline(never)]
pub fn unsigned_forward() -> usize {
    let data = [10u32, 20, 30, 40];
    let base = data.as_ptr();
    // SAFETY: same allocation, nonnegative distance.
    unsafe { base.add(3).offset_from_unsigned(base) }
}

#[inline(never)]
pub fn zero_distance() -> (isize, usize) {
    let data = [10u32, 20, 30, 40];
    let p = data.as_ptr().wrapping_add(2);
    // SAFETY: identical pointer into a live allocation.
    unsafe { (p.offset_from(p), p.offset_from_unsigned(p)) }
}

#[inline(never)]
pub fn one_past() -> (isize, isize, usize) {
    let data = [10u32, 20, 30, 40];
    let base = data.as_ptr();
    // SAFETY: one-past is an allowed endpoint; no dereference at the end.
    unsafe {
        let end = base.add(data.len());
        (end.offset_from(base), base.offset_from(end), end.offset_from_unsigned(base))
    }
}

#[inline(never)]
pub fn element_and_byte_distance() -> (isize, isize, usize) {
    let data = [10u16, 20, 30, 40];
    let base = data.as_ptr();
    // SAFETY: same allocation, byte distance is divisible by element size.
    unsafe {
        let end = base.add(3);
        (end.offset_from(base), end.byte_offset_from(base), end.byte_offset_from_unsigned(base))
    }
}

#[inline(never)]
pub fn mutable_distance() -> (isize, usize) {
    let mut data = [10u32, 20, 30, 40];
    let base = data.as_mut_ptr();
    // SAFETY: same live allocation; no references or accesses overlap.
    unsafe {
        let end = base.add(2);
        (end.offset_from(base), end.offset_from_unsigned(base))
    }
}

#[inline(never)]
pub fn nested_array() -> (isize, isize) {
    let data = [[1u32, 2, 3], [4, 5, 6]];
    let outer = data.as_ptr();
    let inner = data[1].as_ptr();
    // SAFETY: compare within the outer array and within the second inner
    // array separately. No cross-allocation or cross-provenance inference.
    unsafe { (outer.add(1).offset_from(outer), inner.add(2).offset_from(inner)) }
}

#[repr(C)]
struct Pair { first: u32, second: u32 }

#[inline(never)]
pub fn fields_in_one_allocation() -> (isize, usize) {
    let pair = Pair { first: 1, second: 2 };
    let base = &raw const pair;
    // SAFETY: both field pointers derive from the same complete Pair
    // allocation via a raw base. C layout with two u32 fields ensures
    // exactly one u32 of separation. No pointer dereference is performed.
    unsafe {
        let first = &raw const (*base).first;
        let second = &raw const (*base).second;
        (second.offset_from(first), second.offset_from_unsigned(first))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn signed_forward_ue_19() { assert_eq!(signed_forward(), 3); }
    #[test] fn signed_backward_ue_19() { assert_eq!(signed_backward(), -3); }
    #[test] fn unsigned_forward_ue_19() { assert_eq!(unsigned_forward(), 3); }
    #[test] fn zero_distance_ue_19() { assert_eq!(zero_distance(), (0, 0)); }
    #[test] fn one_past_ue_19() { assert_eq!(one_past(), (4, -4, 4)); }
    #[test] fn element_and_byte_distance_ue_19() { assert_eq!(element_and_byte_distance(), (3, 6, 6)); }
    #[test] fn mutable_distance_ue_19() { assert_eq!(mutable_distance(), (2, 2)); }
    #[test] fn nested_array_ue_19() { assert_eq!(nested_array(), (1, 2)); }
    #[test] fn fields_in_one_allocation_ue_19() { assert_eq!(fields_in_one_allocation(), (1, 1)); }
}
