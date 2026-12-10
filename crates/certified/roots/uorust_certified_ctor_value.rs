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
    C0(List<Adt1>, Str),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(Str, Adt2),
}

#[derive(Clone)]
pub enum Adt2 {
    C0,
    C1(List<Adt3>),
    C2,
}

#[derive(Clone)]
pub enum Adt3 {
    C0(Adt4),
    C1(Str),
}

#[derive(Clone)]
pub enum Adt4 {
    C0(Str, std::rc::Rc<Adt5>),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(bool, std::rc::Rc<Adt4>),
    C1(std::rc::Rc<Adt4>),
    C2(std::rc::Rc<Adt4>, Str),
    C3(List<Adt4>, std::rc::Rc<Adt4>),
    C4(std::rc::Rc<Adt4>),
    C5(List<Adt4>),
    C6(bool, Adt0),
    C7,
}

#[derive(Clone)]
pub enum Adt6 {
    C0(List<Adt7>, List<Adt8>, List<Adt11>, List<Adt11>, List<Adt12>, List<List<Str>>, List<Adt7>, List<Adt7>, bool, List<Adt13>, List<Adt14>, List<Adt15>, List<Adt17>, List<Str>, List<Adt11>, bool, List<Adt11>, bool, List<Adt18>, List<Adt18>, List<Adt18>, List<Adt19>),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(Str, List<(Str, Adt9)>),
}

#[derive(Clone)]
pub enum Adt9 {
    C0,
    C1,
    C2(Option<u64>),
    C3(u64),
    C4(Adt10),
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
    C15(std::rc::Rc<Adt9>),
    C16(std::rc::Rc<Adt9>, std::rc::Rc<Adt9>),
    C17(std::rc::Rc<Adt9>),
    C18(List<Adt9>),
    C19(List<Adt9>),
    C20(std::rc::Rc<Adt9>, std::rc::Rc<Adt9>, bool),
    C21(std::rc::Rc<Adt9>, bool),
    C22(List<Adt9>, std::rc::Rc<Adt9>),
    C23(Str),
}

#[derive(Clone)]
pub enum Adt10 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Adt11 {
    C0(Str, Str),
}

#[derive(Clone)]
pub enum Adt12 {
    C0(Str, List<(Str, List<(Option<Str>, Adt9)>)>),
}

#[derive(Clone)]
pub enum Adt13 {
    C0(Str, Adt10),
}

#[derive(Clone)]
pub enum Adt14 {
    C0(Str, Adt11),
}

#[derive(Clone)]
pub enum Adt15 {
    C0(Str, List<Adt16>),
}

#[derive(Clone)]
pub enum Adt16 {
    C0(u64, Str),
}

#[derive(Clone)]
pub enum Adt17 {
    C0(Str, List<i64>),
}

#[derive(Clone)]
pub enum Adt18 {
    C0(Str, Adt9),
}

#[derive(Clone)]
pub enum Adt19 {
    C0(Adt20, Str),
}

#[derive(Clone)]
pub enum Adt20 {
    C0(Str, Str, Str),
}

pub fn f0(v0: Adt0, v1: Adt6) -> R<Option<Adt11>> {
    let v2: u64 = {
        let a1 = f1(v0.clone());
        length_list(a1)
    };
    let a2 = v2;
    let a3 = 1u64;
    if nat_eq(a2, a3) {
        let v3: Str = f2(v1.clone(), f3(f4(v0)))?;
        let v4: bool = f5(v3.clone(), v1);
        if v4 {
            Ok(Some(Adt11::C0(v3, f6())))
        } else {
            Ok(None::<Adt11>)
        }
    } else {
        let a4 = v2;
        let a5 = 2u64;
        if nat_lt(a4, a5) {
            Ok(None::<Adt11>)
        } else {
            let v5: Str = f2(v1.clone(), f3(f7(v2, v0.clone())))?;
            let v6: Str = f3(f8(v2, v0));
            let v7: bool = if f9(v5.clone(), v1.clone(), v6.clone()) {
                true
            } else {
                f10(v5.clone(), v1, v6.clone())
            };
            if v7 {
                Ok(Some(Adt11::C0(v5, v6)))
            } else {
                Ok(None::<Adt11>)
            }
        }
    }
}

pub fn f1(v0: Adt0) -> List<Adt1> {
    let m6 = v0;
    match m6 {
        Adt0::C0(v1, _) => {
            v1
        }
    }
}

pub fn f2(v0: Adt6, v1: Str) -> R<Str> {
    let v2: Str = f11(v1)?;
    let v3: Str = f12(v2.clone(), v0.clone());
    let a7 = f13(v2, f14());
    if if bool_not(a7) {
        f13(v3.clone(), f14())
    } else {
        false
    } {
        let m9 = f15(match v0 {
            Adt6::C0(_, _, h8, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                h8
            }
        }, v3.clone());
        match m9 {
            None => {
                Ok(v3)
            }
            Some(v4) => {
                Ok(v4)
            }
        }
    } else {
        Ok(v3)
    }
}

pub fn f3(v0: Adt1) -> Str {
    let m10 = v0;
    match m10 {
        Adt1::C0(v1, _) => {
            v1
        }
    }
}

pub fn f4(v0: Adt0) -> Adt1 {
    let m13 = {
        let a11 = f1(v0);
        let a12 = 0u64;
        index_list(a11, a12)
    };
    match m13 {
        None => {
            Adt1::C0(Str::lit(""), Adt2::C0)
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f5(v0: Str, v1: Adt6) -> bool {
    let m15 = f16(match v1 {
        Adt6::C0(h14, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
            h14
        }
    }, v0);
    match m15 {
        None => {
            false
        }
        Some(v2) => {
            let a17 = {
                let a16 = v2.clone();
                length_list(a16)
            };
            let a18 = 1u64;
            if nat_eq(a17, a18) {
                f17(v2)
            } else {
                false
            }
        }
    }
}

pub fn f6() -> Str {
    Str::lit("mk")
}

pub fn f7(v0: u64, v1: Adt0) -> Adt1 {
    let m23 = {
        let a21 = f1(v1);
        let a22 = {
            let a19 = v0;
            let a20 = 2u64;
            nat_sub(a19, a20)
        };
        index_list(a21, a22)
    };
    match m23 {
        None => {
            Adt1::C0(Str::lit(""), Adt2::C0)
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f8(v0: u64, v1: Adt0) -> Adt1 {
    let m28 = {
        let a26 = f1(v1);
        let a27 = {
            let a24 = v0;
            let a25 = 1u64;
            nat_sub(a24, a25)
        };
        index_list(a26, a27)
    };
    match m28 {
        None => {
            Adt1::C0(Str::lit(""), Adt2::C0)
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f9(v0: Str, v1: Adt6, v2: Str) -> bool {
    let m30 = f18(match v1 {
        Adt6::C0(h29, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
            h29
        }
    }, v0);
    match m30 {
        None => {
            false
        }
        Some(v3) => {
            f19(v3, v2)
        }
    }
}

pub fn f10(v0: Str, v1: Adt6, v2: Str) -> bool {
    let m32 = f20(match v1 {
        Adt6::C0(_, _, _, _, h31, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
            h31
        }
    }, v0);
    match m32 {
        None => {
            false
        }
        Some(v3) => {
            f21(v3, v2)
        }
    }
}

pub fn f11(v0: Str) -> R<Str> {
    let m33 = f22(v0.clone())?;
    match m33 {
        None => {
            Ok(v0)
        }
        Some(v1) => {
            let v2: Str = match v1.clone() {
                Adt11::C0(h34, _) => {
                    h34
                }
            };
            let v3: Str = match v1 {
                Adt11::C0(_, h35) => {
                    h35
                }
            };
            let m36 = f23(v3, Str::lit(">"));
            match m36 {
                None => {
                    Ok(v0)
                }
                Some(v4) => {
                    if f24(f25(v4, Str::lit(","))?)? {
                        f26(v2)
                    } else {
                        Ok(v0)
                    }
                }
            }
        }
    }
}

pub fn f12(v0: Str, v1: Adt6) -> Str {
    let m37 = f27(v0.clone(), v1);
    match m37 {
        None => {
            v0
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f13(v0: Str, v1: Str) -> bool {
    f28({
        let a38 = v0;
        utf8_encode(a38)
    }, 0u64, {
        let a39 = v1;
        utf8_encode(a39)
    })
}

pub fn f14() -> Str {
    Str::lit("@type_")
}

pub fn f15(p46: List<Adt11>, v1: Str) -> Option<Str> {
    let m45 = p46;
    {
        let mut m45 = m45;
        loop {
            let step = {
                let v0 = m45;
                let m40 = v0;
                match m40.uncons() {
                    None => {
                        Err::<List<Adt11>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a42 = match v2.clone() {
                            Adt11::C0(h41, _) => {
                                h41
                            }
                        };
                        let a43 = v1.clone();
                        if equal(a42, a43) {
                            Err::<List<Adt11>, Option<Str>>(Some(match v2 {
                                Adt11::C0(_, h44) => {
                                    h44
                                }
                            }))
                        } else {
                            Ok::<List<Adt11>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m45 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f16(p53: List<Adt7>, v1: Str) -> Option<List<Str>> {
    let m52 = p53;
    {
        let mut m52 = m52;
        loop {
            let step = {
                let v0 = m52;
                let m47 = v0;
                match m47.uncons() {
                    None => {
                        Err::<List<Adt7>, Option<List<Str>>>(None::<List<Str>>)
                    }
                    Some((v2, v3)) => {
                        let a49 = match v2.clone() {
                            Adt7::C0(h48, _) => {
                                h48
                            }
                        };
                        let a50 = v1.clone();
                        if equal(a49, a50) {
                            Err::<List<Adt7>, Option<List<Str>>>(Some(match v2 {
                                Adt7::C0(_, h51) => {
                                    h51
                                }
                            }))
                        } else {
                            Ok::<List<Adt7>, Option<List<Str>>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m52 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f17(p58: List<Str>) -> bool {
    let m57 = p58;
    {
        let mut m57 = m57;
        loop {
            let step = {
                let v0 = m57;
                let m54 = v0;
                match m54.uncons() {
                    None => {
                        Err::<List<Str>, bool>(true)
                    }
                    Some((v1, v2)) => {
                        let a55 = v1;
                        let a56 = f6();
                        if equal(a55, a56) {
                            Ok::<List<Str>, bool>(v2)
                        } else {
                            Err::<List<Str>, bool>(false)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m57 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f18(p65: List<Adt7>, v1: Str) -> Option<List<Str>> {
    let m64 = p65;
    {
        let mut m64 = m64;
        loop {
            let step = {
                let v0 = m64;
                let m59 = v0;
                match m59.uncons() {
                    None => {
                        Err::<List<Adt7>, Option<List<Str>>>(None::<List<Str>>)
                    }
                    Some((v2, v3)) => {
                        let a61 = match v2.clone() {
                            Adt7::C0(h60, _) => {
                                h60
                            }
                        };
                        let a62 = v1.clone();
                        if equal(a61, a62) {
                            Err::<List<Adt7>, Option<List<Str>>>(Some(match v2 {
                                Adt7::C0(_, h63) => {
                                    h63
                                }
                            }))
                        } else {
                            Ok::<List<Adt7>, Option<List<Str>>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m64 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f19(p70: List<Str>, v1: Str) -> bool {
    let m69 = p70;
    {
        let mut m69 = m69;
        loop {
            let step = {
                let v0 = m69;
                let m66 = v0;
                match m66.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a67 = v2;
                        let a68 = v1.clone();
                        if equal(a67, a68) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m69 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f20(p77: List<Adt12>, v1: Str) -> Option<List<(Str, List<(Option<Str>, Adt9)>)>> {
    let m76 = p77;
    {
        let mut m76 = m76;
        loop {
            let step = {
                let v0 = m76;
                let m71 = v0;
                match m71.uncons() {
                    None => {
                        Err::<List<Adt12>, Option<List<(Str, List<(Option<Str>, Adt9)>)>>>(None::<List<(Str, List<(Option<Str>, Adt9)>)>>)
                    }
                    Some((v2, v3)) => {
                        let a73 = match v2.clone() {
                            Adt12::C0(h72, _) => {
                                h72
                            }
                        };
                        let a74 = v1.clone();
                        if equal(a73, a74) {
                            Err::<List<Adt12>, Option<List<(Str, List<(Option<Str>, Adt9)>)>>>(Some(match v2 {
                                Adt12::C0(_, h75) => {
                                    h75
                                }
                            }))
                        } else {
                            Ok::<List<Adt12>, Option<List<(Str, List<(Option<Str>, Adt9)>)>>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m76 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f21(p87: List<(Str, List<(Option<Str>, Adt9)>)>, v1: Str) -> bool {
    let m86 = p87;
    {
        let mut m86 = m86;
        loop {
            let step = {
                let v0 = m86;
                let m78 = v0;
                match m78.uncons() {
                    None => {
                        Err::<List<(Str, List<(Option<Str>, Adt9)>)>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let v4: Str = {
                            let (h79, _) = v2;
                            h79
                        };
                        let v5: List<(Option<Str>, Adt9)> = {
                            let (_, h80) = v2;
                            h80
                        };
                        let a81 = v4;
                        let a82 = v1.clone();
                        if if equal(a81, a82) {
                            let a84 = {
                                let a83 = v5;
                                length_list(a83)
                            };
                            let a85 = 0u64;
                            nat_eq(a84, a85)
                        } else {
                            false
                        } {
                            Err::<List<(Str, List<(Option<Str>, Adt9)>)>, bool>(true)
                        } else {
                            Ok::<List<(Str, List<(Option<Str>, Adt9)>)>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m86 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f22(v0: Str) -> R<Option<Adt11>> {
    let m88 = f29(v0.clone(), Str::lit("<"))?;
    match m88 {
        None => {
            Ok(None::<Adt11>)
        }
        Some(v1) => {
            Ok(Some(Adt11::C0(f30(v0.clone(), 0u64, v1), f30(v0.clone(), {
                let a89 = v1;
                let a90 = f31(Str::lit("<"));
                nat_add(a89, a90)?
            }, f31(v0)))))
        }
    }
}

pub fn f23(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a91 = v0.clone();
        utf8_encode(a91)
    };
    let v3: u64 = {
        let a92 = v2.clone();
        length_bytes(a92)
    };
    let v4: u64 = f31(v1.clone());
    if f32(v0, v1) {
        Some(f33(v2, 0u64, {
            let a93 = v3;
            let a94 = v4;
            nat_sub(a93, a94)
        }))
    } else {
        None::<Str>
    }
}

pub fn f24(p97: List<Str>) -> R<bool> {
    let m96 = p97;
    {
        let mut m96 = m96;
        loop {
            let step = {
                let v0 = m96;
                let m95 = v0;
                match m95.uncons() {
                    None => {
                        Err::<List<Str>, R<bool>>(Ok(true))
                    }
                    Some((v1, v2)) => {
                        if f34(v1)? {
                            Ok::<List<Str>, R<bool>>(v2)
                        } else {
                            Err::<List<Str>, R<bool>>(Ok(false))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m96 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f25(v0: Str, v1: Str) -> R<List<Str>> {
    let v2: Bytes = {
        let a98 = v0.clone();
        utf8_encode(a98)
    };
    let v3: Bytes = {
        let a99 = v1;
        utf8_encode(a99)
    };
    let a101 = {
        let a100 = v3.clone();
        length_bytes(a100)
    };
    let a102 = 0u64;
    if nat_eq(a101, a102) {
        Ok(List::cons(Str::lit(""), {
            let a103 = f35(v0)?;
            let a104 = List::cons(Str::lit(""), List::<Str>::nil());
            append_list(a103, a104)
        }))
    } else {
        f36({
            let a106 = {
                let a105 = v2.clone();
                length_bytes(a105)
            };
            let a107 = 1u64;
            nat_add(a106, a107)?
        }, v2, v3, 0u64, 0u64)
    }
}

pub fn f26(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a108 = v0;
        utf8_encode(a108)
    };
    let v2: u64 = {
        let a109 = v1.clone();
        length_bytes(a109)
    };
    Ok(f33(v1.clone(), 0u64, f37(v2, v1, v2)?))
}

pub fn f27(v0: Str, v1: Adt6) -> Option<Str> {
    let m111 = f38(match v1 {
        Adt6::C0(_, _, h110, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
            h110
        }
    }, v0);
    match m111 {
        None => {
            None::<Str>
        }
        Some(v2) => {
            Some(v2)
        }
    }
}

pub fn f28(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m116 = {
        let a113 = v0;
        let a114 = v1;
        let a115 = {
            let a112 = v2.clone();
            length_bytes(a112)
        };
        slice_bytes(a113, a114, a115)
    };
    match m116 {
        None => {
            false
        }
        Some(v3) => {
            let a117 = v3;
            let a118 = v2;
            equal(a117, a118)
        }
    }
}

pub fn f29(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a119 = v0;
        utf8_encode(a119)
    };
    f39({
        let a121 = {
            let a120 = v2.clone();
            length_bytes(a120)
        };
        let a122 = 1u64;
        nat_add(a121, a122)?
    }, v2, {
        let a123 = v1;
        utf8_encode(a123)
    }, 0u64)
}

pub fn f30(v0: Str, v1: u64, v2: u64) -> Str {
    f33({
        let a124 = v0;
        utf8_encode(a124)
    }, v1, v2)
}

pub fn f31(v0: Str) -> u64 {
    let a126 = {
        let a125 = v0;
        utf8_encode(a125)
    };
    length_bytes(a126)
}

pub fn f32(v0: Str, v1: Str) -> bool {
    let v2: Bytes = {
        let a127 = v0;
        utf8_encode(a127)
    };
    let v3: Bytes = {
        let a128 = v1;
        utf8_encode(a128)
    };
    let v4: u64 = {
        let a129 = v2.clone();
        length_bytes(a129)
    };
    let v5: u64 = {
        let a130 = v3.clone();
        length_bytes(a130)
    };
    let a131 = v5;
    let a132 = v4;
    if nat_le(a131, a132) {
        f28(v2, {
            let a133 = v4;
            let a134 = v5;
            nat_sub(a133, a134)
        }, v3)
    } else {
        false
    }
}

pub fn f33(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m140 = {
        let a137 = v0;
        let a138 = v1;
        let a139 = {
            let a135 = v2;
            let a136 = v1;
            nat_sub(a135, a136)
        };
        slice_bytes(a137, a138, a139)
    };
    match m140 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m142 = {
                let a141 = v3;
                utf8_decode(a141)
            };
            match m142 {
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

pub fn f34(v0: Str) -> R<bool> {
    let m143 = f40(f41(v0)?, Str::lit("'"));
    match m143 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            let a144 = f42(v1, Str::lit("'"))?;
            Ok(bool_not(a144))
        }
    }
}

pub fn f35(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a145 = v0;
        utf8_encode(a145)
    };
    f43({
        let a146 = v1.clone();
        length_bytes(a146)
    }, v1, 0u64)
}

pub fn f36(v0: u64, v1: Bytes, v2: Bytes, v3: u64, v4: u64) -> R<List<Str>> {
    let m147 = v0;
    if m147 == 0 {
        Ok(List::cons(f33(v1.clone(), v3, {
            let a148 = v1;
            length_bytes(a148)
        }), List::<Str>::nil()))
    } else {
        let v5 = m147 - 1;
        let a153 = {
            let a149 = v1.clone();
            length_bytes(a149)
        };
        let a154 = {
            let a151 = v4;
            let a152 = {
                let a150 = v2.clone();
                length_bytes(a150)
            };
            nat_add(a151, a152)?
        };
        if nat_lt(a153, a154) {
            Ok(List::cons(f33(v1.clone(), v3, {
                let a155 = v1;
                length_bytes(a155)
            }), List::<Str>::nil()))
        } else {
            if f28(v1.clone(), v4, v2.clone()) {
                Ok(List::cons(f33(v1.clone(), v3, v4), f36(v5, v1, v2.clone(), {
                    let a157 = v4;
                    let a158 = {
                        let a156 = v2.clone();
                        length_bytes(a156)
                    };
                    nat_add(a157, a158)?
                }, {
                    let a160 = v4;
                    let a161 = {
                        let a159 = v2;
                        length_bytes(a159)
                    };
                    nat_add(a160, a161)?
                })?))
            } else {
                f36(v5, v1, v2, v3, {
                    let a162 = v4;
                    let a163 = 1u64;
                    nat_add(a162, a163)?
                })
            }
        }
    }
}

pub fn f37(p170: u64, v1: Bytes, p171: u64) -> R<u64> {
    let m169 = (p170, p171);
    {
        let mut m169 = m169;
        loop {
            let step = {
                let (v0, v2) = m169;
                let m164 = v0;
                if m164 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m164 - 1;
                    let v4: u64 = f44(v1.clone(), v2)?;
                    let a165 = v4;
                    let a166 = 0u64;
                    if nat_eq(a165, a166) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a167 = v2;
                            let a168 = v4;
                            nat_sub(a167, a168)
                        }))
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

pub fn f38(p178: List<Adt11>, v1: Str) -> Option<Str> {
    let m177 = p178;
    {
        let mut m177 = m177;
        loop {
            let step = {
                let v0 = m177;
                let m172 = v0;
                match m172.uncons() {
                    None => {
                        Err::<List<Adt11>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a174 = match v2.clone() {
                            Adt11::C0(h173, _) => {
                                h173
                            }
                        };
                        let a175 = v1.clone();
                        if equal(a174, a175) {
                            Err::<List<Adt11>, Option<Str>>(Some(match v2 {
                                Adt11::C0(_, h176) => {
                                    h176
                                }
                            }))
                        } else {
                            Ok::<List<Adt11>, Option<Str>>(v3)
                        }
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

pub fn f39(p189: u64, v1: Bytes, v2: Bytes, p190: u64) -> R<Option<u64>> {
    let m188 = (p189, p190);
    {
        let mut m188 = m188;
        loop {
            let step = {
                let (v0, v3) = m188;
                let m179 = v0;
                if m179 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m179 - 1;
                    let a184 = {
                        let a180 = v1.clone();
                        length_bytes(a180)
                    };
                    let a185 = {
                        let a182 = v3;
                        let a183 = {
                            let a181 = v2.clone();
                            length_bytes(a181)
                        };
                        nat_add(a182, a183)?
                    };
                    if nat_lt(a184, a185) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f28(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a186 = v3;
                                let a187 = 1u64;
                                nat_add(a186, a187)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m188 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f40(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a191 = v0;
        utf8_encode(a191)
    };
    let v3: Bytes = {
        let a192 = v1;
        utf8_encode(a192)
    };
    if f28(v2.clone(), 0u64, v3.clone()) {
        Some(f33(v2.clone(), {
            let a193 = v3;
            length_bytes(a193)
        }, {
            let a194 = v2;
            length_bytes(a194)
        }))
    } else {
        None::<Str>
    }
}

pub fn f41(v0: Str) -> R<Str> {
    f26(f45(v0)?)
}

pub fn f42(v0: Str, v1: Str) -> R<bool> {
    let m195 = f29(v0, v1)?;
    match m195 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f43(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m196 = v0;
    if m196 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m196 - 1;
        let a198 = {
            let a197 = v1.clone();
            length_bytes(a197)
        };
        let a199 = v2;
        if nat_le(a198, a199) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f46(f47(v1.clone(), v2)?);
            Ok(List::cons(f33(v1.clone(), v2, {
                let a200 = v2;
                let a201 = v4;
                nat_add(a200, a201)?
            }), f43(v3, v1, {
                let a202 = v2;
                let a203 = v4;
                nat_add(a202, a203)?
            })?))
        }
    }
}

pub fn f44(v0: Bytes, v1: u64) -> R<u64> {
    let a204 = v1;
    let a205 = 0u64;
    if nat_eq(a204, a205) {
        Ok(0u64)
    } else {
        if f48(f47(v0.clone(), {
            let a206 = v1;
            let a207 = 1u64;
            nat_sub(a206, a207)
        })?) {
            Ok(1u64)
        } else {
            let a208 = 2u64;
            let a209 = v1;
            if if nat_le(a208, a209) {
                let a212 = f49(v0.clone(), {
                    let a210 = v1;
                    let a211 = 2u64;
                    nat_sub(a210, a211)
                })?;
                let a213 = 2u64;
                nat_eq(a212, a213)
            } else {
                false
            } {
                Ok(2u64)
            } else {
                let a214 = 3u64;
                let a215 = v1;
                if if nat_le(a214, a215) {
                    let a218 = f49(v0, {
                        let a216 = v1;
                        let a217 = 3u64;
                        nat_sub(a216, a217)
                    })?;
                    let a219 = 3u64;
                    nat_eq(a218, a219)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            }
        }
    }
}

pub fn f45(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a220 = v0;
        utf8_encode(a220)
    };
    let v2: u64 = {
        let a221 = v1.clone();
        length_bytes(a221)
    };
    Ok(f33(v1.clone(), f50(v2, v1, 0u64)?, v2))
}

pub fn f46(v0: u64) -> u64 {
    let a222 = v0;
    let a223 = 128u64;
    if nat_lt(a222, a223) {
        1u64
    } else {
        let a224 = v0;
        let a225 = 224u64;
        if nat_lt(a224, a225) {
            2u64
        } else {
            let a226 = v0;
            let a227 = 240u64;
            if nat_lt(a226, a227) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f47(v0: Bytes, v1: u64) -> R<u64> {
    let m230 = {
        let a228 = v0;
        let a229 = v1;
        index_bytes(a228, a229)
    };
    match m230 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a275 = {
                let a251 = {
                    let a239 = {
                        let a233 = {
                            let a231 = v3;
                            let a232 = 128u8;
                            fixed_u8::bit_and(a231, a232)
                        };
                        let a234 = 128u8;
                        if equal(a233, a234) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a240 = {
                        let a237 = {
                            let a235 = v3;
                            let a236 = 64u8;
                            fixed_u8::bit_and(a235, a236)
                        };
                        let a238 = 64u8;
                        if equal(a237, a238) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a239, a240)?
                };
                let a252 = {
                    let a249 = {
                        let a243 = {
                            let a241 = v3;
                            let a242 = 32u8;
                            fixed_u8::bit_and(a241, a242)
                        };
                        let a244 = 32u8;
                        if equal(a243, a244) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a250 = {
                        let a247 = {
                            let a245 = v3;
                            let a246 = 16u8;
                            fixed_u8::bit_and(a245, a246)
                        };
                        let a248 = 16u8;
                        if equal(a247, a248) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a249, a250)?
                };
                nat_add(a251, a252)?
            };
            let a276 = {
                let a273 = {
                    let a261 = {
                        let a255 = {
                            let a253 = v3;
                            let a254 = 8u8;
                            fixed_u8::bit_and(a253, a254)
                        };
                        let a256 = 8u8;
                        if equal(a255, a256) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a262 = {
                        let a259 = {
                            let a257 = v3;
                            let a258 = 4u8;
                            fixed_u8::bit_and(a257, a258)
                        };
                        let a260 = 4u8;
                        if equal(a259, a260) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a261, a262)?
                };
                let a274 = {
                    let a271 = {
                        let a265 = {
                            let a263 = v3;
                            let a264 = 2u8;
                            fixed_u8::bit_and(a263, a264)
                        };
                        let a266 = 2u8;
                        if equal(a265, a266) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a272 = {
                        let a269 = {
                            let a267 = v3;
                            let a268 = 1u8;
                            fixed_u8::bit_and(a267, a268)
                        };
                        let a270 = 1u8;
                        if equal(a269, a270) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a271, a272)?
                };
                nat_add(a273, a274)?
            };
            nat_add(a275, a276)
        }
    }
}

pub fn f48(v0: u64) -> bool {
    let a277 = v0;
    let a278 = 32u64;
    if nat_eq(a277, a278) {
        true
    } else {
        let a279 = 9u64;
        let a280 = v0;
        if nat_le(a279, a280) {
            let a281 = v0;
            let a282 = 13u64;
            nat_le(a281, a282)
        } else {
            false
        }
    }
}

pub fn f49(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f47(v0.clone(), v1)?;
    let v3: u64 = f47(v0.clone(), {
        let a283 = v1;
        let a284 = 1u64;
        nat_add(a283, a284)?
    })?;
    let v4: u64 = f47(v0, {
        let a285 = v1;
        let a286 = 2u64;
        nat_add(a285, a286)?
    })?;
    if f48(v2) {
        Ok(1u64)
    } else {
        let a287 = v2;
        let a288 = 194u64;
        if nat_eq(a287, a288) {
            let a289 = v3;
            let a290 = 133u64;
            if if nat_eq(a289, a290) {
                true
            } else {
                let a291 = v3;
                let a292 = 160u64;
                nat_eq(a291, a292)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            let a293 = v2;
            let a294 = 225u64;
            if nat_eq(a293, a294) {
                let a295 = v3;
                let a296 = 154u64;
                if if nat_eq(a295, a296) {
                    let a297 = v4;
                    let a298 = 128u64;
                    nat_eq(a297, a298)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                let a299 = v2;
                let a300 = 226u64;
                if nat_eq(a299, a300) {
                    let a301 = v3;
                    let a302 = 128u64;
                    if nat_eq(a301, a302) {
                        let a303 = 128u64;
                        let a304 = v4;
                        if if if nat_le(a303, a304) {
                            let a305 = v4;
                            let a306 = 138u64;
                            nat_le(a305, a306)
                        } else {
                            false
                        } {
                            true
                        } else {
                            let a307 = v4;
                            let a308 = 168u64;
                            if nat_eq(a307, a308) {
                                true
                            } else {
                                let a309 = v4;
                                let a310 = 169u64;
                                if nat_eq(a309, a310) {
                                    true
                                } else {
                                    let a311 = v4;
                                    let a312 = 175u64;
                                    nat_eq(a311, a312)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        let a313 = v3;
                        let a314 = 129u64;
                        if if nat_eq(a313, a314) {
                            let a315 = v4;
                            let a316 = 159u64;
                            nat_eq(a315, a316)
                        } else {
                            false
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    }
                } else {
                    let a317 = v2;
                    let a318 = 227u64;
                    if if nat_eq(a317, a318) {
                        let a319 = v3;
                        let a320 = 128u64;
                        if nat_eq(a319, a320) {
                            let a321 = v4;
                            let a322 = 128u64;
                            nat_eq(a321, a322)
                        } else {
                            false
                        }
                    } else {
                        false
                    } {
                        Ok(3u64)
                    } else {
                        Ok(0u64)
                    }
                }
            }
        }
    }
}

pub fn f50(p329: u64, v1: Bytes, p330: u64) -> R<u64> {
    let m328 = (p329, p330);
    {
        let mut m328 = m328;
        loop {
            let step = {
                let (v0, v2) = m328;
                let m323 = v0;
                if m323 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m323 - 1;
                    let v4: u64 = f49(v1.clone(), v2)?;
                    let a324 = v4;
                    let a325 = 0u64;
                    if nat_eq(a324, a325) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a326 = v2;
                            let a327 = v4;
                            nat_add(a326, a327)?
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m328 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn run(p0: Adt0, p1: Adt6) -> R<Option<Adt11>> {
    f0(p0, p1)
}
