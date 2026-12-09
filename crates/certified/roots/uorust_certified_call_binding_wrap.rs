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
    C0(Str),
    C1(Str, List<Adt4>),
    C2(std::rc::Rc<Adt3>, std::rc::Rc<Adt3>, std::rc::Rc<Adt3>),
    C3(Str, Str, std::rc::Rc<Adt3>, std::rc::Rc<Adt3>),
}

#[derive(Clone)]
pub enum Adt4 {
    C0(Str, Adt3),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(Str, Str),
}

pub fn f0(v0: Adt0, v1: Adt3) -> R<Adt3> {
    let m1 = f1(v0.clone())?;
    match m1 {
        None => {
            Ok(Adt3::C3(match v0.clone() {
                Adt0::C0(h2, _, _, _) => {
                    h2
                }
            }, f2(match v0.clone() {
                Adt0::C0(_, h3, _, _) => {
                    h3
                }
            })?, std::rc::Rc::new(Adt3::C0(match v0 {
                Adt0::C0(_, _, h4, _) => {
                    h4
                }
            })), std::rc::Rc::new(v1)))
        }
        Some(v2) => {
            let v3: Str = match v2 {
                Adt5::C0(h5, _) => {
                    h5
                }
            };
            Ok(Adt3::C1(v3, List::cons(Adt4::C0({
                let a9 = {
                    let a7 = List::cons(f3(v0.clone()), List::<Str>::nil());
                    let a8 = List::cons(Str::lit(".Bound "), List::cons(match v0 {
                        Adt0::C0(h6, _, _, _) => {
                            h6
                        }
                    }, List::<Str>::nil()));
                    append_list(a7, a8)
                };
                let a10 = Str::lit("");
                join(a9, a10)
            }, v1), List::<Adt4>::nil())))
        }
    }
}

pub fn f1(v0: Adt0) -> R<Option<Adt5>> {
    let m12 = match v0.clone() {
        Adt0::C0(_, _, _, h11) => {
            h11
        }
    };
    match m12 {
        None => {
            Ok(None::<Adt5>)
        }
        Some(v1) => {
            let v2: Str = f2(match v0.clone() {
                Adt0::C0(_, h13, _, _) => {
                    h13
                }
            })?;
            Ok(Some(Adt5::C0({
                let a19 = {
                    let a17 = List::cons(Str::lit("(ctor "), List::cons(v1.clone(), List::cons(Str::lit(".Bound ["), List::<Str>::nil())));
                    let a18 = {
                        let a15 = List::cons(v2.clone(), List::cons(Str::lit("] "), List::<Str>::nil()));
                        let a16 = List::cons(match v0.clone() {
                            Adt0::C0(_, _, h14, _) => {
                                h14
                            }
                        }, List::cons(Str::lit(")"), List::<Str>::nil()));
                        append_list(a15, a16)
                    };
                    append_list(a17, a18)
                };
                let a20 = Str::lit("");
                join(a19, a20)
            }, {
                let a26 = {
                    let a24 = List::cons(Str::lit("(ctor "), List::cons(v1, List::cons(Str::lit(".Bound ["), List::<Str>::nil())));
                    let a25 = {
                        let a22 = List::cons(v2, List::cons(Str::lit("] "), List::<Str>::nil()));
                        let a23 = List::cons(match v0 {
                            Adt0::C0(h21, _, _, _) => {
                                h21
                            }
                        }, List::cons(Str::lit(")"), List::<Str>::nil()));
                        append_list(a22, a23)
                    };
                    append_list(a24, a25)
                };
                let a27 = Str::lit("");
                join(a26, a27)
            })))
        }
    }
}

pub fn f2(v0: Adt1) -> R<Str> {
    let m28 = v0;
    match m28 {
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
            let a29 = List::cons(f4(), List::cons(Str::lit("::ParseIntError"), List::<Str>::nil()));
            let a30 = Str::lit("");
            Ok(join(a29, a30))
        }
        Adt1::C13 => {
            let a31 = List::cons(f4(), List::cons(Str::lit("::FilePath"), List::<Str>::nil()));
            let a32 = Str::lit("");
            Ok(join(a31, a32))
        }
        Adt1::C14(v6) => {
            Ok(v6)
        }
        Adt1::C15(r77) => {
            let v7 = (*r77).clone();
            let a35 = {
                let a33 = List::cons(Str::lit("(Option "), List::<Str>::nil());
                let a34 = List::cons(f2(v7)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a33, a34)
            };
            let a36 = Str::lit("");
            Ok(join(a35, a36))
        }
        Adt1::C16(r78, r79) => {
            let v8 = (*r78).clone();
            let v9 = (*r79).clone();
            let a39 = {
                let a37 = List::cons(Str::lit("(Result "), List::cons(f2(v8)?, List::<Str>::nil()));
                let a38 = List::cons(Str::lit(" "), List::cons(f2(v9)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a37, a38)
            };
            let a40 = Str::lit("");
            Ok(join(a39, a40))
        }
        Adt1::C17(r80) => {
            let v10 = (*r80).clone();
            let a43 = {
                let a41 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a42 = List::cons(f2(v10)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a41, a42)
            };
            let a44 = Str::lit("");
            Ok(join(a43, a44))
        }
        Adt1::C18(v11) => {
            let a47 = List::cons(Str::lit("Tuple"), List::cons({
                let a45 = f5(v11)?;
                let a46 = Str::lit("");
                join(a45, a46)
            }, List::<Str>::nil()));
            let a48 = Str::lit("");
            Ok(join(a47, a48))
        }
        Adt1::C19(v12) => {
            Ok(f6(f7(v12)?))
        }
        Adt1::C20(r81, r82, _) => {
            let v13 = (*r81).clone();
            let v14 = (*r82).clone();
            let a52 = {
                let a50 = {
                    let a49 = f8(v13.clone());
                    length_list(a49)
                };
                let a51 = 0u64;
                nat_eq(a50, a51)
            };
            if if bool_not(a52) {
                true
            } else {
                let a56 = {
                    let a54 = {
                        let a53 = f8(v14.clone());
                        length_list(a53)
                    };
                    let a55 = 0u64;
                    nat_eq(a54, a55)
                };
                bool_not(a56)
            } {
                let a59 = {
                    let a57 = List::cons(Str::lit("(List ("), List::cons(f2(v13)?, List::<Str>::nil()));
                    let a58 = List::cons(Str::lit(" * "), List::cons(f2(v14)?, List::cons(Str::lit("))"), List::<Str>::nil())));
                    append_list(a57, a58)
                };
                let a60 = Str::lit("");
                Ok(join(a59, a60))
            } else {
                let a63 = {
                    let a61 = List::cons(Str::lit("(List Tuple"), List::cons(f9(v13)?, List::<Str>::nil()));
                    let a62 = List::cons(f9(v14)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                    append_list(a61, a62)
                };
                let a64 = Str::lit("");
                Ok(join(a63, a64))
            }
        }
        Adt1::C21(r83, _) => {
            let v16 = (*r83).clone();
            let a67 = {
                let a65 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a66 = List::cons(f2(v16)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a65, a66)
            };
            let a68 = Str::lit("");
            Ok(join(a67, a68))
        }
        Adt1::C22(v18, r84) => {
            let v19 = (*r84).clone();
            let a73 = {
                let a71 = List::cons(Str::lit("(Fn ("), List::cons({
                    let a69 = f10(v18)?;
                    let a70 = Str::lit(" ");
                    join(a69, a70)
                }, List::<Str>::nil()));
                let a72 = List::cons(Str::lit(") "), List::cons(f2(v19)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a71, a72)
            };
            let a74 = Str::lit("");
            Ok(join(a73, a74))
        }
        Adt1::C23(v20) => {
            let a75 = List::cons(Str::lit("'"), List::cons(v20, List::<Str>::nil()));
            let a76 = Str::lit("");
            Ok(join(a75, a76))
        }
    }
}

pub fn f3(v0: Adt0) -> Str {
    let m86 = match v0 {
        Adt0::C0(_, _, _, h85) => {
            h85
        }
    };
    match m86 {
        None => {
            Str::lit("")
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f4() -> Str {
    Str::lit("Prelude")
}

pub fn f5(v0: List<Adt1>) -> R<List<Str>> {
    let m87 = v0;
    match m87.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f9(v1)?, f5(v2)?))
        }
    }
}

pub fn f6(v0: List<Str>) -> Str {
    let m88 = v0;
    match m88.uncons() {
        None => {
            Str::lit("Unit")
        }
        Some((v1, v2)) => {
            let m89 = v2.clone();
            match m89.uncons() {
                None => {
                    v1
                }
                Some((_, _)) => {
                    let a92 = {
                        let a90 = List::cons(Str::lit("("), List::cons(v1, List::<Str>::nil()));
                        let a91 = List::cons(Str::lit(" * "), List::cons(f6(v2), List::cons(Str::lit(")"), List::<Str>::nil())));
                        append_list(a90, a91)
                    };
                    let a93 = Str::lit("");
                    join(a92, a93)
                }
            }
        }
    }
}

pub fn f7(v0: List<Adt1>) -> R<List<Str>> {
    let m94 = v0;
    match m94.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f2(v1)?, f7(v2)?))
        }
    }
}

pub fn f8(v0: Adt1) -> List<Str> {
    let m95 = v0;
    match m95 {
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
        Adt1::C15(r96) => {
            let v7 = (*r96).clone();
            f8(v7)
        }
        Adt1::C16(r97, r98) => {
            let v8 = (*r97).clone();
            let v9 = (*r98).clone();
            let v10: List<Str> = f8(v8);
            let v11: List<Str> = f11(f8(v9), v10);
            v11
        }
        Adt1::C17(r99) => {
            let v12 = (*r99).clone();
            f8(v12)
        }
        Adt1::C18(v13) => {
            let v14: List<Str> = List::<Str>::nil();
            let v15: List<Str> = f12(v13, v14);
            v15
        }
        Adt1::C19(v16) => {
            let v17: List<Str> = List::<Str>::nil();
            let v18: List<Str> = f13(v16, v17);
            v18
        }
        Adt1::C20(r100, r101, _) => {
            let v19 = (*r100).clone();
            let v20 = (*r101).clone();
            let v22: List<Str> = f8(v19);
            let v23: List<Str> = f14(f8(v20), v22);
            v23
        }
        Adt1::C21(r102, _) => {
            let v24 = (*r102).clone();
            f8(v24)
        }
        Adt1::C22(v26, r103) => {
            let v27 = (*r103).clone();
            let v28: List<Str> = f8(v27);
            let v29: List<Str> = f15(v26, v28);
            v29
        }
        Adt1::C23(v30) => {
            f16(List::cons(v30, List::<Str>::nil()), List::<Str>::nil())
        }
    }
}

pub fn f9(v0: Adt1) -> R<Str> {
    let m104 = v0;
    match m104 {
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
            Ok(f17())
        }
        Adt1::C6 => {
            Ok(f17())
        }
        Adt1::C7 => {
            let a107 = {
                let a105 = List::cons(Str::lit("Pair"), List::<Str>::nil());
                let a106 = List::cons(f17(), List::cons(f17(), List::<Str>::nil()));
                append_list(a105, a106)
            };
            let a108 = Str::lit("");
            Ok(join(a107, a108))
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
            if f18(v6.clone(), Str::lit("::"))? {
                let a109 = List::cons(Str::lit("__Qualified"), List::cons(f19(f20(v6)?), List::<Str>::nil()));
                let a110 = Str::lit("");
                Ok(join(a109, a110))
            } else {
                Ok(v6)
            }
        }
        Adt1::C15(r151) => {
            let v7 = (*r151).clone();
            let a111 = List::cons(Str::lit("Option"), List::cons(f9(v7)?, List::<Str>::nil()));
            let a112 = Str::lit("");
            Ok(join(a111, a112))
        }
        Adt1::C16(r152, r153) => {
            let v8 = (*r152).clone();
            let v9 = (*r153).clone();
            let a115 = {
                let a113 = List::cons(Str::lit("Result"), List::<Str>::nil());
                let a114 = List::cons(f9(v8)?, List::cons(f9(v9)?, List::<Str>::nil()));
                append_list(a113, a114)
            };
            let a116 = Str::lit("");
            Ok(join(a115, a116))
        }
        Adt1::C17(r154) => {
            let v10 = (*r154).clone();
            let a117 = List::cons(Str::lit("List"), List::cons(f9(v10)?, List::<Str>::nil()));
            let a118 = Str::lit("");
            Ok(join(a117, a118))
        }
        Adt1::C18(v11) => {
            let a121 = List::cons(Str::lit("Tuple"), List::cons({
                let a119 = f21(v11)?;
                let a120 = Str::lit("");
                join(a119, a120)
            }, List::<Str>::nil()));
            let a122 = Str::lit("");
            Ok(join(a121, a122))
        }
        Adt1::C19(v12) => {
            let a125 = List::cons(Str::lit("Pair"), List::cons({
                let a123 = f22(v12)?;
                let a124 = Str::lit("");
                join(a123, a124)
            }, List::<Str>::nil()));
            let a126 = Str::lit("");
            Ok(join(a125, a126))
        }
        Adt1::C20(r155, r156, _) => {
            let v13 = (*r155).clone();
            let v14 = (*r156).clone();
            let a130 = {
                let a128 = {
                    let a127 = f8(v13.clone());
                    length_list(a127)
                };
                let a129 = 0u64;
                nat_eq(a128, a129)
            };
            if if bool_not(a130) {
                true
            } else {
                let a134 = {
                    let a132 = {
                        let a131 = f8(v14.clone());
                        length_list(a131)
                    };
                    let a133 = 0u64;
                    nat_eq(a132, a133)
                };
                bool_not(a134)
            } {
                let a137 = {
                    let a135 = List::cons(Str::lit("ListPair"), List::<Str>::nil());
                    let a136 = List::cons(f9(v13)?, List::cons(f9(v14)?, List::<Str>::nil()));
                    append_list(a135, a136)
                };
                let a138 = Str::lit("");
                Ok(join(a137, a138))
            } else {
                let a141 = {
                    let a139 = List::cons(Str::lit("ListTuple"), List::<Str>::nil());
                    let a140 = List::cons(f9(v13)?, List::cons(f9(v14)?, List::<Str>::nil()));
                    append_list(a139, a140)
                };
                let a142 = Str::lit("");
                Ok(join(a141, a142))
            }
        }
        Adt1::C21(r157, _) => {
            let v16 = (*r157).clone();
            let a143 = List::cons(Str::lit("List"), List::cons(f9(v16)?, List::<Str>::nil()));
            let a144 = Str::lit("");
            Ok(join(a143, a144))
        }
        Adt1::C22(v18, r158) => {
            let v19 = (*r158).clone();
            let a149 = {
                let a147 = List::cons(Str::lit("Fn"), List::cons({
                    let a145 = f23(v18)?;
                    let a146 = Str::lit("");
                    join(a145, a146)
                }, List::<Str>::nil()));
                let a148 = List::cons(Str::lit("To"), List::cons(f9(v19)?, List::<Str>::nil()));
                append_list(a147, a148)
            };
            let a150 = Str::lit("");
            Ok(join(a149, a150))
        }
        Adt1::C23(v20) => {
            Ok(v20)
        }
    }
}

pub fn f10(v0: List<Adt1>) -> R<List<Str>> {
    let m159 = v0;
    match m159.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f2(v1)?, f10(v2)?))
        }
    }
}

pub fn f11(p162: List<Str>, p163: List<Str>) -> List<Str> {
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
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f24(v1, v2)))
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

pub fn f12(p166: List<Adt1>, p167: List<Str>) -> List<Str> {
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
                        let v4: List<Str> = f25(f8(v2), v1);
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

pub fn f13(p170: List<Adt1>, p171: List<Str>) -> List<Str> {
    let m169 = (p170, p171);
    {
        let mut m169 = m169;
        loop {
            let step = {
                let (v0, v1) = m169;
                let m168 = v0;
                match m168.uncons() {
                    None => {
                        Err::<(List<Adt1>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f26(f8(v2), v1);
                        Ok::<(List<Adt1>, List<Str>), List<Str>>((v3, v4))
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

pub fn f14(p174: List<Str>, p175: List<Str>) -> List<Str> {
    let m173 = (p174, p175);
    {
        let mut m173 = m173;
        loop {
            let step = {
                let (v0, v1) = m173;
                let m172 = v0;
                match m172.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f27(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m173 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f15(p178: List<Adt1>, p179: List<Str>) -> List<Str> {
    let m177 = (p178, p179);
    {
        let mut m177 = m177;
        loop {
            let step = {
                let (v0, v1) = m177;
                let m176 = v0;
                match m176.uncons() {
                    None => {
                        Err::<(List<Adt1>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f28(f8(v2), v1);
                        Ok::<(List<Adt1>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m177 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f16(p182: List<Str>, p183: List<Str>) -> List<Str> {
    let m181 = (p182, p183);
    {
        let mut m181 = m181;
        loop {
            let step = {
                let (v0, v1) = m181;
                let m180 = v0;
                match m180.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f29(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m181 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f17() -> Str {
    Str::lit("LexLeanInt")
}

pub fn f18(v0: Str, v1: Str) -> R<bool> {
    let m184 = f30(v0, v1)?;
    match m184 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f19(v0: List<u64>) -> Str {
    let m186 = {
        let a185 = f31(v0);
        utf8_decode(a185)
    };
    match m186 {
        None => {
            Str::lit("")
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f20(v0: Str) -> R<List<u64>> {
    let v1: Bytes = {
        let a187 = v0;
        utf8_encode(a187)
    };
    f32({
        let a188 = v1.clone();
        length_bytes(a188)
    }, v1, 0u64)
}

pub fn f21(v0: List<Adt1>) -> R<List<Str>> {
    let m189 = v0;
    match m189.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f9(v1)?, f21(v2)?))
        }
    }
}

pub fn f22(v0: List<Adt1>) -> R<List<Str>> {
    let m190 = v0;
    match m190.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f9(v1)?, f22(v2)?))
        }
    }
}

pub fn f23(v0: List<Adt1>) -> R<List<Str>> {
    let m191 = v0;
    match m191.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f9(v1)?, f23(v2)?))
        }
    }
}

pub fn f24(v0: List<Str>, v1: Str) -> List<Str> {
    let m192 = v0;
    match m192.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a193 = v1.clone();
            let a194 = v2.clone();
            if equal(a193, a194) {
                List::cons(v2, v3)
            } else {
                let m197 = {
                    let a195 = v1.clone();
                    let a196 = v2.clone();
                    compare(a195, a196)
                };
                if match m197 {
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
                    List::cons(v2, f24(v3, v1))
                }
            }
        }
    }
}

pub fn f25(p200: List<Str>, p201: List<Str>) -> List<Str> {
    let m199 = (p200, p201);
    {
        let mut m199 = m199;
        loop {
            let step = {
                let (v0, v1) = m199;
                let m198 = v0;
                match m198.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f33(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m199 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f26(p204: List<Str>, p205: List<Str>) -> List<Str> {
    let m203 = (p204, p205);
    {
        let mut m203 = m203;
        loop {
            let step = {
                let (v0, v1) = m203;
                let m202 = v0;
                match m202.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f34(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m203 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f27(v0: List<Str>, v1: Str) -> List<Str> {
    let m206 = v0;
    match m206.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a207 = v1.clone();
            let a208 = v2.clone();
            if equal(a207, a208) {
                List::cons(v2, v3)
            } else {
                let m211 = {
                    let a209 = v1.clone();
                    let a210 = v2.clone();
                    compare(a209, a210)
                };
                if match m211 {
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

pub fn f28(p214: List<Str>, p215: List<Str>) -> List<Str> {
    let m213 = (p214, p215);
    {
        let mut m213 = m213;
        loop {
            let step = {
                let (v0, v1) = m213;
                let m212 = v0;
                match m212.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f35(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m213 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f29(v0: List<Str>, v1: Str) -> List<Str> {
    let m216 = v0;
    match m216.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a217 = v1.clone();
            let a218 = v2.clone();
            if equal(a217, a218) {
                List::cons(v2, v3)
            } else {
                let m221 = {
                    let a219 = v1.clone();
                    let a220 = v2.clone();
                    compare(a219, a220)
                };
                if match m221 {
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
                    List::cons(v2, f29(v3, v1))
                }
            }
        }
    }
}

pub fn f30(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a222 = v0;
        utf8_encode(a222)
    };
    f36({
        let a224 = {
            let a223 = v2.clone();
            length_bytes(a223)
        };
        let a225 = 1u64;
        nat_add(a224, a225)?
    }, v2, {
        let a226 = v1;
        utf8_encode(a226)
    }, 0u64)
}

pub fn f31(v0: List<u64>) -> Bytes {
    let m227 = v0;
    match m227.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, v2)) => {
            let a236 = {
                let a234 = f37({
                    let a228 = v1;
                    let a229 = 16u64;
                    let a230 = 0u64;
                    nat_quot(a228, a229, a230)
                });
                let a235 = f37({
                    let a231 = v1;
                    let a232 = 16u64;
                    let a233 = 0u64;
                    nat_rem(a231, a232, a233)
                });
                append_bytes(a234, a235)
            };
            let a237 = f31(v2);
            append_bytes(a236, a237)
        }
    }
}

pub fn f32(v0: u64, v1: Bytes, v2: u64) -> R<List<u64>> {
    let m238 = v0;
    if m238 == 0 {
        Ok(List::<u64>::nil())
    } else {
        let v3 = m238 - 1;
        let m241 = {
            let a239 = v1.clone();
            let a240 = v2;
            index_bytes(a239, a240)
        };
        match m241 {
            None => {
                Ok(List::<u64>::nil())
            }
            Some(v4) => {
                Ok(List::cons({
                    let v5: u8 = v4;
                    let a286 = {
                        let a262 = {
                            let a250 = {
                                let a244 = {
                                    let a242 = v5;
                                    let a243 = 128u8;
                                    fixed_u8::bit_and(a242, a243)
                                };
                                let a245 = 128u8;
                                if equal(a244, a245) {
                                    128u64
                                } else {
                                    0u64
                                }
                            };
                            let a251 = {
                                let a248 = {
                                    let a246 = v5;
                                    let a247 = 64u8;
                                    fixed_u8::bit_and(a246, a247)
                                };
                                let a249 = 64u8;
                                if equal(a248, a249) {
                                    64u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a250, a251)?
                        };
                        let a263 = {
                            let a260 = {
                                let a254 = {
                                    let a252 = v5;
                                    let a253 = 32u8;
                                    fixed_u8::bit_and(a252, a253)
                                };
                                let a255 = 32u8;
                                if equal(a254, a255) {
                                    32u64
                                } else {
                                    0u64
                                }
                            };
                            let a261 = {
                                let a258 = {
                                    let a256 = v5;
                                    let a257 = 16u8;
                                    fixed_u8::bit_and(a256, a257)
                                };
                                let a259 = 16u8;
                                if equal(a258, a259) {
                                    16u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a260, a261)?
                        };
                        nat_add(a262, a263)?
                    };
                    let a287 = {
                        let a284 = {
                            let a272 = {
                                let a266 = {
                                    let a264 = v5;
                                    let a265 = 8u8;
                                    fixed_u8::bit_and(a264, a265)
                                };
                                let a267 = 8u8;
                                if equal(a266, a267) {
                                    8u64
                                } else {
                                    0u64
                                }
                            };
                            let a273 = {
                                let a270 = {
                                    let a268 = v5;
                                    let a269 = 4u8;
                                    fixed_u8::bit_and(a268, a269)
                                };
                                let a271 = 4u8;
                                if equal(a270, a271) {
                                    4u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a272, a273)?
                        };
                        let a285 = {
                            let a282 = {
                                let a276 = {
                                    let a274 = v5;
                                    let a275 = 2u8;
                                    fixed_u8::bit_and(a274, a275)
                                };
                                let a277 = 2u8;
                                if equal(a276, a277) {
                                    2u64
                                } else {
                                    0u64
                                }
                            };
                            let a283 = {
                                let a280 = {
                                    let a278 = v5;
                                    let a279 = 1u8;
                                    fixed_u8::bit_and(a278, a279)
                                };
                                let a281 = 1u8;
                                if equal(a280, a281) {
                                    1u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a282, a283)?
                        };
                        nat_add(a284, a285)?
                    };
                    nat_add(a286, a287)?
                }, f32(v3, v1, {
                    let a288 = v2;
                    let a289 = 1u64;
                    nat_add(a288, a289)?
                })?))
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

pub fn f34(v0: List<Str>, v1: Str) -> List<Str> {
    let m296 = v0;
    match m296.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a297 = v1.clone();
            let a298 = v2.clone();
            if equal(a297, a298) {
                List::cons(v2, v3)
            } else {
                let m301 = {
                    let a299 = v1.clone();
                    let a300 = v2.clone();
                    compare(a299, a300)
                };
                if match m301 {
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
                    List::cons(v2, f34(v3, v1))
                }
            }
        }
    }
}

pub fn f35(v0: List<Str>, v1: Str) -> List<Str> {
    let m302 = v0;
    match m302.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a303 = v1.clone();
            let a304 = v2.clone();
            if equal(a303, a304) {
                List::cons(v2, v3)
            } else {
                let m307 = {
                    let a305 = v1.clone();
                    let a306 = v2.clone();
                    compare(a305, a306)
                };
                if match m307 {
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
                    List::cons(v2, f35(v3, v1))
                }
            }
        }
    }
}

pub fn f36(p318: u64, v1: Bytes, v2: Bytes, p319: u64) -> R<Option<u64>> {
    let m317 = (p318, p319);
    {
        let mut m317 = m317;
        loop {
            let step = {
                let (v0, v3) = m317;
                let m308 = v0;
                if m308 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m308 - 1;
                    let a313 = {
                        let a309 = v1.clone();
                        length_bytes(a309)
                    };
                    let a314 = {
                        let a311 = v3;
                        let a312 = {
                            let a310 = v2.clone();
                            length_bytes(a310)
                        };
                        nat_add(a311, a312)?
                    };
                    if nat_lt(a313, a314) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f38(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a315 = v3;
                                let a316 = 1u64;
                                nat_add(a315, a316)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m317 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f37(v0: u64) -> Bytes {
    let m323 = {
        let a320 = Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]);
        let a321 = v0;
        let a322 = 1u64;
        slice_bytes(a320, a321, a322)
    };
    match m323 {
        None => {
            Bytes::lit(&[])
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f38(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m328 = {
        let a325 = v0;
        let a326 = v1;
        let a327 = {
            let a324 = v2.clone();
            length_bytes(a324)
        };
        slice_bytes(a325, a326, a327)
    };
    match m328 {
        None => {
            false
        }
        Some(v3) => {
            let a329 = v3;
            let a330 = v2;
            equal(a329, a330)
        }
    }
}

pub fn run(p0: Adt0, p1: Adt3) -> R<Adt3> {
    f0(p0, p1)
}
