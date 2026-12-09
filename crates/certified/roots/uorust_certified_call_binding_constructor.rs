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
    C0(Str, Adt1, Str, Option<Str>),
}

#[derive(Clone)]
pub enum Adt1 {
    C0,
    C1,
    C2(Option<u64>),
    C3(u64),
    C4(Adt2),
    C5(Option<u64>),
    C6,
    C7,
    C8(Option<u64>),
    C9,
    C10,
    C11,
    C12,
    C13,
    C14(Str),
    C15(std::rc::Rc<Adt1>),
    C16(std::rc::Rc<Adt1>, std::rc::Rc<Adt1>),
    C17(std::rc::Rc<Adt1>),
    C18(List<Adt1>),
    C19(List<Adt1>),
    C20(std::rc::Rc<Adt1>, std::rc::Rc<Adt1>, bool),
    C21(std::rc::Rc<Adt1>, bool),
    C22(List<Adt1>, std::rc::Rc<Adt1>),
    C23(Str),
}

#[derive(Clone)]
pub enum Adt2 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Adt3 {
    C0(Str, Str),
}

pub fn f0(v0: Adt0) -> R<Option<Adt3>> {
    let m2 = match v0.clone() {
        Adt0::C0(_, _, _, h1) => {
            h1
        }
    };
    match m2 {
        None => {
            Ok(None::<Adt3>)
        }
        Some(v1) => {
            let v2: Str = f1(match v0.clone() {
                Adt0::C0(_, h3, _, _) => {
                    h3
                }
            })?;
            Ok(Some(Adt3::C0({
                let a9 = {
                    let a7 = List::cons(Str::lit("(ctor "), List::cons(v1.clone(), List::cons(Str::lit(".Bound ["), List::<Str>::nil())));
                    let a8 = {
                        let a5 = List::cons(v2.clone(), List::cons(Str::lit("] "), List::<Str>::nil()));
                        let a6 = List::cons(match v0.clone() {
                            Adt0::C0(_, _, h4, _) => {
                                h4
                            }
                        }, List::cons(Str::lit(")"), List::<Str>::nil()));
                        append_list(a5, a6)
                    };
                    append_list(a7, a8)
                };
                let a10 = Str::lit("");
                join(a9, a10)
            }, {
                let a16 = {
                    let a14 = List::cons(Str::lit("(ctor "), List::cons(v1, List::cons(Str::lit(".Bound ["), List::<Str>::nil())));
                    let a15 = {
                        let a12 = List::cons(v2, List::cons(Str::lit("] "), List::<Str>::nil()));
                        let a13 = List::cons(match v0 {
                            Adt0::C0(h11, _, _, _) => {
                                h11
                            }
                        }, List::cons(Str::lit(")"), List::<Str>::nil()));
                        append_list(a12, a13)
                    };
                    append_list(a14, a15)
                };
                let a17 = Str::lit("");
                join(a16, a17)
            })))
        }
    }
}

pub fn f1(v0: Adt1) -> R<Str> {
    let m18 = v0;
    match m18 {
        Adt1::C0 => {
            Ok(Str::lit("Unit"))
        }
        Adt1::C1 => {
            Ok(Str::lit("Bool"))
        }
        Adt1::C2(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt1::C3(_) => {
            Ok(Str::lit("Int64"))
        }
        Adt1::C4(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt1::C5(_) => {
            Ok(Str::lit("Int"))
        }
        Adt1::C6 => {
            Ok(Str::lit("Int"))
        }
        Adt1::C7 => {
            Ok(Str::lit("(Int * Int)"))
        }
        Adt1::C8(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt1::C9 => {
            Ok(Str::lit("String"))
        }
        Adt1::C10 => {
            Ok(Str::lit("String"))
        }
        Adt1::C11 => {
            Ok(Str::lit("Nat"))
        }
        Adt1::C12 => {
            let a19 = List::cons(f2(), List::cons(Str::lit("::ParseIntError"), List::<Str>::nil()));
            let a20 = Str::lit("");
            Ok(join(a19, a20))
        }
        Adt1::C13 => {
            let a21 = List::cons(f2(), List::cons(Str::lit("::FilePath"), List::<Str>::nil()));
            let a22 = Str::lit("");
            Ok(join(a21, a22))
        }
        Adt1::C14(v6) => {
            Ok(v6)
        }
        Adt1::C15(r67) => {
            let v7 = (*r67).clone();
            let a25 = {
                let a23 = List::cons(Str::lit("(Option "), List::<Str>::nil());
                let a24 = List::cons(f1(v7)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a23, a24)
            };
            let a26 = Str::lit("");
            Ok(join(a25, a26))
        }
        Adt1::C16(r68, r69) => {
            let v8 = (*r68).clone();
            let v9 = (*r69).clone();
            let a29 = {
                let a27 = List::cons(Str::lit("(Result "), List::cons(f1(v8)?, List::<Str>::nil()));
                let a28 = List::cons(Str::lit(" "), List::cons(f1(v9)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a27, a28)
            };
            let a30 = Str::lit("");
            Ok(join(a29, a30))
        }
        Adt1::C17(r70) => {
            let v10 = (*r70).clone();
            let a33 = {
                let a31 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a32 = List::cons(f1(v10)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a31, a32)
            };
            let a34 = Str::lit("");
            Ok(join(a33, a34))
        }
        Adt1::C18(v11) => {
            let a37 = List::cons(Str::lit("Tuple"), List::cons({
                let a35 = f3(v11)?;
                let a36 = Str::lit("");
                join(a35, a36)
            }, List::<Str>::nil()));
            let a38 = Str::lit("");
            Ok(join(a37, a38))
        }
        Adt1::C19(v12) => {
            Ok(f4(f5(v12)?))
        }
        Adt1::C20(r71, r72, _) => {
            let v13 = (*r71).clone();
            let v14 = (*r72).clone();
            let a42 = {
                let a40 = {
                    let a39 = f6(v13.clone());
                    length_list(a39)
                };
                let a41 = 0u64;
                nat_eq(a40, a41)
            };
            if if bool_not(a42) {
                true
            } else {
                let a46 = {
                    let a44 = {
                        let a43 = f6(v14.clone());
                        length_list(a43)
                    };
                    let a45 = 0u64;
                    nat_eq(a44, a45)
                };
                bool_not(a46)
            } {
                let a49 = {
                    let a47 = List::cons(Str::lit("(List ("), List::cons(f1(v13)?, List::<Str>::nil()));
                    let a48 = List::cons(Str::lit(" * "), List::cons(f1(v14)?, List::cons(Str::lit("))"), List::<Str>::nil())));
                    append_list(a47, a48)
                };
                let a50 = Str::lit("");
                Ok(join(a49, a50))
            } else {
                let a53 = {
                    let a51 = List::cons(Str::lit("(List Tuple"), List::cons(f7(v13)?, List::<Str>::nil()));
                    let a52 = List::cons(f7(v14)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                    append_list(a51, a52)
                };
                let a54 = Str::lit("");
                Ok(join(a53, a54))
            }
        }
        Adt1::C21(r73, _) => {
            let v16 = (*r73).clone();
            let a57 = {
                let a55 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a56 = List::cons(f1(v16)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a55, a56)
            };
            let a58 = Str::lit("");
            Ok(join(a57, a58))
        }
        Adt1::C22(v18, r74) => {
            let v19 = (*r74).clone();
            let a63 = {
                let a61 = List::cons(Str::lit("(Fn ("), List::cons({
                    let a59 = f8(v18)?;
                    let a60 = Str::lit(" ");
                    join(a59, a60)
                }, List::<Str>::nil()));
                let a62 = List::cons(Str::lit(") "), List::cons(f1(v19)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a61, a62)
            };
            let a64 = Str::lit("");
            Ok(join(a63, a64))
        }
        Adt1::C23(v20) => {
            let a65 = List::cons(Str::lit("'"), List::cons(v20, List::<Str>::nil()));
            let a66 = Str::lit("");
            Ok(join(a65, a66))
        }
    }
}

pub fn f2() -> Str {
    Str::lit("Prelude")
}

pub fn f3(v0: List<Adt1>) -> R<List<Str>> {
    let m75 = v0;
    match m75.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f3(v2)?))
        }
    }
}

pub fn f4(v0: List<Str>) -> Str {
    let m76 = v0;
    match m76.uncons() {
        None => {
            Str::lit("Unit")
        }
        Some((v1, v2)) => {
            let m77 = v2.clone();
            match m77.uncons() {
                None => {
                    v1
                }
                Some((_, _)) => {
                    let a80 = {
                        let a78 = List::cons(Str::lit("("), List::cons(v1, List::<Str>::nil()));
                        let a79 = List::cons(Str::lit(" * "), List::cons(f4(v2), List::cons(Str::lit(")"), List::<Str>::nil())));
                        append_list(a78, a79)
                    };
                    let a81 = Str::lit("");
                    join(a80, a81)
                }
            }
        }
    }
}

pub fn f5(v0: List<Adt1>) -> R<List<Str>> {
    let m82 = v0;
    match m82.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f1(v1)?, f5(v2)?))
        }
    }
}

pub fn f6(v0: Adt1) -> List<Str> {
    let m83 = v0;
    match m83 {
        Adt1::C0 => {
            List::<Str>::nil()
        }
        Adt1::C1 => {
            List::<Str>::nil()
        }
        Adt1::C2(_) => {
            List::<Str>::nil()
        }
        Adt1::C3(_) => {
            List::<Str>::nil()
        }
        Adt1::C4(_) => {
            List::<Str>::nil()
        }
        Adt1::C5(_) => {
            List::<Str>::nil()
        }
        Adt1::C6 => {
            List::<Str>::nil()
        }
        Adt1::C7 => {
            List::<Str>::nil()
        }
        Adt1::C8(_) => {
            List::<Str>::nil()
        }
        Adt1::C9 => {
            List::<Str>::nil()
        }
        Adt1::C10 => {
            List::<Str>::nil()
        }
        Adt1::C11 => {
            List::<Str>::nil()
        }
        Adt1::C12 => {
            List::<Str>::nil()
        }
        Adt1::C13 => {
            List::<Str>::nil()
        }
        Adt1::C14(_) => {
            List::<Str>::nil()
        }
        Adt1::C15(r84) => {
            let v7 = (*r84).clone();
            f6(v7)
        }
        Adt1::C16(r85, r86) => {
            let v8 = (*r85).clone();
            let v9 = (*r86).clone();
            let v10: List<Str> = f6(v8);
            let v11: List<Str> = f9(f6(v9), v10);
            v11
        }
        Adt1::C17(r87) => {
            let v12 = (*r87).clone();
            f6(v12)
        }
        Adt1::C18(v13) => {
            let v14: List<Str> = List::<Str>::nil();
            let v15: List<Str> = f10(v13, v14);
            v15
        }
        Adt1::C19(v16) => {
            let v17: List<Str> = List::<Str>::nil();
            let v18: List<Str> = f11(v16, v17);
            v18
        }
        Adt1::C20(r88, r89, _) => {
            let v19 = (*r88).clone();
            let v20 = (*r89).clone();
            let v22: List<Str> = f6(v19);
            let v23: List<Str> = f12(f6(v20), v22);
            v23
        }
        Adt1::C21(r90, _) => {
            let v24 = (*r90).clone();
            f6(v24)
        }
        Adt1::C22(v26, r91) => {
            let v27 = (*r91).clone();
            let v28: List<Str> = f6(v27);
            let v29: List<Str> = f13(v26, v28);
            v29
        }
        Adt1::C23(v30) => {
            f14(List::cons(v30, List::<Str>::nil()), List::<Str>::nil())
        }
    }
}

pub fn f7(v0: Adt1) -> R<Str> {
    let m92 = v0;
    match m92 {
        Adt1::C0 => {
            Ok(Str::lit("Unit"))
        }
        Adt1::C1 => {
            Ok(Str::lit("Bool"))
        }
        Adt1::C2(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt1::C3(_) => {
            Ok(Str::lit("Int"))
        }
        Adt1::C4(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt1::C5(_) => {
            Ok(f15())
        }
        Adt1::C6 => {
            Ok(f15())
        }
        Adt1::C7 => {
            let a95 = {
                let a93 = List::cons(Str::lit("Pair"), List::<Str>::nil());
                let a94 = List::cons(f15(), List::cons(f15(), List::<Str>::nil()));
                append_list(a93, a94)
            };
            let a96 = Str::lit("");
            Ok(join(a95, a96))
        }
        Adt1::C8(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt1::C9 => {
            Ok(Str::lit("String"))
        }
        Adt1::C10 => {
            Ok(Str::lit("String"))
        }
        Adt1::C11 => {
            Ok(Str::lit("Nat"))
        }
        Adt1::C12 => {
            Ok(Str::lit("ParseIntError"))
        }
        Adt1::C13 => {
            Ok(Str::lit("FilePath"))
        }
        Adt1::C14(v6) => {
            if f16(v6.clone(), Str::lit("::"))? {
                let a97 = List::cons(Str::lit("__Qualified"), List::cons(f17(f18(v6)?), List::<Str>::nil()));
                let a98 = Str::lit("");
                Ok(join(a97, a98))
            } else {
                Ok(v6)
            }
        }
        Adt1::C15(r139) => {
            let v7 = (*r139).clone();
            let a99 = List::cons(Str::lit("Option"), List::cons(f7(v7)?, List::<Str>::nil()));
            let a100 = Str::lit("");
            Ok(join(a99, a100))
        }
        Adt1::C16(r140, r141) => {
            let v8 = (*r140).clone();
            let v9 = (*r141).clone();
            let a103 = {
                let a101 = List::cons(Str::lit("Result"), List::<Str>::nil());
                let a102 = List::cons(f7(v8)?, List::cons(f7(v9)?, List::<Str>::nil()));
                append_list(a101, a102)
            };
            let a104 = Str::lit("");
            Ok(join(a103, a104))
        }
        Adt1::C17(r142) => {
            let v10 = (*r142).clone();
            let a105 = List::cons(Str::lit("List"), List::cons(f7(v10)?, List::<Str>::nil()));
            let a106 = Str::lit("");
            Ok(join(a105, a106))
        }
        Adt1::C18(v11) => {
            let a109 = List::cons(Str::lit("Tuple"), List::cons({
                let a107 = f19(v11)?;
                let a108 = Str::lit("");
                join(a107, a108)
            }, List::<Str>::nil()));
            let a110 = Str::lit("");
            Ok(join(a109, a110))
        }
        Adt1::C19(v12) => {
            let a113 = List::cons(Str::lit("Pair"), List::cons({
                let a111 = f20(v12)?;
                let a112 = Str::lit("");
                join(a111, a112)
            }, List::<Str>::nil()));
            let a114 = Str::lit("");
            Ok(join(a113, a114))
        }
        Adt1::C20(r143, r144, _) => {
            let v13 = (*r143).clone();
            let v14 = (*r144).clone();
            let a118 = {
                let a116 = {
                    let a115 = f6(v13.clone());
                    length_list(a115)
                };
                let a117 = 0u64;
                nat_eq(a116, a117)
            };
            if if bool_not(a118) {
                true
            } else {
                let a122 = {
                    let a120 = {
                        let a119 = f6(v14.clone());
                        length_list(a119)
                    };
                    let a121 = 0u64;
                    nat_eq(a120, a121)
                };
                bool_not(a122)
            } {
                let a125 = {
                    let a123 = List::cons(Str::lit("ListPair"), List::<Str>::nil());
                    let a124 = List::cons(f7(v13)?, List::cons(f7(v14)?, List::<Str>::nil()));
                    append_list(a123, a124)
                };
                let a126 = Str::lit("");
                Ok(join(a125, a126))
            } else {
                let a129 = {
                    let a127 = List::cons(Str::lit("ListTuple"), List::<Str>::nil());
                    let a128 = List::cons(f7(v13)?, List::cons(f7(v14)?, List::<Str>::nil()));
                    append_list(a127, a128)
                };
                let a130 = Str::lit("");
                Ok(join(a129, a130))
            }
        }
        Adt1::C21(r145, _) => {
            let v16 = (*r145).clone();
            let a131 = List::cons(Str::lit("List"), List::cons(f7(v16)?, List::<Str>::nil()));
            let a132 = Str::lit("");
            Ok(join(a131, a132))
        }
        Adt1::C22(v18, r146) => {
            let v19 = (*r146).clone();
            let a137 = {
                let a135 = List::cons(Str::lit("Fn"), List::cons({
                    let a133 = f21(v18)?;
                    let a134 = Str::lit("");
                    join(a133, a134)
                }, List::<Str>::nil()));
                let a136 = List::cons(Str::lit("To"), List::cons(f7(v19)?, List::<Str>::nil()));
                append_list(a135, a136)
            };
            let a138 = Str::lit("");
            Ok(join(a137, a138))
        }
        Adt1::C23(v20) => {
            Ok(v20)
        }
    }
}

pub fn f8(v0: List<Adt1>) -> R<List<Str>> {
    let m147 = v0;
    match m147.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f1(v1)?, f8(v2)?))
        }
    }
}

pub fn f9(p150: List<Str>, p151: List<Str>) -> List<Str> {
    let m149 = (p150, p151);
    {
        let mut m149 = m149;
        loop {
            let step = {
                let (v0, v1) = m149;
                let m148 = v0;
                match m148.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f22(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m149 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f10(p154: List<Adt1>, p155: List<Str>) -> List<Str> {
    let m153 = (p154, p155);
    {
        let mut m153 = m153;
        loop {
            let step = {
                let (v0, v1) = m153;
                let m152 = v0;
                match m152.uncons() {
                    None => {
                        Err::<(List<Adt1>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f23(f6(v2), v1);
                        Ok::<(List<Adt1>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m153 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f11(p158: List<Adt1>, p159: List<Str>) -> List<Str> {
    let m157 = (p158, p159);
    {
        let mut m157 = m157;
        loop {
            let step = {
                let (v0, v1) = m157;
                let m156 = v0;
                match m156.uncons() {
                    None => {
                        Err::<(List<Adt1>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f24(f6(v2), v1);
                        Ok::<(List<Adt1>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m157 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f12(p162: List<Str>, p163: List<Str>) -> List<Str> {
    let m161 = (p162, p163);
    {
        let mut m161 = m161;
        loop {
            let step = {
                let (v0, v1) = m161;
                let m160 = v0;
                match m160.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f25(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m161 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f13(p166: List<Adt1>, p167: List<Str>) -> List<Str> {
    let m165 = (p166, p167);
    {
        let mut m165 = m165;
        loop {
            let step = {
                let (v0, v1) = m165;
                let m164 = v0;
                match m164.uncons() {
                    None => {
                        Err::<(List<Adt1>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f26(f6(v2), v1);
                        Ok::<(List<Adt1>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m165 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f14(p170: List<Str>, p171: List<Str>) -> List<Str> {
    let m169 = (p170, p171);
    {
        let mut m169 = m169;
        loop {
            let step = {
                let (v0, v1) = m169;
                let m168 = v0;
                match m168.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f27(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m169 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f15() -> Str {
    Str::lit("LexLeanInt")
}

pub fn f16(v0: Str, v1: Str) -> R<bool> {
    let m172 = f28(v0, v1)?;
    match m172 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f17(v0: List<u64>) -> Str {
    let m174 = {
        let a173 = f29(v0);
        utf8_decode(a173)
    };
    match m174 {
        None => {
            Str::lit("")
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f18(v0: Str) -> R<List<u64>> {
    let v1: Bytes = {
        let a175 = v0;
        utf8_encode(a175)
    };
    f30({
        let a176 = v1.clone();
        length_bytes(a176)
    }, v1, 0u64)
}

pub fn f19(v0: List<Adt1>) -> R<List<Str>> {
    let m177 = v0;
    match m177.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f19(v2)?))
        }
    }
}

pub fn f20(v0: List<Adt1>) -> R<List<Str>> {
    let m178 = v0;
    match m178.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f20(v2)?))
        }
    }
}

pub fn f21(v0: List<Adt1>) -> R<List<Str>> {
    let m179 = v0;
    match m179.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f21(v2)?))
        }
    }
}

pub fn f22(v0: List<Str>, v1: Str) -> List<Str> {
    let m180 = v0;
    match m180.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a181 = v1.clone();
            let a182 = v2.clone();
            if equal(a181, a182) {
                List::cons(v2, v3)
            } else {
                let m185 = {
                    let a183 = v1.clone();
                    let a184 = v2.clone();
                    compare(a183, a184)
                };
                if match m185 {
                    Ordering::Less => {
                        true
                    }
                    Ordering::Equal => {
                        false
                    }
                    Ordering::Greater => {
                        false
                    }
                } {
                    List::cons(v1, List::cons(v2, v3))
                } else {
                    List::cons(v2, f22(v3, v1))
                }
            }
        }
    }
}

pub fn f23(p188: List<Str>, p189: List<Str>) -> List<Str> {
    let m187 = (p188, p189);
    {
        let mut m187 = m187;
        loop {
            let step = {
                let (v0, v1) = m187;
                let m186 = v0;
                match m186.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f31(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m187 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f24(p192: List<Str>, p193: List<Str>) -> List<Str> {
    let m191 = (p192, p193);
    {
        let mut m191 = m191;
        loop {
            let step = {
                let (v0, v1) = m191;
                let m190 = v0;
                match m190.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f32(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m191 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f25(v0: List<Str>, v1: Str) -> List<Str> {
    let m194 = v0;
    match m194.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a195 = v1.clone();
            let a196 = v2.clone();
            if equal(a195, a196) {
                List::cons(v2, v3)
            } else {
                let m199 = {
                    let a197 = v1.clone();
                    let a198 = v2.clone();
                    compare(a197, a198)
                };
                if match m199 {
                    Ordering::Less => {
                        true
                    }
                    Ordering::Equal => {
                        false
                    }
                    Ordering::Greater => {
                        false
                    }
                } {
                    List::cons(v1, List::cons(v2, v3))
                } else {
                    List::cons(v2, f25(v3, v1))
                }
            }
        }
    }
}

pub fn f26(p202: List<Str>, p203: List<Str>) -> List<Str> {
    let m201 = (p202, p203);
    {
        let mut m201 = m201;
        loop {
            let step = {
                let (v0, v1) = m201;
                let m200 = v0;
                match m200.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f33(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m201 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f27(v0: List<Str>, v1: Str) -> List<Str> {
    let m204 = v0;
    match m204.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a205 = v1.clone();
            let a206 = v2.clone();
            if equal(a205, a206) {
                List::cons(v2, v3)
            } else {
                let m209 = {
                    let a207 = v1.clone();
                    let a208 = v2.clone();
                    compare(a207, a208)
                };
                if match m209 {
                    Ordering::Less => {
                        true
                    }
                    Ordering::Equal => {
                        false
                    }
                    Ordering::Greater => {
                        false
                    }
                } {
                    List::cons(v1, List::cons(v2, v3))
                } else {
                    List::cons(v2, f27(v3, v1))
                }
            }
        }
    }
}

pub fn f28(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a210 = v0;
        utf8_encode(a210)
    };
    f34({
        let a212 = {
            let a211 = v2.clone();
            length_bytes(a211)
        };
        let a213 = 1u64;
        nat_add(a212, a213)?
    }, v2, {
        let a214 = v1;
        utf8_encode(a214)
    }, 0u64)
}

pub fn f29(v0: List<u64>) -> Bytes {
    let m215 = v0;
    match m215.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, v2)) => {
            let a224 = {
                let a222 = f35({
                    let a216 = v1;
                    let a217 = 16u64;
                    let a218 = 0u64;
                    nat_quot(a216, a217, a218)
                });
                let a223 = f35({
                    let a219 = v1;
                    let a220 = 16u64;
                    let a221 = 0u64;
                    nat_rem(a219, a220, a221)
                });
                append_bytes(a222, a223)
            };
            let a225 = f29(v2);
            append_bytes(a224, a225)
        }
    }
}

pub fn f30(v0: u64, v1: Bytes, v2: u64) -> R<List<u64>> {
    let m226 = v0;
    if m226 == 0 {
        Ok(List::<u64>::nil())
    } else {
        let v3 = m226 - 1;
        let m229 = {
            let a227 = v1.clone();
            let a228 = v2;
            index_bytes(a227, a228)
        };
        match m229 {
            None => {
                Ok(List::<u64>::nil())
            }
            Some(v4) => {
                Ok(List::cons({
                    let v5: u8 = v4;
                    let a274 = {
                        let a250 = {
                            let a238 = {
                                let a232 = {
                                    let a230 = v5;
                                    let a231 = 128u8;
                                    fixed_u8::bit_and(a230, a231)
                                };
                                let a233 = 128u8;
                                if equal(a232, a233) {
                                    128u64
                                } else {
                                    0u64
                                }
                            };
                            let a239 = {
                                let a236 = {
                                    let a234 = v5;
                                    let a235 = 64u8;
                                    fixed_u8::bit_and(a234, a235)
                                };
                                let a237 = 64u8;
                                if equal(a236, a237) {
                                    64u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a238, a239)?
                        };
                        let a251 = {
                            let a248 = {
                                let a242 = {
                                    let a240 = v5;
                                    let a241 = 32u8;
                                    fixed_u8::bit_and(a240, a241)
                                };
                                let a243 = 32u8;
                                if equal(a242, a243) {
                                    32u64
                                } else {
                                    0u64
                                }
                            };
                            let a249 = {
                                let a246 = {
                                    let a244 = v5;
                                    let a245 = 16u8;
                                    fixed_u8::bit_and(a244, a245)
                                };
                                let a247 = 16u8;
                                if equal(a246, a247) {
                                    16u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a248, a249)?
                        };
                        nat_add(a250, a251)?
                    };
                    let a275 = {
                        let a272 = {
                            let a260 = {
                                let a254 = {
                                    let a252 = v5;
                                    let a253 = 8u8;
                                    fixed_u8::bit_and(a252, a253)
                                };
                                let a255 = 8u8;
                                if equal(a254, a255) {
                                    8u64
                                } else {
                                    0u64
                                }
                            };
                            let a261 = {
                                let a258 = {
                                    let a256 = v5;
                                    let a257 = 4u8;
                                    fixed_u8::bit_and(a256, a257)
                                };
                                let a259 = 4u8;
                                if equal(a258, a259) {
                                    4u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a260, a261)?
                        };
                        let a273 = {
                            let a270 = {
                                let a264 = {
                                    let a262 = v5;
                                    let a263 = 2u8;
                                    fixed_u8::bit_and(a262, a263)
                                };
                                let a265 = 2u8;
                                if equal(a264, a265) {
                                    2u64
                                } else {
                                    0u64
                                }
                            };
                            let a271 = {
                                let a268 = {
                                    let a266 = v5;
                                    let a267 = 1u8;
                                    fixed_u8::bit_and(a266, a267)
                                };
                                let a269 = 1u8;
                                if equal(a268, a269) {
                                    1u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a270, a271)?
                        };
                        nat_add(a272, a273)?
                    };
                    nat_add(a274, a275)?
                }, f30(v3, v1, {
                    let a276 = v2;
                    let a277 = 1u64;
                    nat_add(a276, a277)?
                })?))
            }
        }
    }
}

pub fn f31(v0: List<Str>, v1: Str) -> List<Str> {
    let m278 = v0;
    match m278.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a279 = v1.clone();
            let a280 = v2.clone();
            if equal(a279, a280) {
                List::cons(v2, v3)
            } else {
                let m283 = {
                    let a281 = v1.clone();
                    let a282 = v2.clone();
                    compare(a281, a282)
                };
                if match m283 {
                    Ordering::Less => {
                        true
                    }
                    Ordering::Equal => {
                        false
                    }
                    Ordering::Greater => {
                        false
                    }
                } {
                    List::cons(v1, List::cons(v2, v3))
                } else {
                    List::cons(v2, f31(v3, v1))
                }
            }
        }
    }
}

pub fn f32(v0: List<Str>, v1: Str) -> List<Str> {
    let m284 = v0;
    match m284.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a285 = v1.clone();
            let a286 = v2.clone();
            if equal(a285, a286) {
                List::cons(v2, v3)
            } else {
                let m289 = {
                    let a287 = v1.clone();
                    let a288 = v2.clone();
                    compare(a287, a288)
                };
                if match m289 {
                    Ordering::Less => {
                        true
                    }
                    Ordering::Equal => {
                        false
                    }
                    Ordering::Greater => {
                        false
                    }
                } {
                    List::cons(v1, List::cons(v2, v3))
                } else {
                    List::cons(v2, f32(v3, v1))
                }
            }
        }
    }
}

pub fn f33(v0: List<Str>, v1: Str) -> List<Str> {
    let m290 = v0;
    match m290.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a291 = v1.clone();
            let a292 = v2.clone();
            if equal(a291, a292) {
                List::cons(v2, v3)
            } else {
                let m295 = {
                    let a293 = v1.clone();
                    let a294 = v2.clone();
                    compare(a293, a294)
                };
                if match m295 {
                    Ordering::Less => {
                        true
                    }
                    Ordering::Equal => {
                        false
                    }
                    Ordering::Greater => {
                        false
                    }
                } {
                    List::cons(v1, List::cons(v2, v3))
                } else {
                    List::cons(v2, f33(v3, v1))
                }
            }
        }
    }
}

pub fn f34(p306: u64, v1: Bytes, v2: Bytes, p307: u64) -> R<Option<u64>> {
    let m305 = (p306, p307);
    {
        let mut m305 = m305;
        loop {
            let step = {
                let (v0, v3) = m305;
                let m296 = v0;
                if m296 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m296 - 1;
                    let a301 = {
                        let a297 = v1.clone();
                        length_bytes(a297)
                    };
                    let a302 = {
                        let a299 = v3;
                        let a300 = {
                            let a298 = v2.clone();
                            length_bytes(a298)
                        };
                        nat_add(a299, a300)?
                    };
                    if nat_lt(a301, a302) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f36(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a303 = v3;
                                let a304 = 1u64;
                                nat_add(a303, a304)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m305 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f35(v0: u64) -> Bytes {
    let m311 = {
        let a308 = Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]);
        let a309 = v0;
        let a310 = 1u64;
        slice_bytes(a308, a309, a310)
    };
    match m311 {
        None => {
            Bytes::lit(&[])
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f36(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m316 = {
        let a313 = v0;
        let a314 = v1;
        let a315 = {
            let a312 = v2.clone();
            length_bytes(a312)
        };
        slice_bytes(a313, a314, a315)
    };
    match m316 {
        None => {
            false
        }
        Some(v3) => {
            let a317 = v3;
            let a318 = v2;
            equal(a317, a318)
        }
    }
}

pub fn run(p0: Adt0) -> R<Option<Adt3>> {
    f0(p0)
}
