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

#[derive(Clone)]
pub enum Adt21 {
    C0(Str, Str, List<(Option<Str>, Adt9)>),
}

pub fn f0(v0: Adt0, v1: Adt6) -> R<Option<Adt21>> {
    let v2: u64 = {
        let a1 = f1(v0.clone());
        length_list(a1)
    };
    let a2 = v2;
    let a3 = 2u64;
    if nat_lt(a2, a3) {
        Ok(None::<Adt21>)
    } else {
        let v3: Str = f2(v1.clone(), f3(f4(v2, v0.clone())))?;
        let v4: Str = f3(f5(v2, v0));
        let m5 = f6(match v1 {
            Adt6::C0(_, _, _, _, h4, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                h4
            }
        }, v3.clone());
        match m5 {
            None => {
                Ok(None::<Adt21>)
            }
            Some(v5) => {
                let m6 = f7(v5, v4.clone());
                match m6 {
                    None => {
                        Ok(None::<Adt21>)
                    }
                    Some(v6) => {
                        let v7: (Str, List<(Option<Str>, Adt9)>) = v6;
                        let _: Str = {
                            let (h7, _) = v7;
                            h7
                        };
                        let v9: List<(Option<Str>, Adt9)> = {
                            let (_, h8) = v7;
                            h8
                        };
                        Ok(Some(Adt21::C0(v3, v4, v9)))
                    }
                }
            }
        }
    }
}

pub fn f1(v0: Adt0) -> List<Adt1> {
    let m9 = v0;
    match m9 {
        Adt0::C0(v1, _) => {
            v1
        }
    }
}

pub fn f2(v0: Adt6, v1: Str) -> R<Str> {
    let v2: Str = f8(v1)?;
    let v3: Str = f9(v2.clone(), v0.clone());
    let a10 = f10(v2, f11());
    if if bool_not(a10) {
        f10(v3.clone(), f11())
    } else {
        false
    } {
        let m12 = f12(match v0 {
            Adt6::C0(_, _, h11, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                h11
            }
        }, v3.clone());
        match m12 {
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
    let m13 = v0;
    match m13 {
        Adt1::C0(v1, _) => {
            v1
        }
    }
}

pub fn f4(v0: u64, v1: Adt0) -> Adt1 {
    let m18 = {
        let a16 = f1(v1);
        let a17 = {
            let a14 = v0;
            let a15 = 2u64;
            nat_sub(a14, a15)
        };
        index_list(a16, a17)
    };
    match m18 {
        None => {
            Adt1::C0(Str::lit(""), Adt2::C0)
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f5(v0: u64, v1: Adt0) -> Adt1 {
    let m23 = {
        let a21 = f1(v1);
        let a22 = {
            let a19 = v0;
            let a20 = 1u64;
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

pub fn f6(p30: List<Adt12>, v1: Str) -> Option<List<(Str, List<(Option<Str>, Adt9)>)>> {
    let m29 = p30;
    {
        let mut m29 = m29;
        loop {
            let step = {
                let v0 = m29;
                let m24 = v0;
                match m24.uncons() {
                    None => {
                        Err::<List<Adt12>, Option<List<(Str, List<(Option<Str>, Adt9)>)>>>(None::<List<(Str, List<(Option<Str>, Adt9)>)>>)
                    }
                    Some((v2, v3)) => {
                        let a26 = match v2.clone() {
                            Adt12::C0(h25, _) => {
                                h25
                            }
                        };
                        let a27 = v1.clone();
                        if equal(a26, a27) {
                            Err::<List<Adt12>, Option<List<(Str, List<(Option<Str>, Adt9)>)>>>(Some(match v2 {
                                Adt12::C0(_, h28) => {
                                    h28
                                }
                            }))
                        } else {
                            Ok::<List<Adt12>, Option<List<(Str, List<(Option<Str>, Adt9)>)>>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m29 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f7(p37: List<(Str, List<(Option<Str>, Adt9)>)>, v1: Str) -> Option<(Str, List<(Option<Str>, Adt9)>)> {
    let m36 = p37;
    {
        let mut m36 = m36;
        loop {
            let step = {
                let v0 = m36;
                let m31 = v0;
                match m31.uncons() {
                    None => {
                        Err::<List<(Str, List<(Option<Str>, Adt9)>)>, Option<(Str, List<(Option<Str>, Adt9)>)>>(None::<(Str, List<(Option<Str>, Adt9)>)>)
                    }
                    Some((v2, v3)) => {
                        let v4: Str = {
                            let (h32, _) = v2.clone();
                            h32
                        };
                        let _: List<(Option<Str>, Adt9)> = {
                            let (_, h33) = v2.clone();
                            h33
                        };
                        let a34 = v4;
                        let a35 = v1.clone();
                        if equal(a34, a35) {
                            Err::<List<(Str, List<(Option<Str>, Adt9)>)>, Option<(Str, List<(Option<Str>, Adt9)>)>>(Some(v2))
                        } else {
                            Ok::<List<(Str, List<(Option<Str>, Adt9)>)>, Option<(Str, List<(Option<Str>, Adt9)>)>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m36 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f8(v0: Str) -> R<Str> {
    let m38 = f13(v0.clone())?;
    match m38 {
        None => {
            Ok(v0)
        }
        Some(v1) => {
            let v2: Str = match v1.clone() {
                Adt11::C0(h39, _) => {
                    h39
                }
            };
            let v3: Str = match v1 {
                Adt11::C0(_, h40) => {
                    h40
                }
            };
            let m41 = f14(v3, Str::lit(">"));
            match m41 {
                None => {
                    Ok(v0)
                }
                Some(v4) => {
                    if f15(f16(v4, Str::lit(","))?)? {
                        f17(v2)
                    } else {
                        Ok(v0)
                    }
                }
            }
        }
    }
}

pub fn f9(v0: Str, v1: Adt6) -> Str {
    let m42 = f18(v0.clone(), v1);
    match m42 {
        None => {
            v0
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f10(v0: Str, v1: Str) -> bool {
    f19({
        let a43 = v0;
        utf8_encode(a43)
    }, 0u64, {
        let a44 = v1;
        utf8_encode(a44)
    })
}

pub fn f11() -> Str {
    Str::lit("@type_")
}

pub fn f12(p51: List<Adt11>, v1: Str) -> Option<Str> {
    let m50 = p51;
    {
        let mut m50 = m50;
        loop {
            let step = {
                let v0 = m50;
                let m45 = v0;
                match m45.uncons() {
                    None => {
                        Err::<List<Adt11>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a47 = match v2.clone() {
                            Adt11::C0(h46, _) => {
                                h46
                            }
                        };
                        let a48 = v1.clone();
                        if equal(a47, a48) {
                            Err::<List<Adt11>, Option<Str>>(Some(match v2 {
                                Adt11::C0(_, h49) => {
                                    h49
                                }
                            }))
                        } else {
                            Ok::<List<Adt11>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m50 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f13(v0: Str) -> R<Option<Adt11>> {
    let m52 = f20(v0.clone(), Str::lit("<"))?;
    match m52 {
        None => {
            Ok(None::<Adt11>)
        }
        Some(v1) => {
            Ok(Some(Adt11::C0(f21(v0.clone(), 0u64, v1), f21(v0.clone(), {
                let a53 = v1;
                let a54 = f22(Str::lit("<"));
                nat_add(a53, a54)?
            }, f22(v0)))))
        }
    }
}

pub fn f14(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a55 = v0.clone();
        utf8_encode(a55)
    };
    let v3: u64 = {
        let a56 = v2.clone();
        length_bytes(a56)
    };
    let v4: u64 = f22(v1.clone());
    if f23(v0, v1) {
        Some(f24(v2, 0u64, {
            let a57 = v3;
            let a58 = v4;
            nat_sub(a57, a58)
        }))
    } else {
        None::<Str>
    }
}

pub fn f15(p61: List<Str>) -> R<bool> {
    let m60 = p61;
    {
        let mut m60 = m60;
        loop {
            let step = {
                let v0 = m60;
                let m59 = v0;
                match m59.uncons() {
                    None => {
                        Err::<List<Str>, R<bool>>(Ok(true))
                    }
                    Some((v1, v2)) => {
                        if f25(v1)? {
                            Ok::<List<Str>, R<bool>>(v2)
                        } else {
                            Err::<List<Str>, R<bool>>(Ok(false))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m60 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f16(v0: Str, v1: Str) -> R<List<Str>> {
    let v2: Bytes = {
        let a62 = v0.clone();
        utf8_encode(a62)
    };
    let v3: Bytes = {
        let a63 = v1;
        utf8_encode(a63)
    };
    let a65 = {
        let a64 = v3.clone();
        length_bytes(a64)
    };
    let a66 = 0u64;
    if nat_eq(a65, a66) {
        Ok(List::cons(Str::lit(""), {
            let a67 = f26(v0)?;
            let a68 = List::cons(Str::lit(""), List::<Str>::nil());
            append_list(a67, a68)
        }))
    } else {
        f27({
            let a70 = {
                let a69 = v2.clone();
                length_bytes(a69)
            };
            let a71 = 1u64;
            nat_add(a70, a71)?
        }, v2, v3, 0u64, 0u64)
    }
}

pub fn f17(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a72 = v0;
        utf8_encode(a72)
    };
    let v2: u64 = {
        let a73 = v1.clone();
        length_bytes(a73)
    };
    Ok(f24(v1.clone(), 0u64, f28(v2, v1, v2)?))
}

pub fn f18(v0: Str, v1: Adt6) -> Option<Str> {
    let m75 = f29(match v1 {
        Adt6::C0(_, _, h74, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
            h74
        }
    }, v0);
    match m75 {
        None => {
            None::<Str>
        }
        Some(v2) => {
            Some(v2)
        }
    }
}

pub fn f19(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m80 = {
        let a77 = v0;
        let a78 = v1;
        let a79 = {
            let a76 = v2.clone();
            length_bytes(a76)
        };
        slice_bytes(a77, a78, a79)
    };
    match m80 {
        None => {
            false
        }
        Some(v3) => {
            let a81 = v3;
            let a82 = v2;
            equal(a81, a82)
        }
    }
}

pub fn f20(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a83 = v0;
        utf8_encode(a83)
    };
    f30({
        let a85 = {
            let a84 = v2.clone();
            length_bytes(a84)
        };
        let a86 = 1u64;
        nat_add(a85, a86)?
    }, v2, {
        let a87 = v1;
        utf8_encode(a87)
    }, 0u64)
}

pub fn f21(v0: Str, v1: u64, v2: u64) -> Str {
    f24({
        let a88 = v0;
        utf8_encode(a88)
    }, v1, v2)
}

pub fn f22(v0: Str) -> u64 {
    let a90 = {
        let a89 = v0;
        utf8_encode(a89)
    };
    length_bytes(a90)
}

pub fn f23(v0: Str, v1: Str) -> bool {
    let v2: Bytes = {
        let a91 = v0;
        utf8_encode(a91)
    };
    let v3: Bytes = {
        let a92 = v1;
        utf8_encode(a92)
    };
    let v4: u64 = {
        let a93 = v2.clone();
        length_bytes(a93)
    };
    let v5: u64 = {
        let a94 = v3.clone();
        length_bytes(a94)
    };
    let a95 = v5;
    let a96 = v4;
    if nat_le(a95, a96) {
        f19(v2, {
            let a97 = v4;
            let a98 = v5;
            nat_sub(a97, a98)
        }, v3)
    } else {
        false
    }
}

pub fn f24(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m104 = {
        let a101 = v0;
        let a102 = v1;
        let a103 = {
            let a99 = v2;
            let a100 = v1;
            nat_sub(a99, a100)
        };
        slice_bytes(a101, a102, a103)
    };
    match m104 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m106 = {
                let a105 = v3;
                utf8_decode(a105)
            };
            match m106 {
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

pub fn f25(v0: Str) -> R<bool> {
    let m107 = f31(f32(v0)?, Str::lit("'"));
    match m107 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            let a108 = f33(v1, Str::lit("'"))?;
            Ok(bool_not(a108))
        }
    }
}

pub fn f26(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a109 = v0;
        utf8_encode(a109)
    };
    f34({
        let a110 = v1.clone();
        length_bytes(a110)
    }, v1, 0u64)
}

pub fn f27(v0: u64, v1: Bytes, v2: Bytes, v3: u64, v4: u64) -> R<List<Str>> {
    let m111 = v0;
    if m111 == 0 {
        Ok(List::cons(f24(v1.clone(), v3, {
            let a112 = v1;
            length_bytes(a112)
        }), List::<Str>::nil()))
    } else {
        let v5 = m111 - 1;
        let a117 = {
            let a113 = v1.clone();
            length_bytes(a113)
        };
        let a118 = {
            let a115 = v4;
            let a116 = {
                let a114 = v2.clone();
                length_bytes(a114)
            };
            nat_add(a115, a116)?
        };
        if nat_lt(a117, a118) {
            Ok(List::cons(f24(v1.clone(), v3, {
                let a119 = v1;
                length_bytes(a119)
            }), List::<Str>::nil()))
        } else {
            if f19(v1.clone(), v4, v2.clone()) {
                Ok(List::cons(f24(v1.clone(), v3, v4), f27(v5, v1, v2.clone(), {
                    let a121 = v4;
                    let a122 = {
                        let a120 = v2.clone();
                        length_bytes(a120)
                    };
                    nat_add(a121, a122)?
                }, {
                    let a124 = v4;
                    let a125 = {
                        let a123 = v2;
                        length_bytes(a123)
                    };
                    nat_add(a124, a125)?
                })?))
            } else {
                f27(v5, v1, v2, v3, {
                    let a126 = v4;
                    let a127 = 1u64;
                    nat_add(a126, a127)?
                })
            }
        }
    }
}

pub fn f28(p134: u64, v1: Bytes, p135: u64) -> R<u64> {
    let m133 = (p134, p135);
    {
        let mut m133 = m133;
        loop {
            let step = {
                let (v0, v2) = m133;
                let m128 = v0;
                if m128 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m128 - 1;
                    let v4: u64 = f35(v1.clone(), v2)?;
                    let a129 = v4;
                    let a130 = 0u64;
                    if nat_eq(a129, a130) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a131 = v2;
                            let a132 = v4;
                            nat_sub(a131, a132)
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m133 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f29(p142: List<Adt11>, v1: Str) -> Option<Str> {
    let m141 = p142;
    {
        let mut m141 = m141;
        loop {
            let step = {
                let v0 = m141;
                let m136 = v0;
                match m136.uncons() {
                    None => {
                        Err::<List<Adt11>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a138 = match v2.clone() {
                            Adt11::C0(h137, _) => {
                                h137
                            }
                        };
                        let a139 = v1.clone();
                        if equal(a138, a139) {
                            Err::<List<Adt11>, Option<Str>>(Some(match v2 {
                                Adt11::C0(_, h140) => {
                                    h140
                                }
                            }))
                        } else {
                            Ok::<List<Adt11>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m141 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f30(p153: u64, v1: Bytes, v2: Bytes, p154: u64) -> R<Option<u64>> {
    let m152 = (p153, p154);
    {
        let mut m152 = m152;
        loop {
            let step = {
                let (v0, v3) = m152;
                let m143 = v0;
                if m143 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m143 - 1;
                    let a148 = {
                        let a144 = v1.clone();
                        length_bytes(a144)
                    };
                    let a149 = {
                        let a146 = v3;
                        let a147 = {
                            let a145 = v2.clone();
                            length_bytes(a145)
                        };
                        nat_add(a146, a147)?
                    };
                    if nat_lt(a148, a149) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f19(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a150 = v3;
                                let a151 = 1u64;
                                nat_add(a150, a151)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m152 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f31(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a155 = v0;
        utf8_encode(a155)
    };
    let v3: Bytes = {
        let a156 = v1;
        utf8_encode(a156)
    };
    if f19(v2.clone(), 0u64, v3.clone()) {
        Some(f24(v2.clone(), {
            let a157 = v3;
            length_bytes(a157)
        }, {
            let a158 = v2;
            length_bytes(a158)
        }))
    } else {
        None::<Str>
    }
}

pub fn f32(v0: Str) -> R<Str> {
    f17(f36(v0)?)
}

pub fn f33(v0: Str, v1: Str) -> R<bool> {
    let m159 = f20(v0, v1)?;
    match m159 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f34(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m160 = v0;
    if m160 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m160 - 1;
        let a162 = {
            let a161 = v1.clone();
            length_bytes(a161)
        };
        let a163 = v2;
        if nat_le(a162, a163) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f37(f38(v1.clone(), v2)?);
            Ok(List::cons(f24(v1.clone(), v2, {
                let a164 = v2;
                let a165 = v4;
                nat_add(a164, a165)?
            }), f34(v3, v1, {
                let a166 = v2;
                let a167 = v4;
                nat_add(a166, a167)?
            })?))
        }
    }
}

pub fn f35(v0: Bytes, v1: u64) -> R<u64> {
    let a168 = v1;
    let a169 = 0u64;
    if nat_eq(a168, a169) {
        Ok(0u64)
    } else {
        if f39(f38(v0.clone(), {
            let a170 = v1;
            let a171 = 1u64;
            nat_sub(a170, a171)
        })?) {
            Ok(1u64)
        } else {
            let a172 = 2u64;
            let a173 = v1;
            if if nat_le(a172, a173) {
                let a176 = f40(v0.clone(), {
                    let a174 = v1;
                    let a175 = 2u64;
                    nat_sub(a174, a175)
                })?;
                let a177 = 2u64;
                nat_eq(a176, a177)
            } else {
                false
            } {
                Ok(2u64)
            } else {
                let a178 = 3u64;
                let a179 = v1;
                if if nat_le(a178, a179) {
                    let a182 = f40(v0, {
                        let a180 = v1;
                        let a181 = 3u64;
                        nat_sub(a180, a181)
                    })?;
                    let a183 = 3u64;
                    nat_eq(a182, a183)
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

pub fn f36(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a184 = v0;
        utf8_encode(a184)
    };
    let v2: u64 = {
        let a185 = v1.clone();
        length_bytes(a185)
    };
    Ok(f24(v1.clone(), f41(v2, v1, 0u64)?, v2))
}

pub fn f37(v0: u64) -> u64 {
    let a186 = v0;
    let a187 = 128u64;
    if nat_lt(a186, a187) {
        1u64
    } else {
        let a188 = v0;
        let a189 = 224u64;
        if nat_lt(a188, a189) {
            2u64
        } else {
            let a190 = v0;
            let a191 = 240u64;
            if nat_lt(a190, a191) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f38(v0: Bytes, v1: u64) -> R<u64> {
    let m194 = {
        let a192 = v0;
        let a193 = v1;
        index_bytes(a192, a193)
    };
    match m194 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a239 = {
                let a215 = {
                    let a203 = {
                        let a197 = {
                            let a195 = v3;
                            let a196 = 128u8;
                            fixed_u8::bit_and(a195, a196)
                        };
                        let a198 = 128u8;
                        if equal(a197, a198) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a204 = {
                        let a201 = {
                            let a199 = v3;
                            let a200 = 64u8;
                            fixed_u8::bit_and(a199, a200)
                        };
                        let a202 = 64u8;
                        if equal(a201, a202) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a203, a204)?
                };
                let a216 = {
                    let a213 = {
                        let a207 = {
                            let a205 = v3;
                            let a206 = 32u8;
                            fixed_u8::bit_and(a205, a206)
                        };
                        let a208 = 32u8;
                        if equal(a207, a208) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a214 = {
                        let a211 = {
                            let a209 = v3;
                            let a210 = 16u8;
                            fixed_u8::bit_and(a209, a210)
                        };
                        let a212 = 16u8;
                        if equal(a211, a212) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a213, a214)?
                };
                nat_add(a215, a216)?
            };
            let a240 = {
                let a237 = {
                    let a225 = {
                        let a219 = {
                            let a217 = v3;
                            let a218 = 8u8;
                            fixed_u8::bit_and(a217, a218)
                        };
                        let a220 = 8u8;
                        if equal(a219, a220) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a226 = {
                        let a223 = {
                            let a221 = v3;
                            let a222 = 4u8;
                            fixed_u8::bit_and(a221, a222)
                        };
                        let a224 = 4u8;
                        if equal(a223, a224) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a225, a226)?
                };
                let a238 = {
                    let a235 = {
                        let a229 = {
                            let a227 = v3;
                            let a228 = 2u8;
                            fixed_u8::bit_and(a227, a228)
                        };
                        let a230 = 2u8;
                        if equal(a229, a230) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a236 = {
                        let a233 = {
                            let a231 = v3;
                            let a232 = 1u8;
                            fixed_u8::bit_and(a231, a232)
                        };
                        let a234 = 1u8;
                        if equal(a233, a234) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a235, a236)?
                };
                nat_add(a237, a238)?
            };
            nat_add(a239, a240)
        }
    }
}

pub fn f39(v0: u64) -> bool {
    let a241 = v0;
    let a242 = 32u64;
    if nat_eq(a241, a242) {
        true
    } else {
        let a243 = 9u64;
        let a244 = v0;
        if nat_le(a243, a244) {
            let a245 = v0;
            let a246 = 13u64;
            nat_le(a245, a246)
        } else {
            false
        }
    }
}

pub fn f40(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f38(v0.clone(), v1)?;
    let v3: u64 = f38(v0.clone(), {
        let a247 = v1;
        let a248 = 1u64;
        nat_add(a247, a248)?
    })?;
    let v4: u64 = f38(v0, {
        let a249 = v1;
        let a250 = 2u64;
        nat_add(a249, a250)?
    })?;
    if f39(v2) {
        Ok(1u64)
    } else {
        let a251 = v2;
        let a252 = 194u64;
        if nat_eq(a251, a252) {
            let a253 = v3;
            let a254 = 133u64;
            if if nat_eq(a253, a254) {
                true
            } else {
                let a255 = v3;
                let a256 = 160u64;
                nat_eq(a255, a256)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            let a257 = v2;
            let a258 = 225u64;
            if nat_eq(a257, a258) {
                let a259 = v3;
                let a260 = 154u64;
                if if nat_eq(a259, a260) {
                    let a261 = v4;
                    let a262 = 128u64;
                    nat_eq(a261, a262)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                let a263 = v2;
                let a264 = 226u64;
                if nat_eq(a263, a264) {
                    let a265 = v3;
                    let a266 = 128u64;
                    if nat_eq(a265, a266) {
                        let a267 = 128u64;
                        let a268 = v4;
                        if if if nat_le(a267, a268) {
                            let a269 = v4;
                            let a270 = 138u64;
                            nat_le(a269, a270)
                        } else {
                            false
                        } {
                            true
                        } else {
                            let a271 = v4;
                            let a272 = 168u64;
                            if nat_eq(a271, a272) {
                                true
                            } else {
                                let a273 = v4;
                                let a274 = 169u64;
                                if nat_eq(a273, a274) {
                                    true
                                } else {
                                    let a275 = v4;
                                    let a276 = 175u64;
                                    nat_eq(a275, a276)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        let a277 = v3;
                        let a278 = 129u64;
                        if if nat_eq(a277, a278) {
                            let a279 = v4;
                            let a280 = 159u64;
                            nat_eq(a279, a280)
                        } else {
                            false
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    }
                } else {
                    let a281 = v2;
                    let a282 = 227u64;
                    if if nat_eq(a281, a282) {
                        let a283 = v3;
                        let a284 = 128u64;
                        if nat_eq(a283, a284) {
                            let a285 = v4;
                            let a286 = 128u64;
                            nat_eq(a285, a286)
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

pub fn f41(p293: u64, v1: Bytes, p294: u64) -> R<u64> {
    let m292 = (p293, p294);
    {
        let mut m292 = m292;
        loop {
            let step = {
                let (v0, v2) = m292;
                let m287 = v0;
                if m287 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m287 - 1;
                    let v4: u64 = f40(v1.clone(), v2)?;
                    let a288 = v4;
                    let a289 = 0u64;
                    if nat_eq(a288, a289) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a290 = v2;
                            let a291 = v4;
                            nat_add(a290, a291)?
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m292 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn run(p0: Adt0, p1: Adt6) -> R<Option<Adt21>> {
    f0(p0, p1)
}
