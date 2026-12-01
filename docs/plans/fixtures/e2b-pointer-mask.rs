//! E2b research-only native semantic oracle. Not an intrinsic or evaluator test.
//! ptr::mask is unstable; its documented stable equivalent is map_addr(|a| a & mask).
//! Confirm equivalence in pinned rust-src before admitting intrinsic controls.
//! No dereference of tagged, masked-to-null, or provenance-free pointers.
use std::ptr;

#[repr(align(16))]
struct Aligned(u32);

#[inline(never)]
pub fn identity() -> (bool, u32) {
    let value = Aligned(41);
    let p = &raw const value;
    let q = p.map_addr(|a| a & usize::MAX);
    // SAFETY: identity retains the address and provenance of live value.
    (ptr::eq(p, q), unsafe { (*q).0 })
}
#[inline(never)]
pub fn known_alignment() -> bool {
    let value = Aligned(41);
    let p = &raw const value;
    ptr::eq(p, p.map_addr(|a| a & !15usize))
}
#[inline(never)]
pub fn tag_roundtrip() -> (usize, bool, u32) {
    let value = Aligned(41);
    let p = &raw const value;
    let tagged = p.map_addr(|a| a | 3);
    let q = tagged.map_addr(|a| a & !15usize);
    // SAFETY: explicit alignment guarantees tag removal restores p.
    (tagged.addr() & 15, ptr::eq(p, q), unsafe { (*q).0 })
}
#[inline(never)]
pub fn mutable_tag_roundtrip() -> (bool, u32) {
    let mut value = Aligned(41);
    let p = &raw mut value;
    let tagged = p.map_addr(|a| a | 7);
    let q = tagged.map_addr(|a| a & !15usize);
    let same = ptr::eq(p, q);
    // SAFETY: original exclusive pointer restored before access.
    unsafe { (*q).0 = 73; }
    (same, value.0)
}
#[inline(never)]
pub fn masked_to_null() -> bool {
    let value = Aligned(41);
    let p = &raw const value;
    p.map_addr(|a| a & std::hint::black_box(0usize)).is_null()
}
#[inline(never)]
pub fn integer_address_only() -> usize {
    let p = ptr::without_provenance::<u8>(0x123b);
    p.map_addr(|a| a & !15usize).addr()
}
#[inline(never)]
pub fn interior_aligned_pointer() -> (bool, u32) {
    let values = [Aligned(11), Aligned(22)];
    let p = &raw const values[1];
    let q = p.map_addr(|a| a & !15usize);
    // SAFETY: each Aligned array element is itself 16-byte aligned.
    (ptr::eq(p, q), unsafe { (*q).0 })
}
#[inline(never)]
pub fn fat_metadata_preserved() -> (usize, bool) {
    let values = [11u32, 22, 33];
    let p = ptr::slice_from_raw_parts(values.as_ptr(), values.len());
    let q = p.map_addr(|a| a & std::hint::black_box(0usize));
    // Observe metadata and data address only; q cannot be dereferenced.
    (q.len(), (q as *const u32).is_null())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn identity_ue_19() { assert_eq!(identity(), (true, 41)); }
    #[test] fn known_alignment_ue_19() { assert!(known_alignment()); }
    #[test] fn tag_roundtrip_ue_19() { assert_eq!(tag_roundtrip(), (3, true, 41)); }
    #[test] fn mutable_tag_roundtrip_ue_19() { assert_eq!(mutable_tag_roundtrip(), (true, 73)); }
    #[test] fn masked_to_null_ue_19() { assert!(masked_to_null()); }
    #[test] fn integer_address_only_ue_19() { assert_eq!(integer_address_only(), 0x1230); }
    #[test] fn interior_aligned_pointer_ue_19() { assert_eq!(interior_aligned_pointer(), (true, 22)); }
    #[test] fn fat_metadata_preserved_ue_19() { assert_eq!(fat_metadata_preserved(), (3, true)); }
}
