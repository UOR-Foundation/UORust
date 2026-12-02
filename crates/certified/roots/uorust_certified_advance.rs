#![forbid(unsafe_code)]
use core::cmp::Ordering;

use core::sync::atomic::{AtomicU64, Ordering as Memory};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Overflow;

pub type R<T> = Result<T, Overflow>;

static WORK: AtomicU64 = AtomicU64::new(0);

pub fn tick(units: u64) { WORK.fetch_add(units, Memory::Relaxed); }

pub fn work() -> u64 { WORK.load(Memory::Relaxed) }

pub trait Same {
    fn same(&self, other: &Self) -> bool;
}

pub trait Key {
    fn key(&self, other: &Self) -> Ordering;
}

impl Same for bool {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for bool {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for u8 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for u8 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for u16 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for u16 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for u32 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for u32 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for u64 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for u64 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for i8 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for i8 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for i16 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for i16 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for i32 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for i32 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for i64 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for i64 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for Ordering {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl<A: Key, B: Key> Key for (A, B) {
    fn key(&self, other: &Self) -> Ordering { match self.0.key(&other.0) { Ordering::Equal => self.1.key(&other.1), decided => decided, } }
}

pub fn equal<T: Same>(a: T, b: T) -> bool { a.same(&b) }

pub fn compare<T: Key>(a: T, b: T) -> Ordering { a.key(&b) }

pub fn nat_add(p0: u64, p1: u64) -> R<u64> {
    match u64::checked_add(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<u64, Overflow>(Overflow)
        }
    }
}

pub fn nat_sub(p0: u64, p1: u64) -> u64 {
    u64::saturating_sub(p0, p1)
}

pub fn nat_mul(p0: u64, p1: u64) -> R<u64> {
    match u64::checked_mul(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<u64, Overflow>(Overflow)
        }
    }
}

pub fn nat_quot(p0: u64, p1: u64, p2: u64) -> u64 {
    u64::checked_div(p0, p1).unwrap_or(p2)
}

pub fn nat_rem(p0: u64, p1: u64, p2: u64) -> u64 {
    u64::checked_rem(p0, p1).unwrap_or(p2)
}

pub fn nat_eq(p0: u64, p1: u64) -> bool {
    core::cmp::PartialEq::eq(&p0, &p1)
}

pub fn nat_le(p0: u64, p1: u64) -> bool {
    core::cmp::PartialOrd::le(&p0, &p1)
}

pub fn nat_lt(p0: u64, p1: u64) -> bool {
    core::cmp::PartialOrd::lt(&p0, &p1)
}

pub fn nat_succ(p0: u64) -> R<u64> {
    match u64::checked_add(p0, 1u64) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<u64, Overflow>(Overflow)
        }
    }
}

pub fn int_add(p0: i64, p1: i64) -> R<i64> {
    match i64::checked_add(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    }
}

pub fn int_sub(p0: i64, p1: i64) -> R<i64> {
    match i64::checked_sub(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    }
}

pub fn int_mul(p0: i64, p1: i64) -> R<i64> {
    match i64::checked_mul(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    }
}

pub fn int_neg(p0: i64) -> R<i64> {
    match i64::checked_neg(p0) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    }
}

pub fn int_quot(p0: i64, p1: i64, p2: i64) -> R<i64> {
    { let value = { let (a, b, z): (i64, i64, i64) = (p0, p1, p2); if b == 0 { Some(z) } else { a.checked_div(b) } }; match value {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    } }
}

pub fn int_rem(p0: i64, p1: i64, p2: i64) -> i64 {
    { let (a, b, z): (i64, i64, i64) = (p0, p1, p2); if b == 0 { z } else { a.wrapping_rem(b) } }
}

pub fn bool_not(p0: bool) -> bool {
    !p0
}

pub fn bool_and(p0: bool, p1: bool) -> bool {
    if p0 {
        p1
    } else {
        false
    }
}

pub fn bool_or(p0: bool, p1: bool) -> bool {
    if p0 {
        true
    } else {
        p1
    }
}

pub mod fixed_u8 {
    pub fn checked_add(p0: u8, p1: u8) -> Option<u8> {
        u8::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: u8, p1: u8) -> Option<u8> {
        u8::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: u8, p1: u8) -> Option<u8> {
        u8::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: u8, p1: u8) -> Option<u8> {
        u8::checked_div(p0, p1)
    }

    pub fn bit_and(p0: u8, p1: u8) -> u8 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: u8, p1: u8) -> u8 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: u8, p1: u8) -> u8 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: u8) -> u8 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: u8, p1: u32) -> Option<u8> {
        u8::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: u8, p1: u32) -> Option<u8> {
        u8::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<u8> {
        u8::try_from(p0).ok()
    }
}

pub mod fixed_u16 {
    pub fn checked_add(p0: u16, p1: u16) -> Option<u16> {
        u16::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: u16, p1: u16) -> Option<u16> {
        u16::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: u16, p1: u16) -> Option<u16> {
        u16::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: u16, p1: u16) -> Option<u16> {
        u16::checked_div(p0, p1)
    }

    pub fn bit_and(p0: u16, p1: u16) -> u16 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: u16, p1: u16) -> u16 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: u16, p1: u16) -> u16 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: u16) -> u16 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: u16, p1: u32) -> Option<u16> {
        u16::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: u16, p1: u32) -> Option<u16> {
        u16::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<u16> {
        u16::try_from(p0).ok()
    }
}

pub mod fixed_u32 {
    pub fn checked_add(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_div(p0, p1)
    }

    pub fn bit_and(p0: u32, p1: u32) -> u32 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: u32, p1: u32) -> u32 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: u32, p1: u32) -> u32 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: u32) -> u32 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<u32> {
        u32::try_from(p0).ok()
    }
}

pub mod fixed_u64 {
    pub fn checked_add(p0: u64, p1: u64) -> Option<u64> {
        u64::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: u64, p1: u64) -> Option<u64> {
        u64::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: u64, p1: u64) -> Option<u64> {
        u64::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: u64, p1: u64) -> Option<u64> {
        u64::checked_div(p0, p1)
    }

    pub fn bit_and(p0: u64, p1: u64) -> u64 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: u64, p1: u64) -> u64 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: u64, p1: u64) -> u64 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: u64) -> u64 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: u64, p1: u32) -> Option<u64> {
        u64::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: u64, p1: u32) -> Option<u64> {
        u64::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<u64> {
        u64::try_from(p0).ok()
    }
}

pub mod fixed_i8 {
    pub fn checked_add(p0: i8, p1: i8) -> Option<i8> {
        i8::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: i8, p1: i8) -> Option<i8> {
        i8::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: i8, p1: i8) -> Option<i8> {
        i8::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: i8, p1: i8) -> Option<i8> {
        i8::checked_div(p0, p1)
    }

    pub fn bit_and(p0: i8, p1: i8) -> i8 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: i8, p1: i8) -> i8 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: i8, p1: i8) -> i8 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: i8) -> i8 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: i8, p1: u32) -> Option<i8> {
        i8::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: i8, p1: u32) -> Option<i8> {
        i8::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<i8> {
        i8::try_from(p0).ok()
    }
}

pub fn checked_neg_i8(p0: i8) -> Option<i8> {
    i8::checked_neg(p0)
}

pub mod fixed_i16 {
    pub fn checked_add(p0: i16, p1: i16) -> Option<i16> {
        i16::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: i16, p1: i16) -> Option<i16> {
        i16::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: i16, p1: i16) -> Option<i16> {
        i16::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: i16, p1: i16) -> Option<i16> {
        i16::checked_div(p0, p1)
    }

    pub fn bit_and(p0: i16, p1: i16) -> i16 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: i16, p1: i16) -> i16 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: i16, p1: i16) -> i16 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: i16) -> i16 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: i16, p1: u32) -> Option<i16> {
        i16::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: i16, p1: u32) -> Option<i16> {
        i16::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<i16> {
        i16::try_from(p0).ok()
    }
}

pub fn checked_neg_i16(p0: i16) -> Option<i16> {
    i16::checked_neg(p0)
}

pub mod fixed_i32 {
    pub fn checked_add(p0: i32, p1: i32) -> Option<i32> {
        i32::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: i32, p1: i32) -> Option<i32> {
        i32::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: i32, p1: i32) -> Option<i32> {
        i32::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: i32, p1: i32) -> Option<i32> {
        i32::checked_div(p0, p1)
    }

    pub fn bit_and(p0: i32, p1: i32) -> i32 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: i32, p1: i32) -> i32 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: i32, p1: i32) -> i32 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: i32) -> i32 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: i32, p1: u32) -> Option<i32> {
        i32::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: i32, p1: u32) -> Option<i32> {
        i32::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<i32> {
        i32::try_from(p0).ok()
    }
}

pub fn checked_neg_i32(p0: i32) -> Option<i32> {
    i32::checked_neg(p0)
}

pub mod fixed_i64 {
    pub fn checked_add(p0: i64, p1: i64) -> Option<i64> {
        i64::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: i64, p1: i64) -> Option<i64> {
        i64::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: i64, p1: i64) -> Option<i64> {
        i64::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: i64, p1: i64) -> Option<i64> {
        i64::checked_div(p0, p1)
    }

    pub fn bit_and(p0: i64, p1: i64) -> i64 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: i64, p1: i64) -> i64 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: i64, p1: i64) -> i64 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: i64) -> i64 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: i64, p1: u32) -> Option<i64> {
        i64::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: i64, p1: u32) -> Option<i64> {
        i64::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<i64> {
        i64::try_from(p0).ok()
    }
}

pub fn checked_neg_i64(p0: i64) -> Option<i64> {
    i64::checked_neg(p0)
}
use core::str;

use std::mem;

use std::rc::Rc;

#[derive(Clone)]
pub struct Str(Rc<str>);

impl Str {
    pub fn lit(text: &str) -> Str { Str(Rc::from(text)) }
    pub fn text(&self) -> &str { &self.0 }
    pub fn length(&self) -> u64 { chars(&self.0) }
    pub fn utf8_encode(&self) -> Bytes { tick(self.0.len() as u64); Bytes::lit(self.0.as_bytes()) }
    pub fn split_exact(&self, delimiter: &Str, maximum: u32) -> Option<List<Str>> { if delimiter.0.is_empty() { return None; }; chars(&self.0); let mut fields: Vec<Str> = Vec::new(); for piece in self.0.split(&*delimiter.0) { fields.push(Str::lit(piece)); }; if fields.len() as u128 > u128::from(maximum) { return None; }; Some(List::onto(fields, List::nil())) }
    pub fn join(texts: List<Str>, delimiter: &Str) -> Str { let mut out = String::new(); let mut first = true; let mut cursor = &texts; while let Repr::Cell(cell) = &cursor.0 { tick(1); if !first { chars(&delimiter.0); out.push_str(&delimiter.0); }; first = false; chars(&cell.head.0); out.push_str(&cell.head.0); cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer, len } => { for text in buffer[..*len].iter().rev() { tick(1); if !first { chars(&delimiter.0); out.push_str(&delimiter.0); }; first = false; chars(&text.0); out.push_str(&text.0); } }, _ => { }, }; Str::lit(&out) }
    pub fn parse_int(text: &Str) -> Option<Option<i64>> { match canonical_decimal(&text.0) { None => Some(None), Some(Some(n)) => match i64::try_from(n) { Ok(value) => Some(Some(value)), Err(_) => None, }, Some(None) => None, } }
    pub fn format_u8(a: u8) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_u8(text: &Str) -> Option<u8> { match canonical_decimal(&text.0) { Some(Some(n)) => u8::try_from(n).ok(), _ => None, } }
    pub fn format_u16(a: u16) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_u16(text: &Str) -> Option<u16> { match canonical_decimal(&text.0) { Some(Some(n)) => u16::try_from(n).ok(), _ => None, } }
    pub fn format_u32(a: u32) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_u32(text: &Str) -> Option<u32> { match canonical_decimal(&text.0) { Some(Some(n)) => u32::try_from(n).ok(), _ => None, } }
    pub fn format_u64(a: u64) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_u64(text: &Str) -> Option<u64> { match canonical_decimal(&text.0) { Some(Some(n)) => u64::try_from(n).ok(), _ => None, } }
    pub fn format_i8(a: i8) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_i8(text: &Str) -> Option<i8> { match canonical_decimal(&text.0) { Some(Some(n)) => i8::try_from(n).ok(), _ => None, } }
    pub fn format_i16(a: i16) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_i16(text: &Str) -> Option<i16> { match canonical_decimal(&text.0) { Some(Some(n)) => i16::try_from(n).ok(), _ => None, } }
    pub fn format_i32(a: i32) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_i32(text: &Str) -> Option<i32> { match canonical_decimal(&text.0) { Some(Some(n)) => i32::try_from(n).ok(), _ => None, } }
    pub fn format_i64(a: i64) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_i64(text: &Str) -> Option<i64> { match canonical_decimal(&text.0) { Some(Some(n)) => i64::try_from(n).ok(), _ => None, } }
}

#[derive(Clone)]
pub struct Bytes(Rc<[u8]>);

impl Bytes {
    pub fn lit(octets: &[u8]) -> Bytes { Bytes(Rc::from(octets)) }
    pub fn octets(&self) -> &[u8] { &self.0 }
    pub fn append(a: Bytes, b: Bytes) -> Bytes { tick((a.0.len() + b.0.len()) as u64); let mut out = Vec::with_capacity(a.0.len() + b.0.len()); out.extend_from_slice(&a.0); out.extend_from_slice(&b.0); Bytes(Rc::from(out)) }
    pub fn length(&self) -> u64 { self.0.len() as u64 }
    pub fn index(&self, i: u64) -> Option<u8> { match usize::try_from(i) { Ok(at) => self.0.get(at).copied(), Err(_) => None, } }
    pub fn slice(&self, start: u64, count: u64) -> Option<Bytes> { let end = u128::from(start) + u128::from(count); if end > self.0.len() as u128 { return None; }; tick(count); Some(Bytes::lit(&self.0[start as usize..end as usize])) }
    pub fn utf8_decode(&self) -> Option<Str> { tick(self.0.len() as u64); match str::from_utf8(&self.0) { Ok(text) => Some(Str::lit(text)), Err(_) => None, } }
    pub fn compare(&self, other: &Bytes) -> Ordering { tick(1 + self.0.len().min(other.0.len()) as u64); self.0.cmp(&other.0) }
}

pub struct Node<T> { head: T, tail: List<T> }

pub enum Repr<T> { Nil, Run { buffer: Rc<Vec<T>>, len: usize }, Cell(Rc<Node<T>>) }

pub struct List<T>(Repr<T>);

impl<T> Clone for List<T> {
    fn clone(&self) -> Self { List(match &self.0 { Repr::Nil => Repr::Nil, Repr::Run { buffer, len } => Repr::Run { buffer: buffer.clone(), len: *len }, Repr::Cell(cell) => Repr::Cell(cell.clone()), }) }
}

impl<T> List<T> {
    fn take(&mut self) -> Repr<T> { mem::replace(&mut self.0, Repr::Nil) }
}

impl<T> Drop for Node<T> {
    fn drop(&mut self) { let mut next = match self.tail.take() { Repr::Cell(cell) => Some(cell), _ => None, }; while let Some(cell) = next { match Rc::try_unwrap(cell) { Ok(mut node) => next = match node.tail.take() { Repr::Cell(cell) => Some(cell), _ => None, }, Err(_) => break, } } }
}

impl<T: Clone> List<T> {
    pub fn nil() -> Self { List(Repr::Nil) }
    pub fn cons(head: T, mut tail: List<T>) -> Self { List(match tail.take() { Repr::Nil => { let mut buffer = Vec::with_capacity(16); buffer.push(head); Repr::Run { buffer: Rc::new(buffer), len: 1 } }, Repr::Run { mut buffer, len } => { match Rc::get_mut(&mut buffer) { Some(cells) => { cells.truncate(len); cells.push(head); Repr::Run { buffer, len: len + 1 } }, None => Repr::Cell(Rc::new(Node { head, tail: List(Repr::Run { buffer, len }) })), } }, rest => Repr::Cell(Rc::new(Node { head, tail: List(rest) })), }) }
    pub fn uncons(&self) -> Option<(T, List<T>)> { match &self.0 { Repr::Nil => None, Repr::Run { buffer, len } => { let head = buffer[len - 1].clone(); Some((head, List(if *len == 1 { Repr::Nil } else { Repr::Run { buffer: buffer.clone(), len: len - 1 } }))) }, Repr::Cell(cell) => Some((cell.head.clone(), cell.tail.clone())), } }
    pub fn length(&self) -> u64 { let mut count = 0; let mut cursor = self; while let Repr::Cell(cell) = &cursor.0 { tick(1); count += 1; cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer, len } => { for _ in buffer[..*len].iter().rev() { tick(1); count += 1; } }, _ => { }, }; count }
    pub fn append(a: List<T>, b: List<T>) -> List<T> { List::onto(a.items(), b) }
    pub fn index(&self, i: u64) -> Option<T> { let mut position = 0; let mut cursor = self; while let Repr::Cell(cell) = &cursor.0 { tick(1); if position == i { return Some(cell.head.clone()); }; position += 1; cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer, len } => { for item in buffer[..*len].iter().rev() { tick(1); if position == i { return Some(item.clone()); }; position += 1; } }, _ => { }, }; None }
    pub fn slice(&self, start: u64, count: u64) -> Option<List<T>> { let end = u128::from(start) + u128::from(count); let mut part = Vec::new(); let mut position: u128 = 0; let mut cursor = self; while let Repr::Cell(cell) = &cursor.0 { tick(1); if position >= end { return Some(List::onto(part, List::nil())); }; if position >= u128::from(start) { part.push(cell.head.clone()); }; position += 1; cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer, len } => { for item in buffer[..*len].iter().rev() { tick(1); if position >= end { return Some(List::onto(part, List::nil())); }; if position >= u128::from(start) { part.push(item.clone()); }; position += 1; } }, _ => { }, }; if position < end { None } else { Some(List::onto(part, List::nil())) } }
    fn items(&self) -> Vec<T> { let mut out = Vec::new(); let mut cursor = self; while let Repr::Cell(cell) = &cursor.0 { tick(1); out.push(cell.head.clone()); cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer, len } => { for item in buffer[..*len].iter().rev() { tick(1); out.push(item.clone()); } }, _ => { }, }; out }
    fn onto(mut items: Vec<T>, tail: List<T>) -> List<T> { let mut out = tail; while let Some(item) = items.pop() { tick(1); out = List::cons(item, out); }; out }
}

pub fn chars(text: &str) -> u64 { let mut count = 0; for _ in text.chars() { tick(1); count += 1; }; count }

impl Same for Str {
    fn same(&self, other: &Self) -> bool { let mut left = self.0.chars(); let mut right = other.0.chars(); loop { tick(1); match (left.next(), right.next()) { (None, None) => return true, (a, b) if a != b => return false, _ => { }, } } }
}

impl Same for Bytes {
    fn same(&self, other: &Self) -> bool { tick(1 + self.0.len().min(other.0.len()) as u64); self.0 == other.0 }
}

impl Key for Str {
    fn key(&self, other: &Self) -> Ordering { let mut left = self.0.chars(); let mut right = other.0.chars(); loop { tick(1); match (left.next(), right.next()) { (None, None) => return Ordering::Equal, (None, Some(_)) => return Ordering::Less, (Some(_), None) => return Ordering::Greater, (Some(a), Some(b)) => match a.cmp(&b) { Ordering::Equal => { }, decided => return decided, }, } } }
}

pub fn canonical_decimal(text: &str) -> Option<Option<i128>> { let digits = match text.strip_prefix('-') { Some(rest) => rest, None => text, }; let mut canonical = !digits.is_empty() && (digits == "0" || !digits.starts_with('0')) && text != "-0"; for c in digits.chars() { tick(1); canonical = canonical && c.is_ascii_digit(); }; if !canonical { return None; }; Some(text.parse::<i128>().ok()) }

pub fn append_list<T: Clone>(p0: List<T>, p1: List<T>) -> List<T> {
    List::append(p0, p1)
}

pub fn length_list<T: Clone>(p0: List<T>) -> u64 {
    List::length(&p0)
}

pub fn index_list<T: Clone>(p0: List<T>, p1: u64) -> Option<T> {
    List::index(&p0, p1)
}

pub fn slice_list<T: Clone>(p0: List<T>, p1: u64, p2: u64) -> Option<List<T>> {
    List::slice(&p0, p1, p2)
}

pub fn append_bytes(p0: Bytes, p1: Bytes) -> Bytes {
    Bytes::append(p0, p1)
}

pub fn length_bytes(p0: Bytes) -> u64 {
    Bytes::length(&p0)
}

pub fn length_string(p0: Str) -> u64 {
    Str::length(&p0)
}

pub fn index_bytes(p0: Bytes, p1: u64) -> Option<u8> {
    Bytes::index(&p0, p1)
}

pub fn slice_bytes(p0: Bytes, p1: u64, p2: u64) -> Option<Bytes> {
    Bytes::slice(&p0, p1, p2)
}

pub fn utf8_encode(p0: Str) -> Bytes {
    Str::utf8_encode(&p0)
}

pub fn utf8_decode(p0: Bytes) -> Option<Str> {
    Bytes::utf8_decode(&p0)
}

pub fn compare_bytes(p0: Bytes, p1: Bytes) -> Ordering {
    Bytes::compare(&p0, &p1)
}

pub fn split_exact(p0: Str, p1: Str, p2: u32) -> Option<List<Str>> {
    Str::split_exact(&p0, &p1, p2)
}

pub fn join(p0: List<Str>, p1: Str) -> Str {
    Str::join(p0, &p1)
}

pub fn format_u8(p0: u8) -> Str {
    Str::format_u8(p0)
}

pub fn parse_u8(p0: Str) -> Option<u8> {
    Str::parse_u8(&p0)
}

pub fn format_u16(p0: u16) -> Str {
    Str::format_u16(p0)
}

pub fn parse_u16(p0: Str) -> Option<u16> {
    Str::parse_u16(&p0)
}

pub fn format_u32(p0: u32) -> Str {
    Str::format_u32(p0)
}

pub fn parse_u32(p0: Str) -> Option<u32> {
    Str::parse_u32(&p0)
}

pub fn format_u64(p0: u64) -> Str {
    Str::format_u64(p0)
}

pub fn parse_u64(p0: Str) -> Option<u64> {
    Str::parse_u64(&p0)
}

pub fn format_i8(p0: i8) -> Str {
    Str::format_i8(p0)
}

pub fn parse_i8(p0: Str) -> Option<i8> {
    Str::parse_i8(&p0)
}

pub fn format_i16(p0: i16) -> Str {
    Str::format_i16(p0)
}

pub fn parse_i16(p0: Str) -> Option<i16> {
    Str::parse_i16(&p0)
}

pub fn format_i32(p0: i32) -> Str {
    Str::format_i32(p0)
}

pub fn parse_i32(p0: Str) -> Option<i32> {
    Str::parse_i32(&p0)
}

pub fn format_i64(p0: i64) -> Str {
    Str::format_i64(p0)
}

pub fn parse_i64(p0: Str) -> Option<i64> {
    Str::parse_i64(&p0)
}

pub fn parse_int(p0: Str) -> R<Option<i64>> {
    match Str::parse_int(&p0) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<Option<i64>, Overflow>(Overflow)
        }
    }
}

pub fn format_int(p0: i64) -> Str {
    Str::format_i64(p0)
}

#[derive(Clone)]
pub enum Adt0 {
    C0(Adt1),
    C1(Adt17, bool),
    C2(Adt33),
    C3,
}

#[derive(Clone)]
pub enum Adt1 {
    C0(Adt2, Option<Adt47>),
}

#[derive(Clone)]
pub enum Adt2 {
    C0(std::rc::Rc<Adt3>),
    C1,
    C2(std::rc::Rc<Adt2>),
    C3(std::rc::Rc<Adt4>),
    C4(List<Adt2>),
    C5(Adt11),
    C6(Adt12),
    C7(List<Adt2>),
    C8,
    C9(Adt15),
    C10(std::rc::Rc<Adt16>),
    C11(Adt7),
    C12(List<Adt2>),
    C13(std::rc::Rc<Adt46>),
    C14,
}

#[derive(Clone)]
pub enum Adt3 {
    C0(Str, bool, std::rc::Rc<Option<Adt2>>),
}

#[derive(Clone)]
pub enum Adt4 {
    C0(std::rc::Rc<Adt2>, Adt5),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(Str, std::rc::Rc<Adt6>),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(bool, std::rc::Rc<Adt5>),
    C1(std::rc::Rc<Adt5>),
    C2(std::rc::Rc<Adt5>, Str),
    C3(List<Adt5>, std::rc::Rc<Adt5>),
    C4(std::rc::Rc<Adt5>),
    C5(List<Adt5>),
    C6(bool, Adt7),
    C7,
}

#[derive(Clone)]
pub enum Adt7 {
    C0(List<Adt8>, Str),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(Str, Adt9),
}

#[derive(Clone)]
pub enum Adt9 {
    C0,
    C1(List<Adt10>),
    C2,
}

#[derive(Clone)]
pub enum Adt10 {
    C0(Adt5),
    C1(Str),
}

#[derive(Clone)]
pub enum Adt11 {
    C0(Adt7, List<Adt2>),
}

#[derive(Clone)]
pub enum Adt12 {
    C0(Adt7, List<Adt13>, bool),
}

#[derive(Clone)]
pub enum Adt13 {
    C0(Adt14, Adt2),
}

#[derive(Clone)]
pub enum Adt14 {
    C0(Str),
    C1(u64),
}

#[derive(Clone)]
pub enum Adt15 {
    C0(bool),
    C1(Option<u64>, Str),
    C2(Str),
    C3(Str),
    C4(u64),
    C5(List<u64>),
    C6,
}

#[derive(Clone)]
pub enum Adt16 {
    C0(std::rc::Rc<Option<Adt17>>, std::rc::Rc<Option<Adt17>>, bool),
}

#[derive(Clone)]
pub enum Adt17 {
    C0(List<Adt17>),
    C1(std::rc::Rc<Adt18>),
    C2(std::rc::Rc<Adt19>),
    C3(Adt21),
    C4(std::rc::Rc<Adt23>),
    C5(std::rc::Rc<Adt24>),
    C6(std::rc::Rc<Adt25>),
    C7(std::rc::Rc<Adt26>),
    C8(bool),
    C9(std::rc::Rc<Adt27>),
    C10(std::rc::Rc<Adt28>),
    C11(std::rc::Rc<Adt29>),
    C12(std::rc::Rc<Adt30>),
    C13(std::rc::Rc<Adt31>),
    C14(Adt15),
    C15(Adt32),
    C16(std::rc::Rc<Adt33>),
    C17(std::rc::Rc<Adt36>),
    C18(std::rc::Rc<Adt38>),
    C19(std::rc::Rc<Adt17>),
    C20(Adt7),
    C21(std::rc::Rc<Adt39>),
    C22(std::rc::Rc<Option<Adt17>>),
    C23(std::rc::Rc<Adt40>),
    C24(std::rc::Rc<Adt17>),
    C25(List<Adt17>),
    C26(std::rc::Rc<Adt42>),
    C27(std::rc::Rc<Adt44>),
    C28(Adt45),
}

#[derive(Clone)]
pub enum Adt18 {
    C0(std::rc::Rc<Adt17>, std::rc::Rc<Adt17>),
}

#[derive(Clone)]
pub enum Adt19 {
    C0(std::rc::Rc<Adt17>, Adt20, std::rc::Rc<Adt17>),
}

#[derive(Clone)]
pub enum Adt20 {
    C0,
    C1,
    C2,
    C3,
    C4,
    C5,
    C6,
    C7,
    C8,
    C9,
    C10,
    C11,
    C12,
    C13,
    C14,
    C15,
    C16,
    C17,
    C18,
    C19,
    C20,
    C21,
    C22,
    C23,
    C24,
    C25,
    C26,
    C27,
}

#[derive(Clone)]
pub enum Adt21 {
    C0(bool, Adt22),
}

#[derive(Clone)]
pub enum Adt22 {
    C0(List<Adt0>),
}

#[derive(Clone)]
pub enum Adt23 {
    C0(bool, std::rc::Rc<Option<Adt17>>),
}

#[derive(Clone)]
pub enum Adt24 {
    C0(std::rc::Rc<Adt17>, List<Adt17>),
}

#[derive(Clone)]
pub enum Adt25 {
    C0(std::rc::Rc<Adt17>, Adt5),
}

#[derive(Clone)]
pub enum Adt26 {
    C0(List<Adt2>, std::rc::Rc<Adt17>, bool),
}

#[derive(Clone)]
pub enum Adt27 {
    C0(std::rc::Rc<Adt17>, Adt14),
}

#[derive(Clone)]
pub enum Adt28 {
    C0(bool, std::rc::Rc<Adt2>, std::rc::Rc<Adt17>, Adt22),
}

#[derive(Clone)]
pub enum Adt29 {
    C0(std::rc::Rc<Adt17>, Adt22, std::rc::Rc<Option<Adt17>>),
}

#[derive(Clone)]
pub enum Adt30 {
    C0(std::rc::Rc<Adt17>, std::rc::Rc<Adt17>),
}

#[derive(Clone)]
pub enum Adt31 {
    C0(std::rc::Rc<Adt2>, std::rc::Rc<Adt17>),
}

#[derive(Clone)]
pub enum Adt32 {
    C0(bool, Adt22),
}

#[derive(Clone)]
pub enum Adt33 {
    C0(Adt7, Option<Adt34>, std::rc::Rc<Option<Adt35>>),
}

#[derive(Clone)]
pub enum Adt34 {
    C0(List<Adt17>),
}

#[derive(Clone)]
pub enum Adt35 {
    C0(std::rc::Rc<Adt17>, std::rc::Rc<Adt2>),
}

#[derive(Clone)]
pub enum Adt36 {
    C0(std::rc::Rc<Adt17>, List<Adt37>),
}

#[derive(Clone)]
pub enum Adt37 {
    C0(Adt2, Adt17),
}

#[derive(Clone)]
pub enum Adt38 {
    C0(std::rc::Rc<Adt17>, Str, Option<List<Adt10>>, List<Adt17>),
}

#[derive(Clone)]
pub enum Adt39 {
    C0(bool, std::rc::Rc<Adt17>),
}

#[derive(Clone)]
pub enum Adt40 {
    C0(bool, Adt7, List<Adt41>, std::rc::Rc<Option<Adt17>>),
}

#[derive(Clone)]
pub enum Adt41 {
    C0(Adt14, Adt17),
}

#[derive(Clone)]
pub enum Adt42 {
    C0(Adt43, std::rc::Rc<Adt17>),
}

#[derive(Clone)]
pub enum Adt43 {
    C0,
    C1,
    C2,
}

#[derive(Clone)]
pub enum Adt44 {
    C0(bool, std::rc::Rc<Adt17>, Adt22),
}

#[derive(Clone)]
pub enum Adt45 {
    C0(Str, List<Adt17>, List<Adt22>),
}

#[derive(Clone)]
pub enum Adt46 {
    C0(std::rc::Rc<Adt2>, std::rc::Rc<Adt17>),
}

#[derive(Clone)]
pub enum Adt47 {
    C0(Adt17, Option<Adt17>),
}

pub fn f0(v0: Adt0, v1: Str) -> Option<u64> {
    let m1 = v0;
    match m1 {
        Adt0::C0(_) => {
            None::<u64>
        }
        Adt0::C1(v3, v4) => {
            if v4 {
                let m2 = f1(v1, v3);
                match m2 {
                    None => {
                        None::<u64>
                    }
                    Some(v5) => {
                        let a3 = 1u64;
                        let a4 = v5;
                        if nat_le(a3, a4) {
                            Some(v5)
                        } else {
                            None::<u64>
                        }
                    }
                }
            } else {
                None::<u64>
            }
        }
        Adt0::C2(_) => {
            None::<u64>
        }
        Adt0::C3 => {
            None::<u64>
        }
    }
}

pub fn f1(v0: Str, v1: Adt17) -> Option<u64> {
    let m5 = v1;
    match m5 {
        Adt17::C0(_) => {
            None::<u64>
        }
        Adt17::C1(r8) => {
            let v3 = (*r8).clone();
            if f2(v3.clone(), v0.clone()) {
                let m6 = f3(v3);
                match m6 {
                    Adt17::C0(_) => {
                        None::<u64>
                    }
                    Adt17::C1(_) => {
                        None::<u64>
                    }
                    Adt17::C2(r7) => {
                        let v6 = (*r7).clone();
                        if if f4(f5(v6.clone()), Adt20::C0) {
                            f6(v6.clone(), v0)
                        } else {
                            false
                        } {
                            f7(f8(v6))
                        } else {
                            None::<u64>
                        }
                    }
                    Adt17::C3(_) => {
                        None::<u64>
                    }
                    Adt17::C4(_) => {
                        None::<u64>
                    }
                    Adt17::C5(_) => {
                        None::<u64>
                    }
                    Adt17::C6(_) => {
                        None::<u64>
                    }
                    Adt17::C7(_) => {
                        None::<u64>
                    }
                    Adt17::C8(_) => {
                        None::<u64>
                    }
                    Adt17::C9(_) => {
                        None::<u64>
                    }
                    Adt17::C10(_) => {
                        None::<u64>
                    }
                    Adt17::C11(_) => {
                        None::<u64>
                    }
                    Adt17::C12(_) => {
                        None::<u64>
                    }
                    Adt17::C13(_) => {
                        None::<u64>
                    }
                    Adt17::C14(_) => {
                        None::<u64>
                    }
                    Adt17::C15(_) => {
                        None::<u64>
                    }
                    Adt17::C16(_) => {
                        None::<u64>
                    }
                    Adt17::C17(_) => {
                        None::<u64>
                    }
                    Adt17::C18(_) => {
                        None::<u64>
                    }
                    Adt17::C19(_) => {
                        None::<u64>
                    }
                    Adt17::C20(_) => {
                        None::<u64>
                    }
                    Adt17::C21(_) => {
                        None::<u64>
                    }
                    Adt17::C22(_) => {
                        None::<u64>
                    }
                    Adt17::C23(_) => {
                        None::<u64>
                    }
                    Adt17::C24(_) => {
                        None::<u64>
                    }
                    Adt17::C25(_) => {
                        None::<u64>
                    }
                    Adt17::C26(_) => {
                        None::<u64>
                    }
                    Adt17::C27(_) => {
                        None::<u64>
                    }
                    Adt17::C28(_) => {
                        None::<u64>
                    }
                }
            } else {
                None::<u64>
            }
        }
        Adt17::C2(r9) => {
            let v33 = (*r9).clone();
            if if f4(f5(v33.clone()), Adt20::C18) {
                f9(v33.clone(), v0)
            } else {
                false
            } {
                f7(f8(v33))
            } else {
                None::<u64>
            }
        }
        Adt17::C3(_) => {
            None::<u64>
        }
        Adt17::C4(_) => {
            None::<u64>
        }
        Adt17::C5(_) => {
            None::<u64>
        }
        Adt17::C6(_) => {
            None::<u64>
        }
        Adt17::C7(_) => {
            None::<u64>
        }
        Adt17::C8(_) => {
            None::<u64>
        }
        Adt17::C9(_) => {
            None::<u64>
        }
        Adt17::C10(_) => {
            None::<u64>
        }
        Adt17::C11(_) => {
            None::<u64>
        }
        Adt17::C12(_) => {
            None::<u64>
        }
        Adt17::C13(_) => {
            None::<u64>
        }
        Adt17::C14(_) => {
            None::<u64>
        }
        Adt17::C15(_) => {
            None::<u64>
        }
        Adt17::C16(_) => {
            None::<u64>
        }
        Adt17::C17(_) => {
            None::<u64>
        }
        Adt17::C18(_) => {
            None::<u64>
        }
        Adt17::C19(_) => {
            None::<u64>
        }
        Adt17::C20(_) => {
            None::<u64>
        }
        Adt17::C21(_) => {
            None::<u64>
        }
        Adt17::C22(_) => {
            None::<u64>
        }
        Adt17::C23(_) => {
            None::<u64>
        }
        Adt17::C24(_) => {
            None::<u64>
        }
        Adt17::C25(_) => {
            None::<u64>
        }
        Adt17::C26(_) => {
            None::<u64>
        }
        Adt17::C27(_) => {
            None::<u64>
        }
        Adt17::C28(_) => {
            None::<u64>
        }
    }
}

pub fn f2(v0: Adt18, v1: Str) -> bool {
    let v2: Adt17 = f10(v0);
    let m10 = v2;
    match m10 {
        Adt17::C0(_) => {
            false
        }
        Adt17::C1(_) => {
            false
        }
        Adt17::C2(_) => {
            false
        }
        Adt17::C3(_) => {
            false
        }
        Adt17::C4(_) => {
            false
        }
        Adt17::C5(_) => {
            false
        }
        Adt17::C6(_) => {
            false
        }
        Adt17::C7(_) => {
            false
        }
        Adt17::C8(_) => {
            false
        }
        Adt17::C9(_) => {
            false
        }
        Adt17::C10(_) => {
            false
        }
        Adt17::C11(_) => {
            false
        }
        Adt17::C12(_) => {
            false
        }
        Adt17::C13(_) => {
            false
        }
        Adt17::C14(_) => {
            false
        }
        Adt17::C15(_) => {
            false
        }
        Adt17::C16(_) => {
            false
        }
        Adt17::C17(_) => {
            false
        }
        Adt17::C18(_) => {
            false
        }
        Adt17::C19(_) => {
            false
        }
        Adt17::C20(v23) => {
            f11(v23, v1)
        }
        Adt17::C21(_) => {
            false
        }
        Adt17::C22(_) => {
            false
        }
        Adt17::C23(_) => {
            false
        }
        Adt17::C24(_) => {
            false
        }
        Adt17::C25(_) => {
            false
        }
        Adt17::C26(_) => {
            false
        }
        Adt17::C27(_) => {
            false
        }
        Adt17::C28(_) => {
            false
        }
    }
}

pub fn f3(v0: Adt18) -> Adt17 {
    let m11 = v0;
    match m11 {
        Adt18::C0(_, r12) => {
            (*r12).clone()
        }
    }
}

pub fn f4(v0: Adt20, v1: Adt20) -> bool {
    let m13 = v0;
    match m13 {
        Adt20::C0 => {
            let m14 = v1;
            match m14 {
                Adt20::C0 => {
                    true
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C1 => {
            let m15 = v1;
            match m15 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    true
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C2 => {
            let m16 = v1;
            match m16 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    true
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C3 => {
            let m17 = v1;
            match m17 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    true
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C4 => {
            let m18 = v1;
            match m18 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    true
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C5 => {
            let m19 = v1;
            match m19 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    true
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C6 => {
            let m20 = v1;
            match m20 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    true
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C7 => {
            let m21 = v1;
            match m21 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    true
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C8 => {
            let m22 = v1;
            match m22 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    true
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C9 => {
            let m23 = v1;
            match m23 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    true
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C10 => {
            let m24 = v1;
            match m24 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    true
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C11 => {
            let m25 = v1;
            match m25 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    true
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C12 => {
            let m26 = v1;
            match m26 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    true
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C13 => {
            let m27 = v1;
            match m27 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    true
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C14 => {
            let m28 = v1;
            match m28 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    true
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C15 => {
            let m29 = v1;
            match m29 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    true
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C16 => {
            let m30 = v1;
            match m30 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    true
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C17 => {
            let m31 = v1;
            match m31 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    true
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C18 => {
            let m32 = v1;
            match m32 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    true
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C19 => {
            let m33 = v1;
            match m33 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    true
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C20 => {
            let m34 = v1;
            match m34 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    true
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C21 => {
            let m35 = v1;
            match m35 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    true
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C22 => {
            let m36 = v1;
            match m36 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    true
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C23 => {
            let m37 = v1;
            match m37 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    true
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C24 => {
            let m38 = v1;
            match m38 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    true
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C25 => {
            let m39 = v1;
            match m39 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    true
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C26 => {
            let m40 = v1;
            match m40 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    true
                }
                Adt20::C27 => {
                    false
                }
            }
        }
        Adt20::C27 => {
            let m41 = v1;
            match m41 {
                Adt20::C0 => {
                    false
                }
                Adt20::C1 => {
                    false
                }
                Adt20::C2 => {
                    false
                }
                Adt20::C3 => {
                    false
                }
                Adt20::C4 => {
                    false
                }
                Adt20::C5 => {
                    false
                }
                Adt20::C6 => {
                    false
                }
                Adt20::C7 => {
                    false
                }
                Adt20::C8 => {
                    false
                }
                Adt20::C9 => {
                    false
                }
                Adt20::C10 => {
                    false
                }
                Adt20::C11 => {
                    false
                }
                Adt20::C12 => {
                    false
                }
                Adt20::C13 => {
                    false
                }
                Adt20::C14 => {
                    false
                }
                Adt20::C15 => {
                    false
                }
                Adt20::C16 => {
                    false
                }
                Adt20::C17 => {
                    false
                }
                Adt20::C18 => {
                    false
                }
                Adt20::C19 => {
                    false
                }
                Adt20::C20 => {
                    false
                }
                Adt20::C21 => {
                    false
                }
                Adt20::C22 => {
                    false
                }
                Adt20::C23 => {
                    false
                }
                Adt20::C24 => {
                    false
                }
                Adt20::C25 => {
                    false
                }
                Adt20::C26 => {
                    false
                }
                Adt20::C27 => {
                    true
                }
            }
        }
    }
}

pub fn f5(v0: Adt19) -> Adt20 {
    let m42 = v0;
    match m42 {
        Adt19::C0(_, v2, _) => {
            v2
        }
    }
}

pub fn f6(v0: Adt19, v1: Str) -> bool {
    let v2: Adt17 = f12(v0);
    let m43 = v2;
    match m43 {
        Adt17::C0(_) => {
            false
        }
        Adt17::C1(_) => {
            false
        }
        Adt17::C2(_) => {
            false
        }
        Adt17::C3(_) => {
            false
        }
        Adt17::C4(_) => {
            false
        }
        Adt17::C5(_) => {
            false
        }
        Adt17::C6(_) => {
            false
        }
        Adt17::C7(_) => {
            false
        }
        Adt17::C8(_) => {
            false
        }
        Adt17::C9(_) => {
            false
        }
        Adt17::C10(_) => {
            false
        }
        Adt17::C11(_) => {
            false
        }
        Adt17::C12(_) => {
            false
        }
        Adt17::C13(_) => {
            false
        }
        Adt17::C14(_) => {
            false
        }
        Adt17::C15(_) => {
            false
        }
        Adt17::C16(_) => {
            false
        }
        Adt17::C17(_) => {
            false
        }
        Adt17::C18(_) => {
            false
        }
        Adt17::C19(_) => {
            false
        }
        Adt17::C20(v23) => {
            f11(v23, v1)
        }
        Adt17::C21(_) => {
            false
        }
        Adt17::C22(_) => {
            false
        }
        Adt17::C23(_) => {
            false
        }
        Adt17::C24(_) => {
            false
        }
        Adt17::C25(_) => {
            false
        }
        Adt17::C26(_) => {
            false
        }
        Adt17::C27(_) => {
            false
        }
        Adt17::C28(_) => {
            false
        }
    }
}

pub fn f7(p48: Adt17) -> Option<u64> {
    let m47 = p48;
    {
        let mut m47 = m47;
        loop {
            let step = {
                let v0 = m47;
                let m44 = v0;
                match m44 {
                    Adt17::C0(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C1(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C2(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C3(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C4(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C5(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C6(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C7(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C8(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C9(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C10(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C11(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C12(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C13(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C14(v15) => {
                        let m45 = v15;
                        match m45 {
                            Adt15::C0(_) => {
                                Err::<Adt17, Option<u64>>(None::<u64>)
                            }
                            Adt15::C1(v17, _) => {
                                Err::<Adt17, Option<u64>>(v17)
                            }
                            Adt15::C2(_) => {
                                Err::<Adt17, Option<u64>>(None::<u64>)
                            }
                            Adt15::C3(_) => {
                                Err::<Adt17, Option<u64>>(None::<u64>)
                            }
                            Adt15::C4(_) => {
                                Err::<Adt17, Option<u64>>(None::<u64>)
                            }
                            Adt15::C5(_) => {
                                Err::<Adt17, Option<u64>>(None::<u64>)
                            }
                            Adt15::C6 => {
                                Err::<Adt17, Option<u64>>(None::<u64>)
                            }
                        }
                    }
                    Adt17::C15(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C16(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C17(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C18(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C19(r46) => {
                        let v27 = (*r46).clone();
                        Ok::<Adt17, Option<u64>>(v27)
                    }
                    Adt17::C20(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C21(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C22(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C23(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C24(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C25(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C26(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C27(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                    Adt17::C28(_) => {
                        Err::<Adt17, Option<u64>>(None::<u64>)
                    }
                }
            };
            match step {
                Ok(next) => { m47 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f8(v0: Adt19) -> Adt17 {
    let m49 = v0;
    match m49 {
        Adt19::C0(_, _, r50) => {
            (*r50).clone()
        }
    }
}

pub fn f9(v0: Adt19, v1: Str) -> bool {
    let v2: Adt17 = f12(v0);
    let m51 = v2;
    match m51 {
        Adt17::C0(_) => {
            false
        }
        Adt17::C1(_) => {
            false
        }
        Adt17::C2(_) => {
            false
        }
        Adt17::C3(_) => {
            false
        }
        Adt17::C4(_) => {
            false
        }
        Adt17::C5(_) => {
            false
        }
        Adt17::C6(_) => {
            false
        }
        Adt17::C7(_) => {
            false
        }
        Adt17::C8(_) => {
            false
        }
        Adt17::C9(_) => {
            false
        }
        Adt17::C10(_) => {
            false
        }
        Adt17::C11(_) => {
            false
        }
        Adt17::C12(_) => {
            false
        }
        Adt17::C13(_) => {
            false
        }
        Adt17::C14(_) => {
            false
        }
        Adt17::C15(_) => {
            false
        }
        Adt17::C16(_) => {
            false
        }
        Adt17::C17(_) => {
            false
        }
        Adt17::C18(_) => {
            false
        }
        Adt17::C19(_) => {
            false
        }
        Adt17::C20(v23) => {
            f11(v23, v1)
        }
        Adt17::C21(_) => {
            false
        }
        Adt17::C22(_) => {
            false
        }
        Adt17::C23(_) => {
            false
        }
        Adt17::C24(_) => {
            false
        }
        Adt17::C25(_) => {
            false
        }
        Adt17::C26(_) => {
            false
        }
        Adt17::C27(_) => {
            false
        }
        Adt17::C28(_) => {
            false
        }
    }
}

pub fn f10(v0: Adt18) -> Adt17 {
    let m52 = v0;
    match m52 {
        Adt18::C0(r53, _) => {
            (*r53).clone()
        }
    }
}

pub fn f11(v0: Adt7, v1: Str) -> bool {
    let m54 = f13(v0);
    match m54 {
        None => {
            false
        }
        Some(v2) => {
            let a55 = v2;
            let a56 = v1;
            equal(a55, a56)
        }
    }
}

pub fn f12(v0: Adt19) -> Adt17 {
    let m57 = v0;
    match m57 {
        Adt19::C0(r58, _, _) => {
            (*r58).clone()
        }
    }
}

pub fn f13(v0: Adt7) -> Option<Str> {
    let a62 = {
        let a60 = {
            let a59 = f14(v0.clone());
            length_list(a59)
        };
        let a61 = 1u64;
        nat_eq(a60, a61)
    };
    if bool_not(a62) {
        None::<Str>
    } else {
        let m65 = {
            let a63 = f14(v0);
            let a64 = 0u64;
            index_list(a63, a64)
        };
        match m65 {
            None => {
                None::<Str>
            }
            Some(v1) => {
                if f15(v1.clone()) {
                    Some(f16(v1))
                } else {
                    None::<Str>
                }
            }
        }
    }
}

pub fn f14(v0: Adt7) -> List<Adt8> {
    let m66 = v0;
    match m66 {
        Adt7::C0(v1, _) => {
            v1
        }
    }
}

pub fn f15(v0: Adt8) -> bool {
    let m67 = f17(v0);
    match m67 {
        Adt9::C0 => {
            true
        }
        Adt9::C1(_) => {
            false
        }
        Adt9::C2 => {
            false
        }
    }
}

pub fn f16(v0: Adt8) -> Str {
    let m68 = v0;
    match m68 {
        Adt8::C0(v1, _) => {
            v1
        }
    }
}

pub fn f17(v0: Adt8) -> Adt9 {
    let m69 = v0;
    match m69 {
        Adt8::C0(_, v2) => {
            v2
        }
    }
}

pub fn run(p0: Adt0, p1: Str) -> Option<u64> {
    f0(p0, p1)
}
