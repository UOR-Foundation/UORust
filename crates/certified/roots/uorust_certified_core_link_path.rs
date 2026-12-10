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
    C0(Adt1, List<Adt7>, List<Str>, List<Adt7>, List<Adt15>, List<Adt7>, List<Adt7>, List<Str>, List<Adt16>, List<Adt17>, Option<Adt18>, Option<Str>, List<Str>),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(List<Adt2>, List<Str>, List<Str>, List<Adt3>, List<Adt2>, List<Adt6>, List<Adt7>, List<Str>, List<Str>, List<Str>, List<Adt8>, List<Adt7>, List<Adt10>, List<Adt11>, List<Adt13>, List<Adt10>, List<Adt14>, List<Adt7>),
}

#[derive(Clone)]
pub enum Adt2 {
    C0(Str, List<Str>, List<Adt3>, List<Adt4>, Option<List<Str>>, Option<List<Adt5>>, bool, Option<List<i64>>, List<Str>, List<Str>),
}

#[derive(Clone)]
pub enum Adt3 {
    C0(Str, Str),
}

#[derive(Clone)]
pub enum Adt4 {
    C0(Option<Str>, Str),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(Str, List<Adt4>),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(Adt3, Str),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(Str, Adt9),
}

#[derive(Clone)]
pub enum Adt9 {
    C0(Str, List<Str>, Str),
}

#[derive(Clone)]
pub enum Adt10 {
    C0(Str, List<Adt3>),
}

#[derive(Clone)]
pub enum Adt11 {
    C0(Adt12, Adt3),
}

#[derive(Clone)]
pub enum Adt12 {
    C0(Str, Str, Str),
}

#[derive(Clone)]
pub enum Adt13 {
    C0(Str, Adt3),
}

#[derive(Clone)]
pub enum Adt14 {
    C0(Str, Option<List<Option<Str>>>),
}

#[derive(Clone)]
pub enum Adt15 {
    C0(Str, Adt4),
}

#[derive(Clone)]
pub enum Adt16 {
    C0(Str, List<Option<Str>>),
}

#[derive(Clone)]
pub enum Adt17 {
    C0(Str, List<Option<u64>>),
}

#[derive(Clone)]
pub enum Adt18 {
    C0(List<Str>, bool),
}

#[derive(Clone)]
pub enum Adt19 {
    C0(Str, i64, Str, Str, List<Str>, u64),
}

#[derive(Clone)]
pub enum Adt20 {
    C0(List<Str>, Str),
}

#[derive(Clone)]
pub enum Adt21 {
    C0(Str, Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt22 {
    C0(Str, Str, u64),
}

#[derive(Clone)]
pub enum Adt23 {
    C0(Str, u64),
}

pub fn f0(v0: Adt0, v1: Str) -> R<Option<Str>> {
    if if f1(match v0.clone() {
        Adt0::C0(_, h1, _, _, _, _, _, _, _, _, _, _, _) => {
            h1
        }
    }, v1.clone()) {
        true
    } else {
        f2({
            let m4 = match v0.clone() {
                Adt0::C0(h3, _, _, _, _, _, _, _, _, _, _, _, _) => {
                    h3
                }
            };
            match m4 {
                Adt1::C0(_, _, _, _, _, _, _, h2, _, _, _, _, _, _, _, _, _, _) => {
                    h2
                }
            }
        }, v1.clone())
    } {
        Ok(Some(v1))
    } else {
        let v2: Str = {
            let a5 = List::cons(Str::lit("::"), List::cons(v1.clone(), List::<Str>::nil()));
            let a6 = Str::lit("");
            join(a5, a6)
        };
        let v3: Str = f3(v1.clone())?;
        let m7 = f4(v3, v0.clone());
        match m7 {
            None => {
                let a8 = f5(v1.clone(), Str::lit("::"))?;
                if bool_not(a8) {
                    let v4: List<Str> = f6(f7({
                        let m11 = match v0.clone() {
                            Adt0::C0(h10, _, _, _, _, _, _, _, _, _, _, _, _) => {
                                h10
                            }
                        };
                        match m11 {
                            Adt1::C0(_, _, _, _, _, _, h9, _, _, _, _, _, _, _, _, _, _, _) => {
                                h9
                            }
                        }
                    }), v1, v0.clone())?;
                    let m14 = {
                        let a12 = v4.clone();
                        let a13 = 0u64;
                        index_list(a12, a13)
                    };
                    match m14 {
                        None => {
                            let v5: List<Str> = f8(f9(match v0 {
                                Adt0::C0(_, h15, _, _, _, _, _, _, _, _, _, _, _) => {
                                    h15
                                }
                            }), v2);
                            let m18 = {
                                let a16 = v5.clone();
                                let a17 = 0u64;
                                index_list(a16, a17)
                            };
                            match m18 {
                                None => {
                                    Ok(None::<Str>)
                                }
                                Some(v6) => {
                                    let m21 = {
                                        let a19 = v5;
                                        let a20 = 0u64;
                                        index_list(a19, a20)
                                    };
                                    match m21 {
                                        None => {
                                            Ok(Some(v6))
                                        }
                                        Some(_) => {
                                            Ok(None::<Str>)
                                        }
                                    }
                                }
                            }
                        }
                        Some(v8) => {
                            let m24 = {
                                let a22 = v4;
                                let a23 = 0u64;
                                index_list(a22, a23)
                            };
                            match m24 {
                                None => {
                                    Ok(Some(v8))
                                }
                                Some(_) => {
                                    let v10: List<Str> = f10(f11(match v0 {
                                        Adt0::C0(_, h25, _, _, _, _, _, _, _, _, _, _, _) => {
                                            h25
                                        }
                                    }), v2);
                                    let m28 = {
                                        let a26 = v10.clone();
                                        let a27 = 0u64;
                                        index_list(a26, a27)
                                    };
                                    match m28 {
                                        None => {
                                            Ok(None::<Str>)
                                        }
                                        Some(v11) => {
                                            let m31 = {
                                                let a29 = v10;
                                                let a30 = 0u64;
                                                index_list(a29, a30)
                                            };
                                            match m31 {
                                                None => {
                                                    Ok(Some(v11))
                                                }
                                                Some(_) => {
                                                    Ok(None::<Str>)
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    let v13: List<Str> = f12(f13(match v0 {
                        Adt0::C0(_, h32, _, _, _, _, _, _, _, _, _, _, _) => {
                            h32
                        }
                    }), v2);
                    let m35 = {
                        let a33 = v13.clone();
                        let a34 = 0u64;
                        index_list(a33, a34)
                    };
                    match m35 {
                        None => {
                            Ok(None::<Str>)
                        }
                        Some(v14) => {
                            let m38 = {
                                let a36 = v13;
                                let a37 = 0u64;
                                index_list(a36, a37)
                            };
                            match m38 {
                                None => {
                                    Ok(Some(v14))
                                }
                                Some(_) => {
                                    Ok(None::<Str>)
                                }
                            }
                        }
                    }
                }
            }
            Some(v16) => {
                let m39 = v16;
                match m39.uncons() {
                    None => {
                        let a40 = f5(v1.clone(), Str::lit("::"))?;
                        if bool_not(a40) {
                            let v17: List<Str> = f14(f15({
                                let m43 = match v0.clone() {
                                    Adt0::C0(h42, _, _, _, _, _, _, _, _, _, _, _, _) => {
                                        h42
                                    }
                                };
                                match m43 {
                                    Adt1::C0(_, _, _, _, _, _, h41, _, _, _, _, _, _, _, _, _, _, _) => {
                                        h41
                                    }
                                }
                            }), v1, v0.clone())?;
                            let m46 = {
                                let a44 = v17.clone();
                                let a45 = 0u64;
                                index_list(a44, a45)
                            };
                            match m46 {
                                None => {
                                    let v18: List<Str> = f16(f17(match v0 {
                                        Adt0::C0(_, h47, _, _, _, _, _, _, _, _, _, _, _) => {
                                            h47
                                        }
                                    }), v2);
                                    let m50 = {
                                        let a48 = v18.clone();
                                        let a49 = 0u64;
                                        index_list(a48, a49)
                                    };
                                    match m50 {
                                        None => {
                                            Ok(None::<Str>)
                                        }
                                        Some(v19) => {
                                            let m53 = {
                                                let a51 = v18;
                                                let a52 = 0u64;
                                                index_list(a51, a52)
                                            };
                                            match m53 {
                                                None => {
                                                    Ok(Some(v19))
                                                }
                                                Some(_) => {
                                                    Ok(None::<Str>)
                                                }
                                            }
                                        }
                                    }
                                }
                                Some(v21) => {
                                    let m56 = {
                                        let a54 = v17;
                                        let a55 = 0u64;
                                        index_list(a54, a55)
                                    };
                                    match m56 {
                                        None => {
                                            Ok(Some(v21))
                                        }
                                        Some(_) => {
                                            let v23: List<Str> = f18(f19(match v0 {
                                                Adt0::C0(_, h57, _, _, _, _, _, _, _, _, _, _, _) => {
                                                    h57
                                                }
                                            }), v2);
                                            let m60 = {
                                                let a58 = v23.clone();
                                                let a59 = 0u64;
                                                index_list(a58, a59)
                                            };
                                            match m60 {
                                                None => {
                                                    Ok(None::<Str>)
                                                }
                                                Some(v24) => {
                                                    let m63 = {
                                                        let a61 = v23;
                                                        let a62 = 0u64;
                                                        index_list(a61, a62)
                                                    };
                                                    match m63 {
                                                        None => {
                                                            Ok(Some(v24))
                                                        }
                                                        Some(_) => {
                                                            Ok(None::<Str>)
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            let v26: List<Str> = f20(f21(match v0 {
                                Adt0::C0(_, h64, _, _, _, _, _, _, _, _, _, _, _) => {
                                    h64
                                }
                            }), v2);
                            let m67 = {
                                let a65 = v26.clone();
                                let a66 = 0u64;
                                index_list(a65, a66)
                            };
                            match m67 {
                                None => {
                                    Ok(None::<Str>)
                                }
                                Some(v27) => {
                                    let m70 = {
                                        let a68 = v26;
                                        let a69 = 0u64;
                                        index_list(a68, a69)
                                    };
                                    match m70 {
                                        None => {
                                            Ok(Some(v27))
                                        }
                                        Some(_) => {
                                            Ok(None::<Str>)
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Some((v29, v30)) => {
                        let m71 = v30;
                        match m71.uncons() {
                            None => {
                                if f22(v29.clone(), v2.clone()) {
                                    Ok(Some(v29))
                                } else {
                                    let a72 = f5(v1.clone(), Str::lit("::"))?;
                                    if bool_not(a72) {
                                        let v31: List<Str> = f23(f24({
                                            let m75 = match v0.clone() {
                                                Adt0::C0(h74, _, _, _, _, _, _, _, _, _, _, _, _) => {
                                                    h74
                                                }
                                            };
                                            match m75 {
                                                Adt1::C0(_, _, _, _, _, _, h73, _, _, _, _, _, _, _, _, _, _, _) => {
                                                    h73
                                                }
                                            }
                                        }), v1, v0.clone())?;
                                        let m78 = {
                                            let a76 = v31.clone();
                                            let a77 = 0u64;
                                            index_list(a76, a77)
                                        };
                                        match m78 {
                                            None => {
                                                let v32: List<Str> = f25(f26(match v0 {
                                                    Adt0::C0(_, h79, _, _, _, _, _, _, _, _, _, _, _) => {
                                                        h79
                                                    }
                                                }), v2);
                                                let m82 = {
                                                    let a80 = v32.clone();
                                                    let a81 = 0u64;
                                                    index_list(a80, a81)
                                                };
                                                match m82 {
                                                    None => {
                                                        Ok(None::<Str>)
                                                    }
                                                    Some(v33) => {
                                                        let m85 = {
                                                            let a83 = v32;
                                                            let a84 = 0u64;
                                                            index_list(a83, a84)
                                                        };
                                                        match m85 {
                                                            None => {
                                                                Ok(Some(v33))
                                                            }
                                                            Some(_) => {
                                                                Ok(None::<Str>)
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            Some(v35) => {
                                                let m88 = {
                                                    let a86 = v31;
                                                    let a87 = 0u64;
                                                    index_list(a86, a87)
                                                };
                                                match m88 {
                                                    None => {
                                                        Ok(Some(v35))
                                                    }
                                                    Some(_) => {
                                                        let v37: List<Str> = f27(f28(match v0 {
                                                            Adt0::C0(_, h89, _, _, _, _, _, _, _, _, _, _, _) => {
                                                                h89
                                                            }
                                                        }), v2);
                                                        let m92 = {
                                                            let a90 = v37.clone();
                                                            let a91 = 0u64;
                                                            index_list(a90, a91)
                                                        };
                                                        match m92 {
                                                            None => {
                                                                Ok(None::<Str>)
                                                            }
                                                            Some(v38) => {
                                                                let m95 = {
                                                                    let a93 = v37;
                                                                    let a94 = 0u64;
                                                                    index_list(a93, a94)
                                                                };
                                                                match m95 {
                                                                    None => {
                                                                        Ok(Some(v38))
                                                                    }
                                                                    Some(_) => {
                                                                        Ok(None::<Str>)
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        let v40: List<Str> = f29(f30(match v0 {
                                            Adt0::C0(_, h96, _, _, _, _, _, _, _, _, _, _, _) => {
                                                h96
                                            }
                                        }), v2);
                                        let m99 = {
                                            let a97 = v40.clone();
                                            let a98 = 0u64;
                                            index_list(a97, a98)
                                        };
                                        match m99 {
                                            None => {
                                                Ok(None::<Str>)
                                            }
                                            Some(v41) => {
                                                let m102 = {
                                                    let a100 = v40;
                                                    let a101 = 0u64;
                                                    index_list(a100, a101)
                                                };
                                                match m102 {
                                                    None => {
                                                        Ok(Some(v41))
                                                    }
                                                    Some(_) => {
                                                        Ok(None::<Str>)
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            Some((_, _)) => {
                                let a103 = f5(v1.clone(), Str::lit("::"))?;
                                if bool_not(a103) {
                                    let v45: List<Str> = f31(f32({
                                        let m106 = match v0.clone() {
                                            Adt0::C0(h105, _, _, _, _, _, _, _, _, _, _, _, _) => {
                                                h105
                                            }
                                        };
                                        match m106 {
                                            Adt1::C0(_, _, _, _, _, _, h104, _, _, _, _, _, _, _, _, _, _, _) => {
                                                h104
                                            }
                                        }
                                    }), v1, v0.clone())?;
                                    let m109 = {
                                        let a107 = v45.clone();
                                        let a108 = 0u64;
                                        index_list(a107, a108)
                                    };
                                    match m109 {
                                        None => {
                                            let v46: List<Str> = f33(f34(match v0 {
                                                Adt0::C0(_, h110, _, _, _, _, _, _, _, _, _, _, _) => {
                                                    h110
                                                }
                                            }), v2);
                                            let m113 = {
                                                let a111 = v46.clone();
                                                let a112 = 0u64;
                                                index_list(a111, a112)
                                            };
                                            match m113 {
                                                None => {
                                                    Ok(None::<Str>)
                                                }
                                                Some(v47) => {
                                                    let m116 = {
                                                        let a114 = v46;
                                                        let a115 = 0u64;
                                                        index_list(a114, a115)
                                                    };
                                                    match m116 {
                                                        None => {
                                                            Ok(Some(v47))
                                                        }
                                                        Some(_) => {
                                                            Ok(None::<Str>)
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        Some(v49) => {
                                            let m119 = {
                                                let a117 = v45;
                                                let a118 = 0u64;
                                                index_list(a117, a118)
                                            };
                                            match m119 {
                                                None => {
                                                    Ok(Some(v49))
                                                }
                                                Some(_) => {
                                                    let v51: List<Str> = f35(f36(match v0 {
                                                        Adt0::C0(_, h120, _, _, _, _, _, _, _, _, _, _, _) => {
                                                            h120
                                                        }
                                                    }), v2);
                                                    let m123 = {
                                                        let a121 = v51.clone();
                                                        let a122 = 0u64;
                                                        index_list(a121, a122)
                                                    };
                                                    match m123 {
                                                        None => {
                                                            Ok(None::<Str>)
                                                        }
                                                        Some(v52) => {
                                                            let m126 = {
                                                                let a124 = v51;
                                                                let a125 = 0u64;
                                                                index_list(a124, a125)
                                                            };
                                                            match m126 {
                                                                None => {
                                                                    Ok(Some(v52))
                                                                }
                                                                Some(_) => {
                                                                    Ok(None::<Str>)
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    let v54: List<Str> = f37(f38(match v0 {
                                        Adt0::C0(_, h127, _, _, _, _, _, _, _, _, _, _, _) => {
                                            h127
                                        }
                                    }), v2);
                                    let m130 = {
                                        let a128 = v54.clone();
                                        let a129 = 0u64;
                                        index_list(a128, a129)
                                    };
                                    match m130 {
                                        None => {
                                            Ok(None::<Str>)
                                        }
                                        Some(v55) => {
                                            let m133 = {
                                                let a131 = v54;
                                                let a132 = 0u64;
                                                index_list(a131, a132)
                                            };
                                            match m133 {
                                                None => {
                                                    Ok(Some(v55))
                                                }
                                                Some(_) => {
                                                    Ok(None::<Str>)
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f1(p139: List<Adt7>, v1: Str) -> bool {
    let m138 = p139;
    {
        let mut m138 = m138;
        loop {
            let step = {
                let v0 = m138;
                let m134 = v0;
                match m134.uncons() {
                    None => {
                        Err::<List<Adt7>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a136 = match v2 {
                            Adt7::C0(h135, _) => {
                                h135
                            }
                        };
                        let a137 = v1.clone();
                        if equal(a136, a137) {
                            Err::<List<Adt7>, bool>(true)
                        } else {
                            Ok::<List<Adt7>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m138 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f2(p144: List<Str>, v1: Str) -> bool {
    let m143 = p144;
    {
        let mut m143 = m143;
        loop {
            let step = {
                let v0 = m143;
                let m140 = v0;
                match m140.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a141 = v2;
                        let a142 = v1.clone();
                        if equal(a141, a142) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m143 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f3(v0: Str) -> R<Str> {
    let m150 = {
        let a148 = f39(v0.clone())?;
        let a149 = {
            let a146 = {
                let a145 = f39(v0.clone())?;
                length_list(a145)
            };
            let a147 = 1u64;
            nat_sub(a146, a147)
        };
        index_list(a148, a149)
    };
    match m150 {
        None => {
            Ok(v0)
        }
        Some(v1) => {
            Ok(v1)
        }
    }
}

pub fn f4(v0: Str, v1: Adt0) -> Option<List<Str>> {
    let m152 = f40(match v1 {
        Adt0::C0(_, _, _, h151, _, _, _, _, _, _, _, _, _) => {
            h151
        }
    }, v0);
    match m152 {
        None => {
            None::<List<Str>>
        }
        Some(v2) => {
            Some(v2)
        }
    }
}

pub fn f5(v0: Str, v1: Str) -> R<bool> {
    let m153 = f41(v0, v1)?;
    match m153 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f6(v0: List<Str>, v1: Str, v2: Adt0) -> R<List<Str>> {
    let m154 = v0;
    match m154.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v3, v4)) => {
            if if if f42(v1.clone(), v3.clone())? {
                let a156 = f43(match v2.clone() {
                    Adt0::C0(_, _, _, _, _, _, _, h155, _, _, _, _, _) => {
                        h155
                    }
                }, v3.clone());
                bool_not(a156)
            } else {
                false
            } {
                if f44(match v2.clone() {
                    Adt0::C0(_, h157, _, _, _, _, _, _, _, _, _, _, _) => {
                        h157
                    }
                }, v3.clone()) {
                    true
                } else {
                    f45({
                        let m160 = match v2.clone() {
                            Adt0::C0(h159, _, _, _, _, _, _, _, _, _, _, _, _) => {
                                h159
                            }
                        };
                        match m160 {
                            Adt1::C0(_, _, _, _, _, _, _, h158, _, _, _, _, _, _, _, _, _, _) => {
                                h158
                            }
                        }
                    }, v3.clone())
                }
            } else {
                false
            } {
                Ok(List::cons(v3, f6(v4, v1, v2)?))
            } else {
                f6(v4, v1, v2)
            }
        }
    }
}

pub fn f7(v0: List<Adt7>) -> List<Str> {
    let m161 = v0;
    match m161.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h162, _) => {
                    h162
                }
            }, f7(v2))
        }
    }
}

pub fn f8(v0: List<Str>, v1: Str) -> List<Str> {
    let m163 = v0;
    match m163.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f22(v2.clone(), v1.clone()) {
                List::cons(v2, f8(v3, v1))
            } else {
                f8(v3, v1)
            }
        }
    }
}

pub fn f9(v0: List<Adt7>) -> List<Str> {
    let m164 = v0;
    match m164.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h165, _) => {
                    h165
                }
            }, f9(v2))
        }
    }
}

pub fn f10(v0: List<Str>, v1: Str) -> List<Str> {
    let m166 = v0;
    match m166.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f22(v2.clone(), v1.clone()) {
                List::cons(v2, f10(v3, v1))
            } else {
                f10(v3, v1)
            }
        }
    }
}

pub fn f11(v0: List<Adt7>) -> List<Str> {
    let m167 = v0;
    match m167.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h168, _) => {
                    h168
                }
            }, f11(v2))
        }
    }
}

pub fn f12(v0: List<Str>, v1: Str) -> List<Str> {
    let m169 = v0;
    match m169.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f22(v2.clone(), v1.clone()) {
                List::cons(v2, f12(v3, v1))
            } else {
                f12(v3, v1)
            }
        }
    }
}

pub fn f13(v0: List<Adt7>) -> List<Str> {
    let m170 = v0;
    match m170.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h171, _) => {
                    h171
                }
            }, f13(v2))
        }
    }
}

pub fn f14(v0: List<Str>, v1: Str, v2: Adt0) -> R<List<Str>> {
    let m172 = v0;
    match m172.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v3, v4)) => {
            if if if f46(v1.clone(), v3.clone())? {
                let a174 = f47(match v2.clone() {
                    Adt0::C0(_, _, _, _, _, _, _, h173, _, _, _, _, _) => {
                        h173
                    }
                }, v3.clone());
                bool_not(a174)
            } else {
                false
            } {
                if f48(match v2.clone() {
                    Adt0::C0(_, h175, _, _, _, _, _, _, _, _, _, _, _) => {
                        h175
                    }
                }, v3.clone()) {
                    true
                } else {
                    f49({
                        let m178 = match v2.clone() {
                            Adt0::C0(h177, _, _, _, _, _, _, _, _, _, _, _, _) => {
                                h177
                            }
                        };
                        match m178 {
                            Adt1::C0(_, _, _, _, _, _, _, h176, _, _, _, _, _, _, _, _, _, _) => {
                                h176
                            }
                        }
                    }, v3.clone())
                }
            } else {
                false
            } {
                Ok(List::cons(v3, f14(v4, v1, v2)?))
            } else {
                f14(v4, v1, v2)
            }
        }
    }
}

pub fn f15(v0: List<Adt7>) -> List<Str> {
    let m179 = v0;
    match m179.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h180, _) => {
                    h180
                }
            }, f15(v2))
        }
    }
}

pub fn f16(v0: List<Str>, v1: Str) -> List<Str> {
    let m181 = v0;
    match m181.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f22(v2.clone(), v1.clone()) {
                List::cons(v2, f16(v3, v1))
            } else {
                f16(v3, v1)
            }
        }
    }
}

pub fn f17(v0: List<Adt7>) -> List<Str> {
    let m182 = v0;
    match m182.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h183, _) => {
                    h183
                }
            }, f17(v2))
        }
    }
}

pub fn f18(v0: List<Str>, v1: Str) -> List<Str> {
    let m184 = v0;
    match m184.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f22(v2.clone(), v1.clone()) {
                List::cons(v2, f18(v3, v1))
            } else {
                f18(v3, v1)
            }
        }
    }
}

pub fn f19(v0: List<Adt7>) -> List<Str> {
    let m185 = v0;
    match m185.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h186, _) => {
                    h186
                }
            }, f19(v2))
        }
    }
}

pub fn f20(v0: List<Str>, v1: Str) -> List<Str> {
    let m187 = v0;
    match m187.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f22(v2.clone(), v1.clone()) {
                List::cons(v2, f20(v3, v1))
            } else {
                f20(v3, v1)
            }
        }
    }
}

pub fn f21(v0: List<Adt7>) -> List<Str> {
    let m188 = v0;
    match m188.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h189, _) => {
                    h189
                }
            }, f21(v2))
        }
    }
}

pub fn f22(v0: Str, v1: Str) -> bool {
    let v2: Bytes = {
        let a190 = v0;
        utf8_encode(a190)
    };
    let v3: Bytes = {
        let a191 = v1;
        utf8_encode(a191)
    };
    let v4: u64 = {
        let a192 = v2.clone();
        length_bytes(a192)
    };
    let v5: u64 = {
        let a193 = v3.clone();
        length_bytes(a193)
    };
    let a194 = v5;
    let a195 = v4;
    if nat_le(a194, a195) {
        f50(v2, {
            let a196 = v4;
            let a197 = v5;
            nat_sub(a196, a197)
        }, v3)
    } else {
        false
    }
}

pub fn f23(v0: List<Str>, v1: Str, v2: Adt0) -> R<List<Str>> {
    let m198 = v0;
    match m198.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v3, v4)) => {
            if if if f51(v1.clone(), v3.clone())? {
                let a200 = f52(match v2.clone() {
                    Adt0::C0(_, _, _, _, _, _, _, h199, _, _, _, _, _) => {
                        h199
                    }
                }, v3.clone());
                bool_not(a200)
            } else {
                false
            } {
                if f53(match v2.clone() {
                    Adt0::C0(_, h201, _, _, _, _, _, _, _, _, _, _, _) => {
                        h201
                    }
                }, v3.clone()) {
                    true
                } else {
                    f54({
                        let m204 = match v2.clone() {
                            Adt0::C0(h203, _, _, _, _, _, _, _, _, _, _, _, _) => {
                                h203
                            }
                        };
                        match m204 {
                            Adt1::C0(_, _, _, _, _, _, _, h202, _, _, _, _, _, _, _, _, _, _) => {
                                h202
                            }
                        }
                    }, v3.clone())
                }
            } else {
                false
            } {
                Ok(List::cons(v3, f23(v4, v1, v2)?))
            } else {
                f23(v4, v1, v2)
            }
        }
    }
}

pub fn f24(v0: List<Adt7>) -> List<Str> {
    let m205 = v0;
    match m205.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h206, _) => {
                    h206
                }
            }, f24(v2))
        }
    }
}

pub fn f25(v0: List<Str>, v1: Str) -> List<Str> {
    let m207 = v0;
    match m207.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f22(v2.clone(), v1.clone()) {
                List::cons(v2, f25(v3, v1))
            } else {
                f25(v3, v1)
            }
        }
    }
}

pub fn f26(v0: List<Adt7>) -> List<Str> {
    let m208 = v0;
    match m208.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h209, _) => {
                    h209
                }
            }, f26(v2))
        }
    }
}

pub fn f27(v0: List<Str>, v1: Str) -> List<Str> {
    let m210 = v0;
    match m210.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f22(v2.clone(), v1.clone()) {
                List::cons(v2, f27(v3, v1))
            } else {
                f27(v3, v1)
            }
        }
    }
}

pub fn f28(v0: List<Adt7>) -> List<Str> {
    let m211 = v0;
    match m211.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h212, _) => {
                    h212
                }
            }, f28(v2))
        }
    }
}

pub fn f29(v0: List<Str>, v1: Str) -> List<Str> {
    let m213 = v0;
    match m213.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f22(v2.clone(), v1.clone()) {
                List::cons(v2, f29(v3, v1))
            } else {
                f29(v3, v1)
            }
        }
    }
}

pub fn f30(v0: List<Adt7>) -> List<Str> {
    let m214 = v0;
    match m214.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h215, _) => {
                    h215
                }
            }, f30(v2))
        }
    }
}

pub fn f31(v0: List<Str>, v1: Str, v2: Adt0) -> R<List<Str>> {
    let m216 = v0;
    match m216.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v3, v4)) => {
            if if if f55(v1.clone(), v3.clone())? {
                let a218 = f56(match v2.clone() {
                    Adt0::C0(_, _, _, _, _, _, _, h217, _, _, _, _, _) => {
                        h217
                    }
                }, v3.clone());
                bool_not(a218)
            } else {
                false
            } {
                if f57(match v2.clone() {
                    Adt0::C0(_, h219, _, _, _, _, _, _, _, _, _, _, _) => {
                        h219
                    }
                }, v3.clone()) {
                    true
                } else {
                    f58({
                        let m222 = match v2.clone() {
                            Adt0::C0(h221, _, _, _, _, _, _, _, _, _, _, _, _) => {
                                h221
                            }
                        };
                        match m222 {
                            Adt1::C0(_, _, _, _, _, _, _, h220, _, _, _, _, _, _, _, _, _, _) => {
                                h220
                            }
                        }
                    }, v3.clone())
                }
            } else {
                false
            } {
                Ok(List::cons(v3, f31(v4, v1, v2)?))
            } else {
                f31(v4, v1, v2)
            }
        }
    }
}

pub fn f32(v0: List<Adt7>) -> List<Str> {
    let m223 = v0;
    match m223.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h224, _) => {
                    h224
                }
            }, f32(v2))
        }
    }
}

pub fn f33(v0: List<Str>, v1: Str) -> List<Str> {
    let m225 = v0;
    match m225.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f22(v2.clone(), v1.clone()) {
                List::cons(v2, f33(v3, v1))
            } else {
                f33(v3, v1)
            }
        }
    }
}

pub fn f34(v0: List<Adt7>) -> List<Str> {
    let m226 = v0;
    match m226.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h227, _) => {
                    h227
                }
            }, f34(v2))
        }
    }
}

pub fn f35(v0: List<Str>, v1: Str) -> List<Str> {
    let m228 = v0;
    match m228.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f22(v2.clone(), v1.clone()) {
                List::cons(v2, f35(v3, v1))
            } else {
                f35(v3, v1)
            }
        }
    }
}

pub fn f36(v0: List<Adt7>) -> List<Str> {
    let m229 = v0;
    match m229.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h230, _) => {
                    h230
                }
            }, f36(v2))
        }
    }
}

pub fn f37(v0: List<Str>, v1: Str) -> List<Str> {
    let m231 = v0;
    match m231.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f22(v2.clone(), v1.clone()) {
                List::cons(v2, f37(v3, v1))
            } else {
                f37(v3, v1)
            }
        }
    }
}

pub fn f38(v0: List<Adt7>) -> List<Str> {
    let m232 = v0;
    match m232.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt7::C0(h233, _) => {
                    h233
                }
            }, f38(v2))
        }
    }
}

pub fn f39(v0: Str) -> R<List<Str>> {
    let v1: List<Str> = List::<Str>::nil();
    let v2: Adt3 = Adt3::C0(Str::lit(""), Str::lit(""));
    let v3: Str = match v2.clone() {
        Adt3::C0(h234, _) => {
            h234
        }
    };
    let v4: Str = match v2 {
        Adt3::C0(_, h235) => {
            h235
        }
    };
    let v5: i64 = 0i64;
    let v6: Str = Str::lit(" ");
    let v7: u64 = 0u64;
    let v8: Adt19 = f59(f60(v0.clone())?, Adt19::C0(v3, v5, v4, v6, v1, v7));
    let v9: Str = match v8.clone() {
        Adt19::C0(h236, _, _, _, _, _) => {
            h236
        }
    };
    let _: i64 = match v8.clone() {
        Adt19::C0(_, h237, _, _, _, _) => {
            h237
        }
    };
    let v11: Str = match v8.clone() {
        Adt19::C0(_, _, h238, _, _, _) => {
            h238
        }
    };
    let _: Str = match v8.clone() {
        Adt19::C0(_, _, _, h239, _, _) => {
            h239
        }
    };
    let v13: List<Str> = match v8.clone() {
        Adt19::C0(_, _, _, _, h240, _) => {
            h240
        }
    };
    let v14: u64 = match v8 {
        Adt19::C0(_, _, _, _, _, h241) => {
            h241
        }
    };
    let v16: Str = {
        let a242 = v14;
        let a243 = 1u64;
        if nat_eq(a242, a243) {
            let v15: Str = {
                let a244 = List::cons(v9, List::cons(Str::lit(":"), List::<Str>::nil()));
                let a245 = Str::lit("");
                join(a244, a245)
            };
            v15
        } else {
            v9
        }
    };
    let v22: Adt7 = {
        let a246 = v14;
        let a247 = 2u64;
        if nat_eq(a246, a247) {
            let v17: List<Str> = {
                let a248 = v13;
                let a249 = List::cons(v16, List::<Str>::nil());
                append_list(a248, a249)
            };
            let v18: Str = Str::lit("");
            Adt7::C0(v18, v17)
        } else {
            let v21: Str = {
                let a250 = 3u64;
                let a251 = v14;
                if nat_le(a250, a251) {
                    let v19: Str = {
                        let a252 = List::cons(v16, List::cons(Str::lit("::"), List::<Str>::nil()));
                        let a253 = Str::lit("");
                        join(a252, a253)
                    };
                    let v20: Str = {
                        let a254 = List::cons(v19, List::cons(v11, List::<Str>::nil()));
                        let a255 = Str::lit("");
                        join(a254, a255)
                    };
                    v20
                } else {
                    v16
                }
            };
            Adt7::C0(v21, v13)
        }
    };
    let v23: Str = match v22.clone() {
        Adt7::C0(h256, _) => {
            h256
        }
    };
    let v24: List<Str> = match v22 {
        Adt7::C0(_, h257) => {
            h257
        }
    };
    let v25: List<Str> = {
        let a258 = v24;
        let a259 = List::cons(v23, List::<Str>::nil());
        append_list(a258, a259)
    };
    let v26: List<Str> = List::<Str>::nil();
    let v27: Str = v0;
    let v28: Adt20 = f61(v25, Adt20::C0(v26, v27));
    let v29: List<Str> = match v28.clone() {
        Adt20::C0(h260, _) => {
            h260
        }
    };
    let _: Str = match v28 {
        Adt20::C0(_, h261) => {
            h261
        }
    };
    Ok(v29)
}

pub fn f40(p268: List<Adt7>, v1: Str) -> Option<List<Str>> {
    let m267 = p268;
    {
        let mut m267 = m267;
        loop {
            let step = {
                let v0 = m267;
                let m262 = v0;
                match m262.uncons() {
                    None => {
                        Err::<List<Adt7>, Option<List<Str>>>(None::<List<Str>>)
                    }
                    Some((v2, v3)) => {
                        let a264 = match v2.clone() {
                            Adt7::C0(h263, _) => {
                                h263
                            }
                        };
                        let a265 = v1.clone();
                        if equal(a264, a265) {
                            Err::<List<Adt7>, Option<List<Str>>>(Some(match v2 {
                                Adt7::C0(_, h266) => {
                                    h266
                                }
                            }))
                        } else {
                            Ok::<List<Adt7>, Option<List<Str>>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m267 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f41(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a269 = v0;
        utf8_encode(a269)
    };
    f62({
        let a271 = {
            let a270 = v2.clone();
            length_bytes(a270)
        };
        let a272 = 1u64;
        nat_add(a271, a272)?
    }, v2, {
        let a273 = v1;
        utf8_encode(a273)
    }, 0u64)
}

pub fn f42(v0: Str, v1: Str) -> R<bool> {
    let m279 = {
        let a277 = f39(v1.clone())?;
        let a278 = {
            let a275 = {
                let a274 = f39(v1)?;
                length_list(a274)
            };
            let a276 = 1u64;
            nat_sub(a275, a276)
        };
        index_list(a277, a278)
    };
    match m279 {
        None => {
            let m280 = Some(v0);
            match m280 {
                None => {
                    Ok(true)
                }
                Some(_) => {
                    Ok(false)
                }
            }
        }
        Some(v3) => {
            let m281 = Some(v0);
            match m281 {
                None => {
                    Ok(false)
                }
                Some(v4) => {
                    let a282 = v3;
                    let a283 = v4;
                    Ok(equal(a282, a283))
                }
            }
        }
    }
}

pub fn f43(p288: List<Str>, v1: Str) -> bool {
    let m287 = p288;
    {
        let mut m287 = m287;
        loop {
            let step = {
                let v0 = m287;
                let m284 = v0;
                match m284.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a285 = v2;
                        let a286 = v1.clone();
                        if equal(a285, a286) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m287 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f44(p294: List<Adt7>, v1: Str) -> bool {
    let m293 = p294;
    {
        let mut m293 = m293;
        loop {
            let step = {
                let v0 = m293;
                let m289 = v0;
                match m289.uncons() {
                    None => {
                        Err::<List<Adt7>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a291 = match v2 {
                            Adt7::C0(h290, _) => {
                                h290
                            }
                        };
                        let a292 = v1.clone();
                        if equal(a291, a292) {
                            Err::<List<Adt7>, bool>(true)
                        } else {
                            Ok::<List<Adt7>, bool>(v3)
                        }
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

pub fn f45(p299: List<Str>, v1: Str) -> bool {
    let m298 = p299;
    {
        let mut m298 = m298;
        loop {
            let step = {
                let v0 = m298;
                let m295 = v0;
                match m295.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a296 = v2;
                        let a297 = v1.clone();
                        if equal(a296, a297) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m298 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f46(v0: Str, v1: Str) -> R<bool> {
    let m305 = {
        let a303 = f39(v1.clone())?;
        let a304 = {
            let a301 = {
                let a300 = f39(v1)?;
                length_list(a300)
            };
            let a302 = 1u64;
            nat_sub(a301, a302)
        };
        index_list(a303, a304)
    };
    match m305 {
        None => {
            let m306 = Some(v0);
            match m306 {
                None => {
                    Ok(true)
                }
                Some(_) => {
                    Ok(false)
                }
            }
        }
        Some(v3) => {
            let m307 = Some(v0);
            match m307 {
                None => {
                    Ok(false)
                }
                Some(v4) => {
                    let a308 = v3;
                    let a309 = v4;
                    Ok(equal(a308, a309))
                }
            }
        }
    }
}

pub fn f47(p314: List<Str>, v1: Str) -> bool {
    let m313 = p314;
    {
        let mut m313 = m313;
        loop {
            let step = {
                let v0 = m313;
                let m310 = v0;
                match m310.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a311 = v2;
                        let a312 = v1.clone();
                        if equal(a311, a312) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m313 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f48(p320: List<Adt7>, v1: Str) -> bool {
    let m319 = p320;
    {
        let mut m319 = m319;
        loop {
            let step = {
                let v0 = m319;
                let m315 = v0;
                match m315.uncons() {
                    None => {
                        Err::<List<Adt7>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a317 = match v2 {
                            Adt7::C0(h316, _) => {
                                h316
                            }
                        };
                        let a318 = v1.clone();
                        if equal(a317, a318) {
                            Err::<List<Adt7>, bool>(true)
                        } else {
                            Ok::<List<Adt7>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m319 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f49(p325: List<Str>, v1: Str) -> bool {
    let m324 = p325;
    {
        let mut m324 = m324;
        loop {
            let step = {
                let v0 = m324;
                let m321 = v0;
                match m321.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a322 = v2;
                        let a323 = v1.clone();
                        if equal(a322, a323) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m324 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f50(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m330 = {
        let a327 = v0;
        let a328 = v1;
        let a329 = {
            let a326 = v2.clone();
            length_bytes(a326)
        };
        slice_bytes(a327, a328, a329)
    };
    match m330 {
        None => {
            false
        }
        Some(v3) => {
            let a331 = v3;
            let a332 = v2;
            equal(a331, a332)
        }
    }
}

pub fn f51(v0: Str, v1: Str) -> R<bool> {
    let m338 = {
        let a336 = f39(v1.clone())?;
        let a337 = {
            let a334 = {
                let a333 = f39(v1)?;
                length_list(a333)
            };
            let a335 = 1u64;
            nat_sub(a334, a335)
        };
        index_list(a336, a337)
    };
    match m338 {
        None => {
            let m339 = Some(v0);
            match m339 {
                None => {
                    Ok(true)
                }
                Some(_) => {
                    Ok(false)
                }
            }
        }
        Some(v3) => {
            let m340 = Some(v0);
            match m340 {
                None => {
                    Ok(false)
                }
                Some(v4) => {
                    let a341 = v3;
                    let a342 = v4;
                    Ok(equal(a341, a342))
                }
            }
        }
    }
}

pub fn f52(p347: List<Str>, v1: Str) -> bool {
    let m346 = p347;
    {
        let mut m346 = m346;
        loop {
            let step = {
                let v0 = m346;
                let m343 = v0;
                match m343.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a344 = v2;
                        let a345 = v1.clone();
                        if equal(a344, a345) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m346 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f53(p353: List<Adt7>, v1: Str) -> bool {
    let m352 = p353;
    {
        let mut m352 = m352;
        loop {
            let step = {
                let v0 = m352;
                let m348 = v0;
                match m348.uncons() {
                    None => {
                        Err::<List<Adt7>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a350 = match v2 {
                            Adt7::C0(h349, _) => {
                                h349
                            }
                        };
                        let a351 = v1.clone();
                        if equal(a350, a351) {
                            Err::<List<Adt7>, bool>(true)
                        } else {
                            Ok::<List<Adt7>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m352 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f54(p358: List<Str>, v1: Str) -> bool {
    let m357 = p358;
    {
        let mut m357 = m357;
        loop {
            let step = {
                let v0 = m357;
                let m354 = v0;
                match m354.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a355 = v2;
                        let a356 = v1.clone();
                        if equal(a355, a356) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m357 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f55(v0: Str, v1: Str) -> R<bool> {
    let m364 = {
        let a362 = f39(v1.clone())?;
        let a363 = {
            let a360 = {
                let a359 = f39(v1)?;
                length_list(a359)
            };
            let a361 = 1u64;
            nat_sub(a360, a361)
        };
        index_list(a362, a363)
    };
    match m364 {
        None => {
            let m365 = Some(v0);
            match m365 {
                None => {
                    Ok(true)
                }
                Some(_) => {
                    Ok(false)
                }
            }
        }
        Some(v3) => {
            let m366 = Some(v0);
            match m366 {
                None => {
                    Ok(false)
                }
                Some(v4) => {
                    let a367 = v3;
                    let a368 = v4;
                    Ok(equal(a367, a368))
                }
            }
        }
    }
}

pub fn f56(p373: List<Str>, v1: Str) -> bool {
    let m372 = p373;
    {
        let mut m372 = m372;
        loop {
            let step = {
                let v0 = m372;
                let m369 = v0;
                match m369.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a370 = v2;
                        let a371 = v1.clone();
                        if equal(a370, a371) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m372 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f57(p379: List<Adt7>, v1: Str) -> bool {
    let m378 = p379;
    {
        let mut m378 = m378;
        loop {
            let step = {
                let v0 = m378;
                let m374 = v0;
                match m374.uncons() {
                    None => {
                        Err::<List<Adt7>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a376 = match v2 {
                            Adt7::C0(h375, _) => {
                                h375
                            }
                        };
                        let a377 = v1.clone();
                        if equal(a376, a377) {
                            Err::<List<Adt7>, bool>(true)
                        } else {
                            Ok::<List<Adt7>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m378 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f58(p384: List<Str>, v1: Str) -> bool {
    let m383 = p384;
    {
        let mut m383 = m383;
        loop {
            let step = {
                let v0 = m383;
                let m380 = v0;
                match m380.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a381 = v2;
                        let a382 = v1.clone();
                        if equal(a381, a382) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m383 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f59(p472: List<Str>, p473: Adt19) -> Adt19 {
    let m471 = (p472, p473);
    {
        let mut m471 = m471;
        loop {
            let step = {
                let (v0, v1) = m471;
                let m385 = v0;
                match m385.uncons() {
                    None => {
                        Err::<(List<Str>, Adt19), Adt19>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: Str = match v1.clone() {
                            Adt19::C0(h386, _, _, _, _, _) => {
                                h386
                            }
                        };
                        let v5: i64 = match v1.clone() {
                            Adt19::C0(_, h387, _, _, _, _) => {
                                h387
                            }
                        };
                        let v6: Str = match v1.clone() {
                            Adt19::C0(_, _, h388, _, _, _) => {
                                h388
                            }
                        };
                        let v7: Str = match v1.clone() {
                            Adt19::C0(_, _, _, h389, _, _) => {
                                h389
                            }
                        };
                        let v8: List<Str> = match v1.clone() {
                            Adt19::C0(_, _, _, _, h390, _) => {
                                h390
                            }
                        };
                        let v9: u64 = match v1 {
                            Adt19::C0(_, _, _, _, _, h391) => {
                                h391
                            }
                        };
                        let v10: u64 = v9;
                        let v11: u64 = {
                            let a392 = v10;
                            let a393 = 1u64;
                            if nat_eq(a392, a393) {
                                let a394 = v2.clone();
                                let a395 = Str::lit(":");
                                if equal(a394, a395) {
                                    2u64
                                } else {
                                    0u64
                                }
                            } else {
                                let a396 = v10;
                                let a397 = 2u64;
                                if nat_eq(a396, a397) {
                                    let a398 = v2.clone();
                                    let a399 = Str::lit("<");
                                    if equal(a398, a399) {
                                        3u64
                                    } else {
                                        0u64
                                    }
                                } else {
                                    let a400 = v10;
                                    let a401 = 3u64;
                                    if if nat_eq(a400, a401) {
                                        let a402 = v2.clone();
                                        let a403 = Str::lit("i");
                                        equal(a402, a403)
                                    } else {
                                        false
                                    } {
                                        4u64
                                    } else {
                                        let a404 = v10;
                                        let a405 = 4u64;
                                        if if nat_eq(a404, a405) {
                                            let a406 = v2.clone();
                                            let a407 = Str::lit("m");
                                            equal(a406, a407)
                                        } else {
                                            false
                                        } {
                                            5u64
                                        } else {
                                            let a408 = v10;
                                            let a409 = 5u64;
                                            if if nat_eq(a408, a409) {
                                                let a410 = v2.clone();
                                                let a411 = Str::lit("p");
                                                equal(a410, a411)
                                            } else {
                                                false
                                            } {
                                                6u64
                                            } else {
                                                let a412 = v10;
                                                let a413 = 6u64;
                                                if if nat_eq(a412, a413) {
                                                    let a414 = v2.clone();
                                                    let a415 = Str::lit("l");
                                                    equal(a414, a415)
                                                } else {
                                                    false
                                                } {
                                                    7u64
                                                } else {
                                                    0u64
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        };
                        let v13: Str = {
                            let a416 = v10;
                            let a417 = 1u64;
                            if if nat_eq(a416, a417) {
                                let a418 = v11;
                                let a419 = 0u64;
                                nat_eq(a418, a419)
                            } else {
                                false
                            } {
                                let v12: Str = {
                                    let a420 = List::cons(v4, List::cons(Str::lit(":"), List::<Str>::nil()));
                                    let a421 = Str::lit("");
                                    join(a420, a421)
                                };
                                v12
                            } else {
                                v4
                            }
                        };
                        let v23: Adt21 = {
                            let a422 = v10;
                            let a423 = 2u64;
                            if if if nat_eq(a422, a423) {
                                let a424 = v11;
                                let a425 = 0u64;
                                nat_eq(a424, a425)
                            } else {
                                false
                            } {
                                true
                            } else {
                                let a426 = v10;
                                let a427 = 7u64;
                                if nat_eq(a426, a427) {
                                    let a428 = v2.clone();
                                    let a429 = Str::lit(" ");
                                    equal(a428, a429)
                                } else {
                                    false
                                }
                            } {
                                let v14: List<Str> = {
                                    let a430 = v8;
                                    let a431 = List::cons(v13, List::<Str>::nil());
                                    append_list(a430, a431)
                                };
                                let v15: Str = v6;
                                let v16: Str = Str::lit("");
                                Adt21::C0(v15, v16, v14)
                            } else {
                                let v20: Adt3 = {
                                    let a432 = 3u64;
                                    let a433 = v10;
                                    if if nat_le(a432, a433) {
                                        let a434 = v11;
                                        let a435 = 0u64;
                                        nat_eq(a434, a435)
                                    } else {
                                        false
                                    } {
                                        let v17: Str = {
                                            let a436 = List::cons(v13, List::cons(Str::lit("::"), List::<Str>::nil()));
                                            let a437 = Str::lit("");
                                            join(a436, a437)
                                        };
                                        let v18: Str = {
                                            let a438 = List::cons(v17, List::cons(v6, List::<Str>::nil()));
                                            let a439 = Str::lit("");
                                            join(a438, a439)
                                        };
                                        let v19: Str = Str::lit("");
                                        Adt3::C0(v18, v19)
                                    } else {
                                        Adt3::C0(v13, v6)
                                    }
                                };
                                let v21: Str = match v20.clone() {
                                    Adt3::C0(h440, _) => {
                                        h440
                                    }
                                };
                                let v22: Str = match v20 {
                                    Adt3::C0(_, h441) => {
                                        h441
                                    }
                                };
                                Adt21::C0(v21, v22, v8)
                            }
                        };
                        let v24: Str = match v23.clone() {
                            Adt21::C0(h442, _, _) => {
                                h442
                            }
                        };
                        let v25: Str = match v23.clone() {
                            Adt21::C0(_, h443, _) => {
                                h443
                            }
                        };
                        let v26: List<Str> = match v23 {
                            Adt21::C0(_, _, h444) => {
                                h444
                            }
                        };
                        let v36: Adt22 = {
                            let a445 = 3u64;
                            let a446 = v11;
                            if nat_le(a445, a446) {
                                let v27: Str = {
                                    let a447 = List::cons(v25, List::cons(v2.clone(), List::<Str>::nil()));
                                    let a448 = Str::lit("");
                                    join(a447, a448)
                                };
                                Adt22::C0(v24, v27, v11)
                            } else {
                                let v33: Adt23 = {
                                    let a449 = v11;
                                    let a450 = 0u64;
                                    if nat_eq(a449, a450) {
                                        let v30: Adt23 = {
                                            let a451 = v2.clone();
                                            let a452 = Str::lit(":");
                                            if if equal(a451, a452) {
                                                let a453 = v5;
                                                let a454 = 0i64;
                                                equal(a453, a454)
                                            } else {
                                                false
                                            } {
                                                let v28: u64 = 1u64;
                                                Adt23::C0(v24, v28)
                                            } else {
                                                let v29: Str = {
                                                    let a455 = List::cons(v24, List::cons(v2.clone(), List::<Str>::nil()));
                                                    let a456 = Str::lit("");
                                                    join(a455, a456)
                                                };
                                                Adt23::C0(v29, v11)
                                            }
                                        };
                                        let v31: Str = match v30.clone() {
                                            Adt23::C0(h457, _) => {
                                                h457
                                            }
                                        };
                                        let v32: u64 = match v30 {
                                            Adt23::C0(_, h458) => {
                                                h458
                                            }
                                        };
                                        Adt23::C0(v31, v32)
                                    } else {
                                        Adt23::C0(v24, v11)
                                    }
                                };
                                let v34: Str = match v33.clone() {
                                    Adt23::C0(h459, _) => {
                                        h459
                                    }
                                };
                                let v35: u64 = match v33 {
                                    Adt23::C0(_, h460) => {
                                        h460
                                    }
                                };
                                Adt22::C0(v34, v25, v35)
                            }
                        };
                        let v37: Str = match v36.clone() {
                            Adt22::C0(h461, _, _) => {
                                h461
                            }
                        };
                        let v38: Str = match v36.clone() {
                            Adt22::C0(_, h462, _) => {
                                h462
                            }
                        };
                        let v39: u64 = match v36 {
                            Adt22::C0(_, _, h463) => {
                                h463
                            }
                        };
                        let v43: i64 = {
                            let a464 = v2.clone();
                            let a465 = Str::lit("<");
                            if equal(a464, a465) {
                                let v40: i64 = f63(v5);
                                v40
                            } else {
                                let v42: i64 = {
                                    let a466 = v2.clone();
                                    let a467 = Str::lit(">");
                                    if if equal(a466, a467) {
                                        let a470 = {
                                            let a468 = v7;
                                            let a469 = Str::lit("-");
                                            equal(a468, a469)
                                        };
                                        bool_not(a470)
                                    } else {
                                        false
                                    } {
                                        let v41: i64 = f64(v5);
                                        v41
                                    } else {
                                        v5
                                    }
                                };
                                v42
                            }
                        };
                        let v44: Str = v2;
                        Ok::<(List<Str>, Adt19), Adt19>((v3, Adt19::C0(v37, v43, v38, v44, v26, v39)))
                    }
                }
            };
            match step {
                Ok(next) => { m471 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f60(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a474 = v0;
        utf8_encode(a474)
    };
    f65({
        let a475 = v1.clone();
        length_bytes(a475)
    }, v1, 0u64)
}

pub fn f61(p482: List<Str>, p483: Adt20) -> Adt20 {
    let m481 = (p482, p483);
    {
        let mut m481 = m481;
        loop {
            let step = {
                let (v0, v1) = m481;
                let m476 = v0;
                match m476.uncons() {
                    None => {
                        Err::<(List<Str>, Adt20), Adt20>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = match v1.clone() {
                            Adt20::C0(h477, _) => {
                                h477
                            }
                        };
                        let v5: Str = match v1 {
                            Adt20::C0(_, h478) => {
                                h478
                            }
                        };
                        let v6: Str = f66(v5.clone(), v2);
                        let v7: List<Str> = {
                            let a479 = v4;
                            let a480 = List::cons(f67(v5, v6.clone()), List::<Str>::nil());
                            append_list(a479, a480)
                        };
                        let v8: Str = f68(v6);
                        Ok::<(List<Str>, Adt20), Adt20>((v3, Adt20::C0(v7, v8)))
                    }
                }
            };
            match step {
                Ok(next) => { m481 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f62(p494: u64, v1: Bytes, v2: Bytes, p495: u64) -> R<Option<u64>> {
    let m493 = (p494, p495);
    {
        let mut m493 = m493;
        loop {
            let step = {
                let (v0, v3) = m493;
                let m484 = v0;
                if m484 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m484 - 1;
                    let a489 = {
                        let a485 = v1.clone();
                        length_bytes(a485)
                    };
                    let a490 = {
                        let a487 = v3;
                        let a488 = {
                            let a486 = v2.clone();
                            length_bytes(a486)
                        };
                        nat_add(a487, a488)?
                    };
                    if nat_lt(a489, a490) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f50(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a491 = v3;
                                let a492 = 1u64;
                                nat_add(a491, a492)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m493 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f63(v0: i64) -> i64 {
    let m498 = {
        let a496 = v0;
        let a497 = 1i64;
        fixed_i64::checked_add(a496, a497)
    };
    match m498 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f64(v0: i64) -> i64 {
    let m501 = {
        let a499 = v0;
        let a500 = 1i64;
        fixed_i64::checked_sub(a499, a500)
    };
    match m501 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f65(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m502 = v0;
    if m502 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m502 - 1;
        let a504 = {
            let a503 = v1.clone();
            length_bytes(a503)
        };
        let a505 = v2;
        if nat_le(a504, a505) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f69(f70(v1.clone(), v2)?);
            Ok(List::cons(f71(v1.clone(), v2, {
                let a506 = v2;
                let a507 = v4;
                nat_add(a506, a507)?
            }), f65(v3, v1, {
                let a508 = v2;
                let a509 = v4;
                nat_add(a508, a509)?
            })?))
        }
    }
}

pub fn f66(v0: Str, v1: Str) -> Str {
    let m510 = f72(v0, v1);
    match m510 {
        None => {
            Str::lit("")
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f67(v0: Str, v1: Str) -> Str {
    let m511 = f73(v0, v1);
    match m511 {
        None => {
            Str::lit("")
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f68(v0: Str) -> Str {
    let m512 = f72(v0.clone(), Str::lit("::"));
    match m512 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f69(v0: u64) -> u64 {
    let a513 = v0;
    let a514 = 128u64;
    if nat_lt(a513, a514) {
        1u64
    } else {
        let a515 = v0;
        let a516 = 224u64;
        if nat_lt(a515, a516) {
            2u64
        } else {
            let a517 = v0;
            let a518 = 240u64;
            if nat_lt(a517, a518) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f70(v0: Bytes, v1: u64) -> R<u64> {
    let m521 = {
        let a519 = v0;
        let a520 = v1;
        index_bytes(a519, a520)
    };
    match m521 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a566 = {
                let a542 = {
                    let a530 = {
                        let a524 = {
                            let a522 = v3;
                            let a523 = 128u8;
                            fixed_u8::bit_and(a522, a523)
                        };
                        let a525 = 128u8;
                        if equal(a524, a525) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a531 = {
                        let a528 = {
                            let a526 = v3;
                            let a527 = 64u8;
                            fixed_u8::bit_and(a526, a527)
                        };
                        let a529 = 64u8;
                        if equal(a528, a529) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a530, a531)?
                };
                let a543 = {
                    let a540 = {
                        let a534 = {
                            let a532 = v3;
                            let a533 = 32u8;
                            fixed_u8::bit_and(a532, a533)
                        };
                        let a535 = 32u8;
                        if equal(a534, a535) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a541 = {
                        let a538 = {
                            let a536 = v3;
                            let a537 = 16u8;
                            fixed_u8::bit_and(a536, a537)
                        };
                        let a539 = 16u8;
                        if equal(a538, a539) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a540, a541)?
                };
                nat_add(a542, a543)?
            };
            let a567 = {
                let a564 = {
                    let a552 = {
                        let a546 = {
                            let a544 = v3;
                            let a545 = 8u8;
                            fixed_u8::bit_and(a544, a545)
                        };
                        let a547 = 8u8;
                        if equal(a546, a547) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a553 = {
                        let a550 = {
                            let a548 = v3;
                            let a549 = 4u8;
                            fixed_u8::bit_and(a548, a549)
                        };
                        let a551 = 4u8;
                        if equal(a550, a551) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a552, a553)?
                };
                let a565 = {
                    let a562 = {
                        let a556 = {
                            let a554 = v3;
                            let a555 = 2u8;
                            fixed_u8::bit_and(a554, a555)
                        };
                        let a557 = 2u8;
                        if equal(a556, a557) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a563 = {
                        let a560 = {
                            let a558 = v3;
                            let a559 = 1u8;
                            fixed_u8::bit_and(a558, a559)
                        };
                        let a561 = 1u8;
                        if equal(a560, a561) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a562, a563)?
                };
                nat_add(a564, a565)?
            };
            nat_add(a566, a567)
        }
    }
}

pub fn f71(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m573 = {
        let a570 = v0;
        let a571 = v1;
        let a572 = {
            let a568 = v2;
            let a569 = v1;
            nat_sub(a568, a569)
        };
        slice_bytes(a570, a571, a572)
    };
    match m573 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m575 = {
                let a574 = v3;
                utf8_decode(a574)
            };
            match m575 {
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

pub fn f72(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a576 = v0;
        utf8_encode(a576)
    };
    let v3: Bytes = {
        let a577 = v1;
        utf8_encode(a577)
    };
    if f50(v2.clone(), 0u64, v3.clone()) {
        Some(f71(v2.clone(), {
            let a578 = v3;
            length_bytes(a578)
        }, {
            let a579 = v2;
            length_bytes(a579)
        }))
    } else {
        None::<Str>
    }
}

pub fn f73(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a580 = v0.clone();
        utf8_encode(a580)
    };
    let v3: u64 = {
        let a581 = v2.clone();
        length_bytes(a581)
    };
    let v4: u64 = f74(v1.clone());
    if f22(v0, v1) {
        Some(f71(v2, 0u64, {
            let a582 = v3;
            let a583 = v4;
            nat_sub(a582, a583)
        }))
    } else {
        None::<Str>
    }
}

pub fn f74(v0: Str) -> u64 {
    let a585 = {
        let a584 = v0;
        utf8_encode(a584)
    };
    length_bytes(a585)
}

pub fn run(p0: Adt0, p1: Str) -> R<Option<Str>> {
    f0(p0, p1)
}
