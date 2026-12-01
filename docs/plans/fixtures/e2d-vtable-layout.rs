//! E2d research-only native oracle of dynamic layout, not vtable slot ABI.
//! Use safe trait-object coercions, size_of_val and align_of_val.
//! Never transmute, forge, dereference or compare vtable addresses.
use std::mem::{align_of, align_of_val, size_of, size_of_val};

trait Sample { fn marker(&self) -> u8; }
impl Sample for u8 { fn marker(&self) -> u8 { *self } }
#[repr(C, align(16))]
struct Wide([u8; 3]);
impl Sample for Wide { fn marker(&self) -> u8 { self.0[0] } }
struct Empty;
impl Sample for Empty { fn marker(&self) -> u8 { 17 } }
#[repr(align(32))]
struct AlignedEmpty;
impl Sample for AlignedEmpty { fn marker(&self) -> u8 { 23 } }
#[repr(C)]
struct Pair(u16, u16);
impl Sample for Pair { fn marker(&self) -> u8 { self.0 as u8 } }

#[inline(never)]
fn observe(value: &dyn Sample) -> (usize, usize, u8) {
    (size_of_val(value), align_of_val(value), value.marker())
}
#[inline(never)]
fn byte() -> (usize, usize, u8) { observe(&11u8) }
#[inline(never)]
fn padded() -> (usize, usize, u8) { observe(&Wide([37, 0, 0])) }
#[inline(never)]
fn empty() -> (usize, usize, u8) { observe(&Empty) }
#[inline(never)]
fn aligned_empty() -> (usize, usize, u8) { observe(&AlignedEmpty) }
#[inline(never)]
fn pair() -> (usize, usize, u8) { observe(&Pair(19, 29)) }
#[inline(never)]
fn dynamic_selection(which: bool) -> (usize, usize, u8) {
    let small = 11u8;
    let wide = Wide([37, 0, 0]);
    let value: &dyn Sample = if which { &small } else { &wide };
    observe(value)
}
#[inline(never)]
fn mutable_coercion() -> (usize, usize, u8) {
    let mut wide = Wide([59, 0, 0]);
    let value: &mut dyn Sample = &mut wide;
    observe(value)
}
#[inline(never)]
fn boxed_coercion() -> (usize, usize, u8) {
    let value: Box<dyn Sample> = Box::new(AlignedEmpty);
    observe(&*value)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn byte_ue_19() { assert_eq!(byte(), (1, 1, 11)); }
    #[test] fn padded_ue_19() { assert_eq!(padded(), (16, 16, 37)); }
    #[test] fn empty_ue_19() { assert_eq!(empty(), (0, 1, 17)); }
    #[test] fn aligned_empty_ue_19() { assert_eq!(aligned_empty(), (0, 32, 23)); }
    // Literal ABI reference for the qualified x86_64-unknown-linux-gnu target.
    // Keep static and dynamic observations independent of the expected layout.
    #[test] fn pair_ue_19() {
        assert_eq!((size_of::<Pair>(), align_of::<Pair>()), (4, 2));
        assert_eq!(pair(), (4, 2, 19));
    }
    #[test] fn dynamic_selection_ue_19() {
        assert_eq!(dynamic_selection(std::hint::black_box(true)), (1, 1, 11));
        assert_eq!(dynamic_selection(std::hint::black_box(false)), (16, 16, 37));
    }
    #[test] fn mutable_coercion_ue_19() { assert_eq!(mutable_coercion(), (16, 16, 59)); }
    #[test] fn boxed_coercion_ue_19() { assert_eq!(boxed_coercion(), (0, 32, 23)); }
}
