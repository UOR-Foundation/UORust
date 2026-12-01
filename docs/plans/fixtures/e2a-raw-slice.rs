//! Research-only native reference fixture for proposed E2a / existing UE-19.
//! Not a production evaluator, proof, or admitted conformance test.
//! Run under pinned rustc: rustc --edition=2021 --test e2a-raw-slice.rs -o e2a-oracle
//! Then ./e2a-oracle --test-threads=1 (repeat with -C opt-level=3).
//! No invalid raw pointer is dereferenced. Expected values are explicit.
use std::ptr;

#[inline(never)]
pub fn full() -> (usize, u32) {
    let data = [11u32, 22, 33, 44];
    let raw = ptr::slice_from_raw_parts(data.as_ptr(), 4);
    // SAFETY: initialized, aligned, live four-element allocation.
    (raw.len(), unsafe { (&*raw)[3] })
}

#[inline(never)]
pub fn prefix() -> (usize, u32) {
    let data = [11u32, 22, 33, 44];
    let raw = ptr::slice_from_raw_parts(data.as_ptr(), 2);
    // SAFETY: both elements are initialized within the same allocation.
    (raw.len(), unsafe { (&*raw)[1] })
}

#[inline(never)]
pub fn interior() -> (usize, u32, u32) {
    let data = [11u32, 22, 33, 44];
    let raw = ptr::slice_from_raw_parts(data.as_ptr().wrapping_add(1), 2);
    // SAFETY: the subrange spans elements 1 and 2 of data.
    let view = unsafe { &*raw };
    (raw.len(), view[0], view[1])
}

#[inline(never)]
pub fn empty_at_end() -> (usize, bool) {
    let data = [11u32, 22, 33, 44];
    let end = data.as_ptr().wrapping_add(data.len());
    let raw = ptr::slice_from_raw_parts(end, 0);
    // SAFETY: aligned non-null one-past pointer, zero elements accessed.
    (raw.len(), unsafe { (&*raw).is_empty() })
}

#[inline(never)]
pub fn mutable_interior() -> (usize, [u32; 4]) {
    let mut data = [11u32, 22, 33, 44];
    let raw = ptr::slice_from_raw_parts_mut(data.as_mut_ptr().wrapping_add(1), 2);
    let length = raw.len();
    {
        // SAFETY: exclusive access to two initialized elements; no alias
        // is used while this mutable reference is live.
        let view = unsafe { &mut *raw };
        view[0] = 91;
        view[1] = 92;
    }
    (length, data)
}

#[inline(never)]
pub fn different_element_width() -> (usize, u16) {
    let data = [101u16, 202, 303, 404];
    let raw = ptr::slice_from_raw_parts(data.as_ptr().wrapping_add(2), 1);
    // SAFETY: the third element is initialized and in bounds.
    (raw.len(), unsafe { (&*raw)[0] })
}

#[inline(never)]
pub fn null_metadata_only() -> (usize, bool) {
    let raw = ptr::slice_from_raw_parts(ptr::null::<u32>(), 3);
    // Raw construction and metadata inspection are defined; no dereference.
    (raw.len(), (raw as *const u32).is_null())
}

#[inline(never)]
pub fn overlong_metadata_only() -> (usize, bool) {
    let data = [11u32, 22, 33, 44];
    let raw = ptr::slice_from_raw_parts(data.as_ptr(), 5);
    // Deliberately not dereferenceable as a five-element slice.
    (raw.len(), std::ptr::eq(raw as *const u32, data.as_ptr()))
}

#[inline(never)]
pub fn huge_metadata_only() -> bool {
    let raw = ptr::slice_from_raw_parts(ptr::null::<u32>(), usize::MAX);
    // No address arithmetic, reference formation or access.
    raw.len() == usize::MAX
}

#[inline(never)]
pub fn mutable_null_metadata_only() -> (usize, bool) {
    let raw = ptr::slice_from_raw_parts_mut(ptr::null_mut::<u32>(), 0);
    (raw.len(), (raw as *mut u32).is_null())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn full_ue_19() { assert_eq!(full(), (4, 44)); }
    #[test] fn prefix_ue_19() { assert_eq!(prefix(), (2, 22)); }
    #[test] fn interior_ue_19() { assert_eq!(interior(), (2, 22, 33)); }
    #[test] fn empty_at_end_ue_19() { assert_eq!(empty_at_end(), (0, true)); }
    #[test] fn mutable_interior_ue_19() { assert_eq!(mutable_interior(), (2, [11, 91, 92, 44])); }
    #[test] fn different_element_width_ue_19() { assert_eq!(different_element_width(), (1, 303)); }
    #[test] fn null_metadata_only_ue_19() { assert_eq!(null_metadata_only(), (3, true)); }
    #[test] fn overlong_metadata_only_ue_19() { assert_eq!(overlong_metadata_only(), (5, true)); }
    #[test] fn huge_metadata_only_ue_19() { assert!(huge_metadata_only()); }
    #[test] fn mutable_null_metadata_only_ue_19() { assert_eq!(mutable_null_metadata_only(), (0, true)); }
}
