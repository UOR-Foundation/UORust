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
    C0(bool, Adt1, List<Adt16>, List<Adt20>, List<Str>),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(List<Adt2>, List<Adt3>, List<Adt6>, List<Adt6>, List<Adt7>, List<List<Str>>, List<Adt2>, List<Adt2>, bool, List<Adt8>, List<Adt9>, List<Adt10>, List<Adt12>, List<Str>, List<Adt6>, bool, List<Adt6>, bool, List<Adt13>, List<Adt13>, List<Adt13>, List<Adt14>),
}

#[derive(Clone)]
pub enum Adt2 {
    C0(Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt3 {
    C0(Str, List<(Str, Adt4)>),
}

#[derive(Clone)]
pub enum Adt4 {
    C0,
    C1,
    C2(Option<u64>),
    C3(u64),
    C4(Adt5),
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
    C15(std::rc::Rc<Adt4>),
    C16(std::rc::Rc<Adt4>, std::rc::Rc<Adt4>),
    C17(std::rc::Rc<Adt4>),
    C18(List<Adt4>),
    C19(List<Adt4>),
    C20(std::rc::Rc<Adt4>, std::rc::Rc<Adt4>, bool),
    C21(std::rc::Rc<Adt4>, bool),
    C22(List<Adt4>, std::rc::Rc<Adt4>),
    C23(Str),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(Str, Str),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(Str, List<(Str, List<(Option<Str>, Adt4)>)>),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(Str, Adt5),
}

#[derive(Clone)]
pub enum Adt9 {
    C0(Str, Adt6),
}

#[derive(Clone)]
pub enum Adt10 {
    C0(Str, List<Adt11>),
}

#[derive(Clone)]
pub enum Adt11 {
    C0(u64, Str),
}

#[derive(Clone)]
pub enum Adt12 {
    C0(Str, List<i64>),
}

#[derive(Clone)]
pub enum Adt13 {
    C0(Str, Adt4),
}

#[derive(Clone)]
pub enum Adt14 {
    C0(Adt15, Str),
}

#[derive(Clone)]
pub enum Adt15 {
    C0(Str, Str, Str),
}

#[derive(Clone)]
pub enum Adt16 {
    C0(Str, Adt17),
}

#[derive(Clone)]
pub enum Adt17 {
    C0(Str, List<Adt4>, Adt4, Option<Adt18>),
}

#[derive(Clone)]
pub enum Adt18 {
    C0(List<Str>, List<Adt13>, List<Adt19>),
}

#[derive(Clone)]
pub enum Adt19 {
    C0(Str, Str, Str, Str, Adt4),
}

#[derive(Clone)]
pub enum Adt20 {
    C0(u64, List<Str>),
}

pub fn f0(v0: Adt0, v1: Adt4, v2: Adt4) -> R<Option<Adt6>> {
    let m2 = f1(match v0 {
        Adt0::C0(_, _, h1, _, _) => {
            h1
        }
    }, v1, v2)?;
    match m2 {
        None => {
            Ok(None::<Adt6>)
        }
        Some(v3) => {
            let v4: Str = match v3.clone() {
                Adt16::C0(h3, _) => {
                    h3
                }
            };
            let v5: Adt17 = match v3 {
                Adt16::C0(_, h4) => {
                    h4
                }
            };
            Ok(Some(Adt6::C0(v4, match v5 {
                Adt17::C0(h5, _, _, _) => {
                    h5
                }
            })))
        }
    }
}

pub fn f1(p15: List<Adt16>, v1: Adt4, v2: Adt4) -> R<Option<Adt16>> {
    let m14 = p15;
    {
        let mut m14 = m14;
        loop {
            let step = {
                let v0 = m14;
                let m6 = v0;
                match m6.uncons() {
                    None => {
                        Err::<List<Adt16>, R<Option<Adt16>>>(Ok(None::<Adt16>))
                    }
                    Some((v3, v4)) => {
                        let v5: Str = match v3.clone() {
                            Adt16::C0(h7, _) => {
                                h7
                            }
                        };
                        let v6: Adt17 = match v3.clone() {
                            Adt16::C0(_, h8) => {
                                h8
                            }
                        };
                        if if if if f2(v5)? {
                            let a11 = {
                                let a10 = match v6.clone() {
                                    Adt17::C0(_, h9, _, _) => {
                                        h9
                                    }
                                };
                                length_list(a10)
                            };
                            let a12 = 1u64;
                            nat_eq(a11, a12)
                        } else {
                            false
                        } {
                            f3(f4(v6.clone()), v1.clone())?
                        } else {
                            false
                        } {
                            f3(match v6 {
                                Adt17::C0(_, _, h13, _) => {
                                    h13
                                }
                            }, v2.clone())?
                        } else {
                            false
                        } {
                            Err::<List<Adt16>, R<Option<Adt16>>>(Ok(Some(v3)))
                        } else {
                            Ok::<List<Adt16>, R<Option<Adt16>>>(v4)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m14 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f2(v0: Str) -> R<bool> {
    let m18 = {
        let a16 = f5(v0, Str::lit("::"))?;
        let a17 = 0u64;
        index_list(a16, a17)
    };
    match m18 {
        None => {
            let m19 = Some(Str::lit("from"));
            match m19 {
                None => {
                    Ok(true)
                }
                Some(_) => {
                    Ok(false)
                }
            }
        }
        Some(v2) => {
            let m20 = Some(Str::lit("from"));
            match m20 {
                None => {
                    Ok(false)
                }
                Some(v3) => {
                    let a21 = v2;
                    let a22 = v3;
                    Ok(equal(a21, a22))
                }
            }
        }
    }
}

pub fn f3(v0: Adt4, v1: Adt4) -> R<bool> {
    let a23 = f6(v0)?;
    let a24 = f6(v1)?;
    Ok(equal(a23, a24))
}

pub fn f4(v0: Adt17) -> Adt4 {
    let m28 = {
        let a26 = match v0 {
            Adt17::C0(_, h25, _, _) => {
                h25
            }
        };
        let a27 = 0u64;
        index_list(a26, a27)
    };
    match m28 {
        None => {
            Adt4::C0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f5(v0: Str, v1: Str) -> R<List<Str>> {
    let v2: Bytes = {
        let a29 = v0.clone();
        utf8_encode(a29)
    };
    let v3: Bytes = {
        let a30 = v1.clone();
        utf8_encode(a30)
    };
    let a32 = {
        let a31 = v3.clone();
        length_bytes(a31)
    };
    let a33 = 0u64;
    if nat_eq(a32, a33) {
        Ok(f7(f8(v0, v1)?, List::<Str>::nil()))
    } else {
        Ok(f9({
            let a35 = {
                let a34 = v2.clone();
                length_bytes(a34)
            };
            let a36 = 1u64;
            nat_add(a35, a36)?
        }, v2.clone(), v3, {
            let a37 = v2.clone();
            length_bytes(a37)
        }, {
            let a38 = v2;
            length_bytes(a38)
        }))
    }
}

pub fn f6(v0: Adt4) -> R<Str> {
    let m39 = v0;
    match m39 {
        Adt4::C0 => {
            Ok(Str::lit("Unit"))
        }
        Adt4::C1 => {
            Ok(Str::lit("Bool"))
        }
        Adt4::C2(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt4::C3(_) => {
            Ok(Str::lit("Int64"))
        }
        Adt4::C4(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt4::C5(_) => {
            Ok(Str::lit("Int"))
        }
        Adt4::C6 => {
            Ok(Str::lit("Int"))
        }
        Adt4::C7 => {
            Ok(Str::lit("(Int * Int)"))
        }
        Adt4::C8(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt4::C9 => {
            Ok(Str::lit("String"))
        }
        Adt4::C10 => {
            Ok(Str::lit("String"))
        }
        Adt4::C11 => {
            Ok(Str::lit("Nat"))
        }
        Adt4::C12 => {
            let a40 = List::cons(f10(), List::cons(Str::lit("::ParseIntError"), List::<Str>::nil()));
            let a41 = Str::lit("");
            Ok(join(a40, a41))
        }
        Adt4::C13 => {
            let a42 = List::cons(f10(), List::cons(Str::lit("::FilePath"), List::<Str>::nil()));
            let a43 = Str::lit("");
            Ok(join(a42, a43))
        }
        Adt4::C14(v6) => {
            Ok(v6)
        }
        Adt4::C15(r88) => {
            let v7 = (*r88).clone();
            let a46 = {
                let a44 = List::cons(Str::lit("(Option "), List::<Str>::nil());
                let a45 = List::cons(f6(v7)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a44, a45)
            };
            let a47 = Str::lit("");
            Ok(join(a46, a47))
        }
        Adt4::C16(r89, r90) => {
            let v8 = (*r89).clone();
            let v9 = (*r90).clone();
            let a50 = {
                let a48 = List::cons(Str::lit("(Result "), List::cons(f6(v8)?, List::<Str>::nil()));
                let a49 = List::cons(Str::lit(" "), List::cons(f6(v9)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a48, a49)
            };
            let a51 = Str::lit("");
            Ok(join(a50, a51))
        }
        Adt4::C17(r91) => {
            let v10 = (*r91).clone();
            let a54 = {
                let a52 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a53 = List::cons(f6(v10)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a52, a53)
            };
            let a55 = Str::lit("");
            Ok(join(a54, a55))
        }
        Adt4::C18(v11) => {
            let a58 = List::cons(Str::lit("Tuple"), List::cons({
                let a56 = f11(v11)?;
                let a57 = Str::lit("");
                join(a56, a57)
            }, List::<Str>::nil()));
            let a59 = Str::lit("");
            Ok(join(a58, a59))
        }
        Adt4::C19(v12) => {
            Ok(f12(f13(v12)?))
        }
        Adt4::C20(r92, r93, _) => {
            let v13 = (*r92).clone();
            let v14 = (*r93).clone();
            let a63 = {
                let a61 = {
                    let a60 = f14(v13.clone());
                    length_list(a60)
                };
                let a62 = 0u64;
                nat_eq(a61, a62)
            };
            if if bool_not(a63) {
                true
            } else {
                let a67 = {
                    let a65 = {
                        let a64 = f14(v14.clone());
                        length_list(a64)
                    };
                    let a66 = 0u64;
                    nat_eq(a65, a66)
                };
                bool_not(a67)
            } {
                let a70 = {
                    let a68 = List::cons(Str::lit("(List ("), List::cons(f6(v13)?, List::<Str>::nil()));
                    let a69 = List::cons(Str::lit(" * "), List::cons(f6(v14)?, List::cons(Str::lit("))"), List::<Str>::nil())));
                    append_list(a68, a69)
                };
                let a71 = Str::lit("");
                Ok(join(a70, a71))
            } else {
                let a74 = {
                    let a72 = List::cons(Str::lit("(List Tuple"), List::cons(f15(v13)?, List::<Str>::nil()));
                    let a73 = List::cons(f15(v14)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                    append_list(a72, a73)
                };
                let a75 = Str::lit("");
                Ok(join(a74, a75))
            }
        }
        Adt4::C21(r94, _) => {
            let v16 = (*r94).clone();
            let a78 = {
                let a76 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a77 = List::cons(f6(v16)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a76, a77)
            };
            let a79 = Str::lit("");
            Ok(join(a78, a79))
        }
        Adt4::C22(v18, r95) => {
            let v19 = (*r95).clone();
            let a84 = {
                let a82 = List::cons(Str::lit("(Fn ("), List::cons({
                    let a80 = f16(v18)?;
                    let a81 = Str::lit(" ");
                    join(a80, a81)
                }, List::<Str>::nil()));
                let a83 = List::cons(Str::lit(") "), List::cons(f6(v19)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a82, a83)
            };
            let a85 = Str::lit("");
            Ok(join(a84, a85))
        }
        Adt4::C23(v20) => {
            let a86 = List::cons(Str::lit("'"), List::cons(v20, List::<Str>::nil()));
            let a87 = Str::lit("");
            Ok(join(a86, a87))
        }
    }
}

pub fn f7(p98: List<Str>, p99: List<Str>) -> List<Str> {
    let m97 = (p98, p99);
    {
        let mut m97 = m97;
        loop {
            let step = {
                let (v0, v1) = m97;
                let m96 = v0;
                match m96.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, List::cons(v2, v1)))
                    }
                }
            };
            match step {
                Ok(next) => { m97 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f8(v0: Str, v1: Str) -> R<List<Str>> {
    let v2: Bytes = {
        let a100 = v0.clone();
        utf8_encode(a100)
    };
    let v3: Bytes = {
        let a101 = v1;
        utf8_encode(a101)
    };
    let a103 = {
        let a102 = v3.clone();
        length_bytes(a102)
    };
    let a104 = 0u64;
    if nat_eq(a103, a104) {
        Ok(List::cons(Str::lit(""), {
            let a105 = f17(v0)?;
            let a106 = List::cons(Str::lit(""), List::<Str>::nil());
            append_list(a105, a106)
        }))
    } else {
        f18({
            let a108 = {
                let a107 = v2.clone();
                length_bytes(a107)
            };
            let a109 = 1u64;
            nat_add(a108, a109)?
        }, v2, v3, 0u64, 0u64)
    }
}

pub fn f9(v0: u64, v1: Bytes, v2: Bytes, v3: u64, v4: u64) -> List<Str> {
    let m110 = v0;
    if m110 == 0 {
        List::cons(f19(v1, 0u64, v3), List::<Str>::nil())
    } else {
        let v5 = m110 - 1;
        let a112 = v4;
        let a113 = {
            let a111 = v2.clone();
            length_bytes(a111)
        };
        if nat_lt(a112, a113) {
            List::cons(f19(v1, 0u64, v3), List::<Str>::nil())
        } else {
            if f20(v1.clone(), {
                let a115 = v4;
                let a116 = {
                    let a114 = v2.clone();
                    length_bytes(a114)
                };
                nat_sub(a115, a116)
            }, v2.clone()) {
                List::cons(f19(v1.clone(), v4, v3), f9(v5, v1, v2.clone(), {
                    let a118 = v4;
                    let a119 = {
                        let a117 = v2.clone();
                        length_bytes(a117)
                    };
                    nat_sub(a118, a119)
                }, {
                    let a121 = v4;
                    let a122 = {
                        let a120 = v2;
                        length_bytes(a120)
                    };
                    nat_sub(a121, a122)
                }))
            } else {
                f9(v5, v1, v2, v3, {
                    let a123 = v4;
                    let a124 = 1u64;
                    nat_sub(a123, a124)
                })
            }
        }
    }
}

pub fn f10() -> Str {
    Str::lit("Prelude")
}

pub fn f11(v0: List<Adt4>) -> R<List<Str>> {
    let m125 = v0;
    match m125.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f15(v1)?, f11(v2)?))
        }
    }
}

pub fn f12(v0: List<Str>) -> Str {
    let m126 = v0;
    match m126.uncons() {
        None => {
            Str::lit("Unit")
        }
        Some((v1, v2)) => {
            let m127 = v2.clone();
            match m127.uncons() {
                None => {
                    v1
                }
                Some((_, _)) => {
                    let a130 = {
                        let a128 = List::cons(Str::lit("("), List::cons(v1, List::<Str>::nil()));
                        let a129 = List::cons(Str::lit(" * "), List::cons(f12(v2), List::cons(Str::lit(")"), List::<Str>::nil())));
                        append_list(a128, a129)
                    };
                    let a131 = Str::lit("");
                    join(a130, a131)
                }
            }
        }
    }
}

pub fn f13(v0: List<Adt4>) -> R<List<Str>> {
    let m132 = v0;
    match m132.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f6(v1)?, f13(v2)?))
        }
    }
}

pub fn f14(v0: Adt4) -> List<Str> {
    let m133 = v0;
    match m133 {
        Adt4::C0 => {
            List::<Str>::nil()
        }
        Adt4::C1 => {
            List::<Str>::nil()
        }
        Adt4::C2(_) => {
            List::<Str>::nil()
        }
        Adt4::C3(_) => {
            List::<Str>::nil()
        }
        Adt4::C4(_) => {
            List::<Str>::nil()
        }
        Adt4::C5(_) => {
            List::<Str>::nil()
        }
        Adt4::C6 => {
            List::<Str>::nil()
        }
        Adt4::C7 => {
            List::<Str>::nil()
        }
        Adt4::C8(_) => {
            List::<Str>::nil()
        }
        Adt4::C9 => {
            List::<Str>::nil()
        }
        Adt4::C10 => {
            List::<Str>::nil()
        }
        Adt4::C11 => {
            List::<Str>::nil()
        }
        Adt4::C12 => {
            List::<Str>::nil()
        }
        Adt4::C13 => {
            List::<Str>::nil()
        }
        Adt4::C14(_) => {
            List::<Str>::nil()
        }
        Adt4::C15(r134) => {
            let v7 = (*r134).clone();
            f14(v7)
        }
        Adt4::C16(r135, r136) => {
            let v8 = (*r135).clone();
            let v9 = (*r136).clone();
            let v10: List<Str> = f14(v8);
            let v11: List<Str> = f21(f14(v9), v10);
            v11
        }
        Adt4::C17(r137) => {
            let v12 = (*r137).clone();
            f14(v12)
        }
        Adt4::C18(v13) => {
            let v14: List<Str> = List::<Str>::nil();
            let v15: List<Str> = f22(v13, v14);
            v15
        }
        Adt4::C19(v16) => {
            let v17: List<Str> = List::<Str>::nil();
            let v18: List<Str> = f23(v16, v17);
            v18
        }
        Adt4::C20(r138, r139, _) => {
            let v19 = (*r138).clone();
            let v20 = (*r139).clone();
            let v22: List<Str> = f14(v19);
            let v23: List<Str> = f24(f14(v20), v22);
            v23
        }
        Adt4::C21(r140, _) => {
            let v24 = (*r140).clone();
            f14(v24)
        }
        Adt4::C22(v26, r141) => {
            let v27 = (*r141).clone();
            let v28: List<Str> = f14(v27);
            let v29: List<Str> = f25(v26, v28);
            v29
        }
        Adt4::C23(v30) => {
            f26(List::cons(v30, List::<Str>::nil()), List::<Str>::nil())
        }
    }
}

pub fn f15(v0: Adt4) -> R<Str> {
    let m142 = v0;
    match m142 {
        Adt4::C0 => {
            Ok(Str::lit("Unit"))
        }
        Adt4::C1 => {
            Ok(Str::lit("Bool"))
        }
        Adt4::C2(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt4::C3(_) => {
            Ok(Str::lit("Int"))
        }
        Adt4::C4(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt4::C5(_) => {
            Ok(f27())
        }
        Adt4::C6 => {
            Ok(f27())
        }
        Adt4::C7 => {
            let a145 = {
                let a143 = List::cons(Str::lit("Pair"), List::<Str>::nil());
                let a144 = List::cons(f27(), List::cons(f27(), List::<Str>::nil()));
                append_list(a143, a144)
            };
            let a146 = Str::lit("");
            Ok(join(a145, a146))
        }
        Adt4::C8(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt4::C9 => {
            Ok(Str::lit("String"))
        }
        Adt4::C10 => {
            Ok(Str::lit("String"))
        }
        Adt4::C11 => {
            Ok(Str::lit("Nat"))
        }
        Adt4::C12 => {
            Ok(Str::lit("ParseIntError"))
        }
        Adt4::C13 => {
            Ok(Str::lit("FilePath"))
        }
        Adt4::C14(v6) => {
            if f28(v6.clone(), Str::lit("::"))? {
                let a147 = List::cons(Str::lit("__Qualified"), List::cons(f29(f30(v6)?), List::<Str>::nil()));
                let a148 = Str::lit("");
                Ok(join(a147, a148))
            } else {
                Ok(v6)
            }
        }
        Adt4::C15(r189) => {
            let v7 = (*r189).clone();
            let a149 = List::cons(Str::lit("Option"), List::cons(f15(v7)?, List::<Str>::nil()));
            let a150 = Str::lit("");
            Ok(join(a149, a150))
        }
        Adt4::C16(r190, r191) => {
            let v8 = (*r190).clone();
            let v9 = (*r191).clone();
            let a153 = {
                let a151 = List::cons(Str::lit("Result"), List::<Str>::nil());
                let a152 = List::cons(f15(v8)?, List::cons(f15(v9)?, List::<Str>::nil()));
                append_list(a151, a152)
            };
            let a154 = Str::lit("");
            Ok(join(a153, a154))
        }
        Adt4::C17(r192) => {
            let v10 = (*r192).clone();
            let a155 = List::cons(Str::lit("List"), List::cons(f15(v10)?, List::<Str>::nil()));
            let a156 = Str::lit("");
            Ok(join(a155, a156))
        }
        Adt4::C18(v11) => {
            let a159 = List::cons(Str::lit("Tuple"), List::cons({
                let a157 = f31(v11)?;
                let a158 = Str::lit("");
                join(a157, a158)
            }, List::<Str>::nil()));
            let a160 = Str::lit("");
            Ok(join(a159, a160))
        }
        Adt4::C19(v12) => {
            let a163 = List::cons(Str::lit("Pair"), List::cons({
                let a161 = f32(v12)?;
                let a162 = Str::lit("");
                join(a161, a162)
            }, List::<Str>::nil()));
            let a164 = Str::lit("");
            Ok(join(a163, a164))
        }
        Adt4::C20(r193, r194, _) => {
            let v13 = (*r193).clone();
            let v14 = (*r194).clone();
            let a168 = {
                let a166 = {
                    let a165 = f14(v13.clone());
                    length_list(a165)
                };
                let a167 = 0u64;
                nat_eq(a166, a167)
            };
            if if bool_not(a168) {
                true
            } else {
                let a172 = {
                    let a170 = {
                        let a169 = f14(v14.clone());
                        length_list(a169)
                    };
                    let a171 = 0u64;
                    nat_eq(a170, a171)
                };
                bool_not(a172)
            } {
                let a175 = {
                    let a173 = List::cons(Str::lit("ListPair"), List::<Str>::nil());
                    let a174 = List::cons(f15(v13)?, List::cons(f15(v14)?, List::<Str>::nil()));
                    append_list(a173, a174)
                };
                let a176 = Str::lit("");
                Ok(join(a175, a176))
            } else {
                let a179 = {
                    let a177 = List::cons(Str::lit("ListTuple"), List::<Str>::nil());
                    let a178 = List::cons(f15(v13)?, List::cons(f15(v14)?, List::<Str>::nil()));
                    append_list(a177, a178)
                };
                let a180 = Str::lit("");
                Ok(join(a179, a180))
            }
        }
        Adt4::C21(r195, _) => {
            let v16 = (*r195).clone();
            let a181 = List::cons(Str::lit("List"), List::cons(f15(v16)?, List::<Str>::nil()));
            let a182 = Str::lit("");
            Ok(join(a181, a182))
        }
        Adt4::C22(v18, r196) => {
            let v19 = (*r196).clone();
            let a187 = {
                let a185 = List::cons(Str::lit("Fn"), List::cons({
                    let a183 = f33(v18)?;
                    let a184 = Str::lit("");
                    join(a183, a184)
                }, List::<Str>::nil()));
                let a186 = List::cons(Str::lit("To"), List::cons(f15(v19)?, List::<Str>::nil()));
                append_list(a185, a186)
            };
            let a188 = Str::lit("");
            Ok(join(a187, a188))
        }
        Adt4::C23(v20) => {
            Ok(v20)
        }
    }
}

pub fn f16(v0: List<Adt4>) -> R<List<Str>> {
    let m197 = v0;
    match m197.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f6(v1)?, f16(v2)?))
        }
    }
}

pub fn f17(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a198 = v0;
        utf8_encode(a198)
    };
    f34({
        let a199 = v1.clone();
        length_bytes(a199)
    }, v1, 0u64)
}

pub fn f18(v0: u64, v1: Bytes, v2: Bytes, v3: u64, v4: u64) -> R<List<Str>> {
    let m200 = v0;
    if m200 == 0 {
        Ok(List::cons(f19(v1.clone(), v3, {
            let a201 = v1;
            length_bytes(a201)
        }), List::<Str>::nil()))
    } else {
        let v5 = m200 - 1;
        let a206 = {
            let a202 = v1.clone();
            length_bytes(a202)
        };
        let a207 = {
            let a204 = v4;
            let a205 = {
                let a203 = v2.clone();
                length_bytes(a203)
            };
            nat_add(a204, a205)?
        };
        if nat_lt(a206, a207) {
            Ok(List::cons(f19(v1.clone(), v3, {
                let a208 = v1;
                length_bytes(a208)
            }), List::<Str>::nil()))
        } else {
            if f20(v1.clone(), v4, v2.clone()) {
                Ok(List::cons(f19(v1.clone(), v3, v4), f18(v5, v1, v2.clone(), {
                    let a210 = v4;
                    let a211 = {
                        let a209 = v2.clone();
                        length_bytes(a209)
                    };
                    nat_add(a210, a211)?
                }, {
                    let a213 = v4;
                    let a214 = {
                        let a212 = v2;
                        length_bytes(a212)
                    };
                    nat_add(a213, a214)?
                })?))
            } else {
                f18(v5, v1, v2, v3, {
                    let a215 = v4;
                    let a216 = 1u64;
                    nat_add(a215, a216)?
                })
            }
        }
    }
}

pub fn f19(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m222 = {
        let a219 = v0;
        let a220 = v1;
        let a221 = {
            let a217 = v2;
            let a218 = v1;
            nat_sub(a217, a218)
        };
        slice_bytes(a219, a220, a221)
    };
    match m222 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m224 = {
                let a223 = v3;
                utf8_decode(a223)
            };
            match m224 {
                None => {
                    Str::lit("")
                }
                Some(v4) => {
                    v4
                }
            }
        }
    }
}

pub fn f20(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m229 = {
        let a226 = v0;
        let a227 = v1;
        let a228 = {
            let a225 = v2.clone();
            length_bytes(a225)
        };
        slice_bytes(a226, a227, a228)
    };
    match m229 {
        None => {
            false
        }
        Some(v3) => {
            let a230 = v3;
            let a231 = v2;
            equal(a230, a231)
        }
    }
}

pub fn f21(p234: List<Str>, p235: List<Str>) -> List<Str> {
    let m233 = (p234, p235);
    {
        let mut m233 = m233;
        loop {
            let step = {
                let (v0, v1) = m233;
                let m232 = v0;
                match m232.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f35(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m233 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f22(p238: List<Adt4>, p239: List<Str>) -> List<Str> {
    let m237 = (p238, p239);
    {
        let mut m237 = m237;
        loop {
            let step = {
                let (v0, v1) = m237;
                let m236 = v0;
                match m236.uncons() {
                    None => {
                        Err::<(List<Adt4>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f36(f14(v2), v1);
                        Ok::<(List<Adt4>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m237 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f23(p242: List<Adt4>, p243: List<Str>) -> List<Str> {
    let m241 = (p242, p243);
    {
        let mut m241 = m241;
        loop {
            let step = {
                let (v0, v1) = m241;
                let m240 = v0;
                match m240.uncons() {
                    None => {
                        Err::<(List<Adt4>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f37(f14(v2), v1);
                        Ok::<(List<Adt4>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m241 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f24(p246: List<Str>, p247: List<Str>) -> List<Str> {
    let m245 = (p246, p247);
    {
        let mut m245 = m245;
        loop {
            let step = {
                let (v0, v1) = m245;
                let m244 = v0;
                match m244.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f38(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m245 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f25(p250: List<Adt4>, p251: List<Str>) -> List<Str> {
    let m249 = (p250, p251);
    {
        let mut m249 = m249;
        loop {
            let step = {
                let (v0, v1) = m249;
                let m248 = v0;
                match m248.uncons() {
                    None => {
                        Err::<(List<Adt4>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f39(f14(v2), v1);
                        Ok::<(List<Adt4>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m249 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f26(p254: List<Str>, p255: List<Str>) -> List<Str> {
    let m253 = (p254, p255);
    {
        let mut m253 = m253;
        loop {
            let step = {
                let (v0, v1) = m253;
                let m252 = v0;
                match m252.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f40(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m253 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f27() -> Str {
    Str::lit("LexLeanInt")
}

pub fn f28(v0: Str, v1: Str) -> R<bool> {
    let m256 = f41(v0, v1)?;
    match m256 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f29(v0: List<u64>) -> Str {
    let m258 = {
        let a257 = f42(v0);
        utf8_decode(a257)
    };
    match m258 {
        None => {
            Str::lit("")
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f30(v0: Str) -> R<List<u64>> {
    let v1: Bytes = {
        let a259 = v0;
        utf8_encode(a259)
    };
    f43({
        let a260 = v1.clone();
        length_bytes(a260)
    }, v1, 0u64)
}

pub fn f31(v0: List<Adt4>) -> R<List<Str>> {
    let m261 = v0;
    match m261.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f15(v1)?, f31(v2)?))
        }
    }
}

pub fn f32(v0: List<Adt4>) -> R<List<Str>> {
    let m262 = v0;
    match m262.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f15(v1)?, f32(v2)?))
        }
    }
}

pub fn f33(v0: List<Adt4>) -> R<List<Str>> {
    let m263 = v0;
    match m263.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f15(v1)?, f33(v2)?))
        }
    }
}

pub fn f34(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m264 = v0;
    if m264 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m264 - 1;
        let a266 = {
            let a265 = v1.clone();
            length_bytes(a265)
        };
        let a267 = v2;
        if nat_le(a266, a267) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f44(f45(v1.clone(), v2)?);
            Ok(List::cons(f19(v1.clone(), v2, {
                let a268 = v2;
                let a269 = v4;
                nat_add(a268, a269)?
            }), f34(v3, v1, {
                let a270 = v2;
                let a271 = v4;
                nat_add(a270, a271)?
            })?))
        }
    }
}

pub fn f35(v0: List<Str>, v1: Str) -> List<Str> {
    let m272 = v0;
    match m272.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a273 = v1.clone();
            let a274 = v2.clone();
            if equal(a273, a274) {
                List::cons(v2, v3)
            } else {
                let m277 = {
                    let a275 = v1.clone();
                    let a276 = v2.clone();
                    compare(a275, a276)
                };
                if match m277 {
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

pub fn f36(p280: List<Str>, p281: List<Str>) -> List<Str> {
    let m279 = (p280, p281);
    {
        let mut m279 = m279;
        loop {
            let step = {
                let (v0, v1) = m279;
                let m278 = v0;
                match m278.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f46(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m279 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f37(p284: List<Str>, p285: List<Str>) -> List<Str> {
    let m283 = (p284, p285);
    {
        let mut m283 = m283;
        loop {
            let step = {
                let (v0, v1) = m283;
                let m282 = v0;
                match m282.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f47(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m283 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f38(v0: List<Str>, v1: Str) -> List<Str> {
    let m286 = v0;
    match m286.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a287 = v1.clone();
            let a288 = v2.clone();
            if equal(a287, a288) {
                List::cons(v2, v3)
            } else {
                let m291 = {
                    let a289 = v1.clone();
                    let a290 = v2.clone();
                    compare(a289, a290)
                };
                if match m291 {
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
                    List::cons(v2, f38(v3, v1))
                }
            }
        }
    }
}

pub fn f39(p294: List<Str>, p295: List<Str>) -> List<Str> {
    let m293 = (p294, p295);
    {
        let mut m293 = m293;
        loop {
            let step = {
                let (v0, v1) = m293;
                let m292 = v0;
                match m292.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f48(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m293 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f40(v0: List<Str>, v1: Str) -> List<Str> {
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
                    List::cons(v2, f40(v3, v1))
                }
            }
        }
    }
}

pub fn f41(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a302 = v0;
        utf8_encode(a302)
    };
    f49({
        let a304 = {
            let a303 = v2.clone();
            length_bytes(a303)
        };
        let a305 = 1u64;
        nat_add(a304, a305)?
    }, v2, {
        let a306 = v1;
        utf8_encode(a306)
    }, 0u64)
}

pub fn f42(v0: List<u64>) -> Bytes {
    let m307 = v0;
    match m307.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, v2)) => {
            let a316 = {
                let a314 = f50({
                    let a308 = v1;
                    let a309 = 16u64;
                    let a310 = 0u64;
                    nat_quot(a308, a309, a310)
                });
                let a315 = f50({
                    let a311 = v1;
                    let a312 = 16u64;
                    let a313 = 0u64;
                    nat_rem(a311, a312, a313)
                });
                append_bytes(a314, a315)
            };
            let a317 = f42(v2);
            append_bytes(a316, a317)
        }
    }
}

pub fn f43(v0: u64, v1: Bytes, v2: u64) -> R<List<u64>> {
    let m318 = v0;
    if m318 == 0 {
        Ok(List::<u64>::nil())
    } else {
        let v3 = m318 - 1;
        let m321 = {
            let a319 = v1.clone();
            let a320 = v2;
            index_bytes(a319, a320)
        };
        match m321 {
            None => {
                Ok(List::<u64>::nil())
            }
            Some(v4) => {
                Ok(List::cons({
                    let v5: u8 = v4;
                    let a366 = {
                        let a342 = {
                            let a330 = {
                                let a324 = {
                                    let a322 = v5;
                                    let a323 = 128u8;
                                    fixed_u8::bit_and(a322, a323)
                                };
                                let a325 = 128u8;
                                if equal(a324, a325) {
                                    128u64
                                } else {
                                    0u64
                                }
                            };
                            let a331 = {
                                let a328 = {
                                    let a326 = v5;
                                    let a327 = 64u8;
                                    fixed_u8::bit_and(a326, a327)
                                };
                                let a329 = 64u8;
                                if equal(a328, a329) {
                                    64u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a330, a331)?
                        };
                        let a343 = {
                            let a340 = {
                                let a334 = {
                                    let a332 = v5;
                                    let a333 = 32u8;
                                    fixed_u8::bit_and(a332, a333)
                                };
                                let a335 = 32u8;
                                if equal(a334, a335) {
                                    32u64
                                } else {
                                    0u64
                                }
                            };
                            let a341 = {
                                let a338 = {
                                    let a336 = v5;
                                    let a337 = 16u8;
                                    fixed_u8::bit_and(a336, a337)
                                };
                                let a339 = 16u8;
                                if equal(a338, a339) {
                                    16u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a340, a341)?
                        };
                        nat_add(a342, a343)?
                    };
                    let a367 = {
                        let a364 = {
                            let a352 = {
                                let a346 = {
                                    let a344 = v5;
                                    let a345 = 8u8;
                                    fixed_u8::bit_and(a344, a345)
                                };
                                let a347 = 8u8;
                                if equal(a346, a347) {
                                    8u64
                                } else {
                                    0u64
                                }
                            };
                            let a353 = {
                                let a350 = {
                                    let a348 = v5;
                                    let a349 = 4u8;
                                    fixed_u8::bit_and(a348, a349)
                                };
                                let a351 = 4u8;
                                if equal(a350, a351) {
                                    4u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a352, a353)?
                        };
                        let a365 = {
                            let a362 = {
                                let a356 = {
                                    let a354 = v5;
                                    let a355 = 2u8;
                                    fixed_u8::bit_and(a354, a355)
                                };
                                let a357 = 2u8;
                                if equal(a356, a357) {
                                    2u64
                                } else {
                                    0u64
                                }
                            };
                            let a363 = {
                                let a360 = {
                                    let a358 = v5;
                                    let a359 = 1u8;
                                    fixed_u8::bit_and(a358, a359)
                                };
                                let a361 = 1u8;
                                if equal(a360, a361) {
                                    1u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a362, a363)?
                        };
                        nat_add(a364, a365)?
                    };
                    nat_add(a366, a367)?
                }, f43(v3, v1, {
                    let a368 = v2;
                    let a369 = 1u64;
                    nat_add(a368, a369)?
                })?))
            }
        }
    }
}

pub fn f44(v0: u64) -> u64 {
    let a370 = v0;
    let a371 = 128u64;
    if nat_lt(a370, a371) {
        1u64
    } else {
        let a372 = v0;
        let a373 = 224u64;
        if nat_lt(a372, a373) {
            2u64
        } else {
            let a374 = v0;
            let a375 = 240u64;
            if nat_lt(a374, a375) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f45(v0: Bytes, v1: u64) -> R<u64> {
    let m378 = {
        let a376 = v0;
        let a377 = v1;
        index_bytes(a376, a377)
    };
    match m378 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a423 = {
                let a399 = {
                    let a387 = {
                        let a381 = {
                            let a379 = v3;
                            let a380 = 128u8;
                            fixed_u8::bit_and(a379, a380)
                        };
                        let a382 = 128u8;
                        if equal(a381, a382) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a388 = {
                        let a385 = {
                            let a383 = v3;
                            let a384 = 64u8;
                            fixed_u8::bit_and(a383, a384)
                        };
                        let a386 = 64u8;
                        if equal(a385, a386) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a387, a388)?
                };
                let a400 = {
                    let a397 = {
                        let a391 = {
                            let a389 = v3;
                            let a390 = 32u8;
                            fixed_u8::bit_and(a389, a390)
                        };
                        let a392 = 32u8;
                        if equal(a391, a392) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a398 = {
                        let a395 = {
                            let a393 = v3;
                            let a394 = 16u8;
                            fixed_u8::bit_and(a393, a394)
                        };
                        let a396 = 16u8;
                        if equal(a395, a396) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a397, a398)?
                };
                nat_add(a399, a400)?
            };
            let a424 = {
                let a421 = {
                    let a409 = {
                        let a403 = {
                            let a401 = v3;
                            let a402 = 8u8;
                            fixed_u8::bit_and(a401, a402)
                        };
                        let a404 = 8u8;
                        if equal(a403, a404) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a410 = {
                        let a407 = {
                            let a405 = v3;
                            let a406 = 4u8;
                            fixed_u8::bit_and(a405, a406)
                        };
                        let a408 = 4u8;
                        if equal(a407, a408) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a409, a410)?
                };
                let a422 = {
                    let a419 = {
                        let a413 = {
                            let a411 = v3;
                            let a412 = 2u8;
                            fixed_u8::bit_and(a411, a412)
                        };
                        let a414 = 2u8;
                        if equal(a413, a414) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a420 = {
                        let a417 = {
                            let a415 = v3;
                            let a416 = 1u8;
                            fixed_u8::bit_and(a415, a416)
                        };
                        let a418 = 1u8;
                        if equal(a417, a418) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a419, a420)?
                };
                nat_add(a421, a422)?
            };
            nat_add(a423, a424)
        }
    }
}

pub fn f46(v0: List<Str>, v1: Str) -> List<Str> {
    let m425 = v0;
    match m425.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a426 = v1.clone();
            let a427 = v2.clone();
            if equal(a426, a427) {
                List::cons(v2, v3)
            } else {
                let m430 = {
                    let a428 = v1.clone();
                    let a429 = v2.clone();
                    compare(a428, a429)
                };
                if match m430 {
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
                    List::cons(v2, f46(v3, v1))
                }
            }
        }
    }
}

pub fn f47(v0: List<Str>, v1: Str) -> List<Str> {
    let m431 = v0;
    match m431.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a432 = v1.clone();
            let a433 = v2.clone();
            if equal(a432, a433) {
                List::cons(v2, v3)
            } else {
                let m436 = {
                    let a434 = v1.clone();
                    let a435 = v2.clone();
                    compare(a434, a435)
                };
                if match m436 {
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
                    List::cons(v2, f47(v3, v1))
                }
            }
        }
    }
}

pub fn f48(v0: List<Str>, v1: Str) -> List<Str> {
    let m437 = v0;
    match m437.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a438 = v1.clone();
            let a439 = v2.clone();
            if equal(a438, a439) {
                List::cons(v2, v3)
            } else {
                let m442 = {
                    let a440 = v1.clone();
                    let a441 = v2.clone();
                    compare(a440, a441)
                };
                if match m442 {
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
                    List::cons(v2, f48(v3, v1))
                }
            }
        }
    }
}

pub fn f49(p453: u64, v1: Bytes, v2: Bytes, p454: u64) -> R<Option<u64>> {
    let m452 = (p453, p454);
    {
        let mut m452 = m452;
        loop {
            let step = {
                let (v0, v3) = m452;
                let m443 = v0;
                if m443 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m443 - 1;
                    let a448 = {
                        let a444 = v1.clone();
                        length_bytes(a444)
                    };
                    let a449 = {
                        let a446 = v3;
                        let a447 = {
                            let a445 = v2.clone();
                            length_bytes(a445)
                        };
                        nat_add(a446, a447)?
                    };
                    if nat_lt(a448, a449) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f20(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a450 = v3;
                                let a451 = 1u64;
                                nat_add(a450, a451)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m452 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f50(v0: u64) -> Bytes {
    let m458 = {
        let a455 = Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]);
        let a456 = v0;
        let a457 = 1u64;
        slice_bytes(a455, a456, a457)
    };
    match m458 {
        None => {
            Bytes::lit(&[])
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn run(p0: Adt0, p1: Adt4, p2: Adt4) -> R<Option<Adt6>> {
    f0(p0, p1, p2)
}
