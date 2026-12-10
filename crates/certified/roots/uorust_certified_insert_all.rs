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
    C0,
    C1,
    C2(Option<u64>),
    C3(u64),
    C4(Adt1),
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
    C15(std::rc::Rc<Adt0>),
    C16(std::rc::Rc<Adt0>, std::rc::Rc<Adt0>),
    C17(std::rc::Rc<Adt0>),
    C18(List<Adt0>),
    C19(List<Adt0>),
    C20(std::rc::Rc<Adt0>, std::rc::Rc<Adt0>, bool),
    C21(std::rc::Rc<Adt0>, bool),
    C22(List<Adt0>, std::rc::Rc<Adt0>),
    C23(Str),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Adt2 {
    C0(bool, Adt3, List<Adt16>, List<Adt20>, List<Str>),
}

#[derive(Clone)]
pub enum Adt3 {
    C0(List<Adt4>, List<Adt5>, List<Adt6>, List<Adt6>, List<Adt7>, List<List<Str>>, List<Adt4>, List<Adt4>, bool, List<Adt8>, List<Adt9>, List<Adt10>, List<Adt12>, List<Str>, List<Adt6>, bool, List<Adt6>, bool, List<Adt13>, List<Adt13>, List<Adt13>, List<Adt14>),
}

#[derive(Clone)]
pub enum Adt4 {
    C0(Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(Str, List<(Str, Adt0)>),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(Str, Str),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(Str, List<(Str, List<(Option<Str>, Adt0)>)>),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(Str, Adt1),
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
    C0(Str, Adt0),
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
    C0(Str, List<Adt0>, Adt0, Option<Adt18>),
}

#[derive(Clone)]
pub enum Adt18 {
    C0(List<Str>, List<Adt13>, List<Adt19>),
}

#[derive(Clone)]
pub enum Adt19 {
    C0(Str, Str, Str, Str, Adt0),
}

#[derive(Clone)]
pub enum Adt20 {
    C0(u64, List<Str>),
}

#[derive(Clone)]
pub enum Adt21 {
    C0(Str, List<Str>, Adt0, List<Str>, List<Adt22>, List<Adt24>, Str, List<Adt32>, List<Adt6>, bool, Option<List<Str>>, List<Str>, List<Adt6>, List<Adt33>, List<Adt34>, Option<Str>, List<Adt6>, List<Adt33>, List<Adt33>, Option<Adt0>, Option<Str>, List<Adt19>),
}

#[derive(Clone)]
pub enum Adt22 {
    C0(Str, Adt23),
}

#[derive(Clone)]
pub enum Adt23 {
    C0(Adt17, List<u64>),
}

#[derive(Clone)]
pub enum Adt24 {
    C0(Str, Adt25),
}

#[derive(Clone)]
pub enum Adt25 {
    C0(List<Str>, Adt26),
}

#[derive(Clone)]
pub enum Adt26 {
    C0(Str, std::rc::Rc<Adt27>),
}

#[derive(Clone)]
pub enum Adt27 {
    C0(bool, std::rc::Rc<Adt26>),
    C1(std::rc::Rc<Adt26>),
    C2(std::rc::Rc<Adt26>, Str),
    C3(List<Adt26>, std::rc::Rc<Adt26>),
    C4(std::rc::Rc<Adt26>),
    C5(List<Adt26>),
    C6(bool, Adt28),
    C7,
}

#[derive(Clone)]
pub enum Adt28 {
    C0(List<Adt29>, Str),
}

#[derive(Clone)]
pub enum Adt29 {
    C0(Str, Adt30),
}

#[derive(Clone)]
pub enum Adt30 {
    C0,
    C1(List<Adt31>),
    C2,
}

#[derive(Clone)]
pub enum Adt31 {
    C0(Adt26),
    C1(Str),
}

#[derive(Clone)]
pub enum Adt32 {
    C0(Str, (Str, Adt0)),
}

#[derive(Clone)]
pub enum Adt33 {
    C0(Str, u64),
}

#[derive(Clone)]
pub enum Adt34 {
    C0(List<Adt35>, Adt44, List<Adt32>, List<Adt33>),
}

#[derive(Clone)]
pub enum Adt35 {
    C0(std::rc::Rc<Adt36>),
    C1,
    C2(std::rc::Rc<Adt35>),
    C3(std::rc::Rc<Adt37>),
    C4(List<Adt35>),
    C5(Adt38),
    C6(Adt39),
    C7(List<Adt35>),
    C8,
    C9(Adt42),
    C10(std::rc::Rc<Adt43>),
    C11(Adt28),
    C12(List<Adt35>),
    C13(std::rc::Rc<Adt76>),
    C14,
}

#[derive(Clone)]
pub enum Adt36 {
    C0(Str, bool, std::rc::Rc<Option<Adt35>>),
}

#[derive(Clone)]
pub enum Adt37 {
    C0(std::rc::Rc<Adt35>, Adt26),
}

#[derive(Clone)]
pub enum Adt38 {
    C0(Adt28, List<Adt35>),
}

#[derive(Clone)]
pub enum Adt39 {
    C0(Adt28, List<Adt40>, bool),
}

#[derive(Clone)]
pub enum Adt40 {
    C0(Adt41, Adt35),
}

#[derive(Clone)]
pub enum Adt41 {
    C0(Str),
    C1(u64),
}

#[derive(Clone)]
pub enum Adt42 {
    C0(bool),
    C1(Option<u64>, Str),
    C2(Str),
    C3(Str),
    C4(u64),
    C5(List<u64>),
    C6,
}

#[derive(Clone)]
pub enum Adt43 {
    C0(std::rc::Rc<Option<Adt44>>, std::rc::Rc<Option<Adt44>>, bool),
}

#[derive(Clone)]
pub enum Adt44 {
    C0(List<Adt44>),
    C1(std::rc::Rc<Adt45>),
    C2(std::rc::Rc<Adt46>),
    C3(Adt48),
    C4(std::rc::Rc<Adt56>),
    C5(std::rc::Rc<Adt57>),
    C6(std::rc::Rc<Adt58>),
    C7(std::rc::Rc<Adt59>),
    C8(bool),
    C9(std::rc::Rc<Adt60>),
    C10(std::rc::Rc<Adt61>),
    C11(std::rc::Rc<Adt62>),
    C12(std::rc::Rc<Adt63>),
    C13(std::rc::Rc<Adt64>),
    C14(Adt42),
    C15(Adt65),
    C16(std::rc::Rc<Adt53>),
    C17(std::rc::Rc<Adt66>),
    C18(std::rc::Rc<Adt68>),
    C19(std::rc::Rc<Adt44>),
    C20(Adt28),
    C21(std::rc::Rc<Adt69>),
    C22(std::rc::Rc<Option<Adt44>>),
    C23(std::rc::Rc<Adt70>),
    C24(std::rc::Rc<Adt44>),
    C25(List<Adt44>),
    C26(std::rc::Rc<Adt72>),
    C27(std::rc::Rc<Adt74>),
    C28(Adt75),
}

#[derive(Clone)]
pub enum Adt45 {
    C0(std::rc::Rc<Adt44>, std::rc::Rc<Adt44>),
}

#[derive(Clone)]
pub enum Adt46 {
    C0(std::rc::Rc<Adt44>, Adt47, std::rc::Rc<Adt44>),
}

#[derive(Clone)]
pub enum Adt47 {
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
pub enum Adt48 {
    C0(bool, Adt49),
}

#[derive(Clone)]
pub enum Adt49 {
    C0(List<Adt50>),
}

#[derive(Clone)]
pub enum Adt50 {
    C0(Adt51),
    C1(Adt44, bool),
    C2(Adt53),
    C3,
}

#[derive(Clone)]
pub enum Adt51 {
    C0(Adt35, Option<Adt52>),
}

#[derive(Clone)]
pub enum Adt52 {
    C0(Adt44, Option<Adt44>),
}

#[derive(Clone)]
pub enum Adt53 {
    C0(Adt28, Option<Adt54>, std::rc::Rc<Option<Adt55>>),
}

#[derive(Clone)]
pub enum Adt54 {
    C0(List<Adt44>),
}

#[derive(Clone)]
pub enum Adt55 {
    C0(std::rc::Rc<Adt44>, std::rc::Rc<Adt35>),
}

#[derive(Clone)]
pub enum Adt56 {
    C0(bool, std::rc::Rc<Option<Adt44>>),
}

#[derive(Clone)]
pub enum Adt57 {
    C0(std::rc::Rc<Adt44>, List<Adt44>),
}

#[derive(Clone)]
pub enum Adt58 {
    C0(std::rc::Rc<Adt44>, Adt26),
}

#[derive(Clone)]
pub enum Adt59 {
    C0(List<Adt35>, std::rc::Rc<Adt44>, bool),
}

#[derive(Clone)]
pub enum Adt60 {
    C0(std::rc::Rc<Adt44>, Adt41),
}

#[derive(Clone)]
pub enum Adt61 {
    C0(bool, std::rc::Rc<Adt35>, std::rc::Rc<Adt44>, Adt49),
}

#[derive(Clone)]
pub enum Adt62 {
    C0(std::rc::Rc<Adt44>, Adt49, std::rc::Rc<Option<Adt44>>),
}

#[derive(Clone)]
pub enum Adt63 {
    C0(std::rc::Rc<Adt44>, std::rc::Rc<Adt44>),
}

#[derive(Clone)]
pub enum Adt64 {
    C0(std::rc::Rc<Adt35>, std::rc::Rc<Adt44>),
}

#[derive(Clone)]
pub enum Adt65 {
    C0(bool, Adt49),
}

#[derive(Clone)]
pub enum Adt66 {
    C0(std::rc::Rc<Adt44>, List<Adt67>),
}

#[derive(Clone)]
pub enum Adt67 {
    C0(Adt35, Adt44),
}

#[derive(Clone)]
pub enum Adt68 {
    C0(std::rc::Rc<Adt44>, Str, Option<List<Adt31>>, List<Adt44>),
}

#[derive(Clone)]
pub enum Adt69 {
    C0(bool, std::rc::Rc<Adt44>),
}

#[derive(Clone)]
pub enum Adt70 {
    C0(bool, Adt28, List<Adt71>, std::rc::Rc<Option<Adt44>>),
}

#[derive(Clone)]
pub enum Adt71 {
    C0(Adt41, Adt44),
}

#[derive(Clone)]
pub enum Adt72 {
    C0(Adt73, std::rc::Rc<Adt44>),
}

#[derive(Clone)]
pub enum Adt73 {
    C0,
    C1,
    C2,
}

#[derive(Clone)]
pub enum Adt74 {
    C0(bool, std::rc::Rc<Adt44>, Adt49),
}

#[derive(Clone)]
pub enum Adt75 {
    C0(Str, List<Adt44>, List<Adt49>),
}

#[derive(Clone)]
pub enum Adt76 {
    C0(std::rc::Rc<Adt35>, std::rc::Rc<Adt44>),
}

#[derive(Clone)]
pub enum Adt77 {
    C0(List<u64>, List<Str>, List<Str>, List<Adt0>, List<Str>, List<Adt78>, List<Adt0>),
}

#[derive(Clone)]
pub enum Adt78 {
    C0(Str, List<Adt6>, Str, Adt79, List<Str>, List<Str>, bool, bool, Option<(Str, List<Adt81>)>),
}

#[derive(Clone)]
pub enum Adt79 {
    C0(Str),
    C1(Str, List<Adt80>),
    C2(std::rc::Rc<Adt79>, std::rc::Rc<Adt79>, std::rc::Rc<Adt79>),
    C3(Str, Str, std::rc::Rc<Adt79>, std::rc::Rc<Adt79>),
}

#[derive(Clone)]
pub enum Adt80 {
    C0(Str, Adt79),
}

#[derive(Clone)]
pub enum Adt81 {
    C0(Str, List<Str>, List<Adt6>),
    C1(Str, List<Str>, List<Str>),
    C2(Str, List<Str>, List<Adt4>, Option<Str>),
    C3(Str, List<Str>, List<Adt6>, Str, Adt79, List<Str>, Option<Str>, Option<Adt4>, Option<Str>),
    C4(Str, List<Str>, List<Adt6>, Str, Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt82 {
    C0(Str, Adt77),
}

#[derive(Clone)]
pub enum Adt83 {
    C0,
    C1,
    C2,
    C3,
}

pub fn f0(v0: Adt0, v1: Adt0, v2: Str, v3: Adt2, v4: Adt21, v5: Adt77) -> R<Adt82> {
    let v6: Adt82 = f1(v4.clone(), v3.clone(), v5, Str::lit("set"))?;
    let v7: Str = match v6.clone() {
        Adt82::C0(h1, _) => {
            h1
        }
    };
    let v8: Adt77 = match v6 {
        Adt82::C0(_, h2) => {
            h2
        }
    };
    let v9: Adt82 = f1(v4.clone(), v3.clone(), v8, Str::lit("items"))?;
    let v10: Str = match v9.clone() {
        Adt82::C0(h3, _) => {
            h3
        }
    };
    let v11: Adt77 = match v9 {
        Adt82::C0(_, h4) => {
            h4
        }
    };
    let v12: Adt82 = f1(v4.clone(), v3.clone(), v11, Str::lit("head"))?;
    let v13: Str = match v12.clone() {
        Adt82::C0(h5, _) => {
            h5
        }
    };
    let v14: Adt77 = match v12 {
        Adt82::C0(_, h6) => {
            h6
        }
    };
    let v15: Adt82 = f1(v4.clone(), v3.clone(), v14, Str::lit("rest"))?;
    let v16: Str = match v15.clone() {
        Adt82::C0(h7, _) => {
            h7
        }
    };
    let v17: Adt77 = match v15 {
        Adt82::C0(_, h8) => {
            h8
        }
    };
    let v18: Str = f2(v4, v3, v17.clone(), Str::lit("InsertAll"))?;
    let v19: Adt79 = Adt79::C1(v10.clone(), List::cons(Adt80::C0(Str::lit("List.nil"), Adt79::C0(v7.clone())), List::cons(Adt80::C0({
        let a11 = {
            let a9 = List::cons(Str::lit("List.cons "), List::cons(v13.clone(), List::<Str>::nil()));
            let a10 = List::cons(Str::lit(" "), List::cons(v16.clone(), List::<Str>::nil()));
            append_list(a9, a10)
        };
        let a12 = Str::lit("");
        join(a11, a12)
    }, Adt79::C0({
        let a19 = {
            let a17 = {
                let a13 = List::cons(Str::lit("("), List::cons(v18.clone(), List::<Str>::nil()));
                let a14 = List::cons(Str::lit(" "), List::cons(v16, List::cons(Str::lit(" ("), List::<Str>::nil())));
                append_list(a13, a14)
            };
            let a18 = {
                let a15 = List::cons(v2.clone(), List::cons(Str::lit(" "), List::cons(v7.clone(), List::<Str>::nil())));
                let a16 = List::cons(Str::lit(" "), List::cons(v13, List::cons(Str::lit("))"), List::<Str>::nil())));
                append_list(a15, a16)
            };
            append_list(a17, a18)
        };
        let a20 = Str::lit("");
        join(a19, a20)
    })), List::<Adt80>::nil())));
    let v20: List<Str> = f3(v17.clone(), v2.clone());
    let v21: Adt77 = f4(v17, Adt78::C0(v18.clone(), List::cons(Adt6::C0(v10, f5(v1)?), List::cons(Adt6::C0(v7, f5(v0.clone())?), List::<Adt6>::nil())), f5(v0)?, v19, f6(List::cons({
        let a21 = List::cons(Str::lit("#"), List::cons(v2, List::<Str>::nil()));
        let a22 = Str::lit("");
        join(a21, a22)
    }, List::<Str>::nil()), List::<Str>::nil()), v20, true, false, None::<(Str, List<Adt81>)>));
    let v22: Adt77 = f7(v21, {
        let a23 = List::cons(Str::lit("#"), List::cons(v18.clone(), List::<Str>::nil()));
        let a24 = Str::lit("");
        join(a23, a24)
    });
    Ok(Adt82::C0(v18, v22))
}

pub fn f1(v0: Adt21, v1: Adt2, v2: Adt77, v3: Str) -> R<Adt82> {
    let v4: Str = f8(v3.clone(), f9(v0, v1, v2.clone(), v3, List::<Str>::nil()))?;
    let v5: List<Str> = match v2.clone() {
        Adt77::C0(_, _, h25, _, _, _, _) => {
            h25
        }
    };
    let v6: List<Str> = {
        let a26 = v5;
        let a27 = List::cons(v4.clone(), List::<Str>::nil());
        append_list(a26, a27)
    };
    Ok(Adt82::C0(v4, Adt77::C0(match v2.clone() {
        Adt77::C0(h28, _, _, _, _, _, _) => {
            h28
        }
    }, match v2.clone() {
        Adt77::C0(_, h29, _, _, _, _, _) => {
            h29
        }
    }, v6, match v2.clone() {
        Adt77::C0(_, _, _, h30, _, _, _) => {
            h30
        }
    }, match v2.clone() {
        Adt77::C0(_, _, _, _, h31, _, _) => {
            h31
        }
    }, match v2.clone() {
        Adt77::C0(_, _, _, _, _, h32, _) => {
            h32
        }
    }, match v2 {
        Adt77::C0(_, _, _, _, _, _, h33) => {
            h33
        }
    })))
}

pub fn f2(v0: Adt21, v1: Adt2, v2: Adt77, v3: Str) -> R<Str> {
    let v4: Str = {
        let a35 = List::cons(match v0.clone() {
            Adt21::C0(_, _, _, _, _, _, h34, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                h34
            }
        }, List::cons(v3, List::<Str>::nil()));
        let a36 = Str::lit("");
        join(a35, a36)
    };
    let v5: List<Str> = f10(match v2.clone() {
        Adt77::C0(_, _, _, _, _, h37, _) => {
            h37
        }
    });
    f8(v4.clone(), f9(v0, v1, v2, v4, v5))
}

pub fn f3(v0: Adt77, v1: Str) -> List<Str> {
    let m38 = f11(v0, v1);
    match m38 {
        None => {
            List::<Str>::nil()
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f4(v0: Adt77, v1: Adt78) -> Adt77 {
    let v2: List<Adt78> = match v0.clone() {
        Adt77::C0(_, _, _, _, _, h39, _) => {
            h39
        }
    };
    let v3: List<Adt78> = {
        let a40 = v2;
        let a41 = List::cons(v1, List::<Adt78>::nil());
        append_list(a40, a41)
    };
    Adt77::C0(match v0.clone() {
        Adt77::C0(h42, _, _, _, _, _, _) => {
            h42
        }
    }, match v0.clone() {
        Adt77::C0(_, h43, _, _, _, _, _) => {
            h43
        }
    }, match v0.clone() {
        Adt77::C0(_, _, h44, _, _, _, _) => {
            h44
        }
    }, match v0.clone() {
        Adt77::C0(_, _, _, h45, _, _, _) => {
            h45
        }
    }, match v0.clone() {
        Adt77::C0(_, _, _, _, h46, _, _) => {
            h46
        }
    }, v3, match v0 {
        Adt77::C0(_, _, _, _, _, _, h47) => {
            h47
        }
    })
}

pub fn f5(v0: Adt0) -> R<Str> {
    let m48 = v0;
    match m48 {
        Adt0::C0 => {
            Ok(Str::lit("Unit"))
        }
        Adt0::C1 => {
            Ok(Str::lit("Bool"))
        }
        Adt0::C2(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt0::C3(_) => {
            Ok(Str::lit("Int64"))
        }
        Adt0::C4(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt0::C5(_) => {
            Ok(Str::lit("Int"))
        }
        Adt0::C6 => {
            Ok(Str::lit("Int"))
        }
        Adt0::C7 => {
            Ok(Str::lit("(Int * Int)"))
        }
        Adt0::C8(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt0::C9 => {
            Ok(Str::lit("String"))
        }
        Adt0::C10 => {
            Ok(Str::lit("String"))
        }
        Adt0::C11 => {
            Ok(Str::lit("Nat"))
        }
        Adt0::C12 => {
            let a49 = List::cons(f12(), List::cons(Str::lit("::ParseIntError"), List::<Str>::nil()));
            let a50 = Str::lit("");
            Ok(join(a49, a50))
        }
        Adt0::C13 => {
            let a51 = List::cons(f12(), List::cons(Str::lit("::FilePath"), List::<Str>::nil()));
            let a52 = Str::lit("");
            Ok(join(a51, a52))
        }
        Adt0::C14(v6) => {
            Ok(v6)
        }
        Adt0::C15(r97) => {
            let v7 = (*r97).clone();
            let a55 = {
                let a53 = List::cons(Str::lit("(Option "), List::<Str>::nil());
                let a54 = List::cons(f5(v7)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a53, a54)
            };
            let a56 = Str::lit("");
            Ok(join(a55, a56))
        }
        Adt0::C16(r98, r99) => {
            let v8 = (*r98).clone();
            let v9 = (*r99).clone();
            let a59 = {
                let a57 = List::cons(Str::lit("(Result "), List::cons(f5(v8)?, List::<Str>::nil()));
                let a58 = List::cons(Str::lit(" "), List::cons(f5(v9)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a57, a58)
            };
            let a60 = Str::lit("");
            Ok(join(a59, a60))
        }
        Adt0::C17(r100) => {
            let v10 = (*r100).clone();
            let a63 = {
                let a61 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a62 = List::cons(f5(v10)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a61, a62)
            };
            let a64 = Str::lit("");
            Ok(join(a63, a64))
        }
        Adt0::C18(v11) => {
            let a67 = List::cons(Str::lit("Tuple"), List::cons({
                let a65 = f13(v11)?;
                let a66 = Str::lit("");
                join(a65, a66)
            }, List::<Str>::nil()));
            let a68 = Str::lit("");
            Ok(join(a67, a68))
        }
        Adt0::C19(v12) => {
            Ok(f14(f15(v12)?))
        }
        Adt0::C20(r101, r102, _) => {
            let v13 = (*r101).clone();
            let v14 = (*r102).clone();
            let a72 = {
                let a70 = {
                    let a69 = f16(v13.clone());
                    length_list(a69)
                };
                let a71 = 0u64;
                nat_eq(a70, a71)
            };
            if if bool_not(a72) {
                true
            } else {
                let a76 = {
                    let a74 = {
                        let a73 = f16(v14.clone());
                        length_list(a73)
                    };
                    let a75 = 0u64;
                    nat_eq(a74, a75)
                };
                bool_not(a76)
            } {
                let a79 = {
                    let a77 = List::cons(Str::lit("(List ("), List::cons(f5(v13)?, List::<Str>::nil()));
                    let a78 = List::cons(Str::lit(" * "), List::cons(f5(v14)?, List::cons(Str::lit("))"), List::<Str>::nil())));
                    append_list(a77, a78)
                };
                let a80 = Str::lit("");
                Ok(join(a79, a80))
            } else {
                let a83 = {
                    let a81 = List::cons(Str::lit("(List Tuple"), List::cons(f17(v13)?, List::<Str>::nil()));
                    let a82 = List::cons(f17(v14)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                    append_list(a81, a82)
                };
                let a84 = Str::lit("");
                Ok(join(a83, a84))
            }
        }
        Adt0::C21(r103, _) => {
            let v16 = (*r103).clone();
            let a87 = {
                let a85 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a86 = List::cons(f5(v16)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a85, a86)
            };
            let a88 = Str::lit("");
            Ok(join(a87, a88))
        }
        Adt0::C22(v18, r104) => {
            let v19 = (*r104).clone();
            let a93 = {
                let a91 = List::cons(Str::lit("(Fn ("), List::cons({
                    let a89 = f18(v18)?;
                    let a90 = Str::lit(" ");
                    join(a89, a90)
                }, List::<Str>::nil()));
                let a92 = List::cons(Str::lit(") "), List::cons(f5(v19)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a91, a92)
            };
            let a94 = Str::lit("");
            Ok(join(a93, a94))
        }
        Adt0::C23(v20) => {
            let a95 = List::cons(Str::lit("'"), List::cons(v20, List::<Str>::nil()));
            let a96 = Str::lit("");
            Ok(join(a95, a96))
        }
    }
}

pub fn f6(p107: List<Str>, p108: List<Str>) -> List<Str> {
    let m106 = (p107, p108);
    {
        let mut m106 = m106;
        loop {
            let step = {
                let (v0, v1) = m106;
                let m105 = v0;
                match m105.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f19(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m106 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f7(v0: Adt77, v1: Str) -> Adt77 {
    let v2: List<Str> = match v0.clone() {
        Adt77::C0(_, h109, _, _, _, _, _) => {
            h109
        }
    };
    let v3: List<Str> = f20(v2, v1);
    Adt77::C0(match v0.clone() {
        Adt77::C0(h110, _, _, _, _, _, _) => {
            h110
        }
    }, v3, match v0.clone() {
        Adt77::C0(_, _, h111, _, _, _, _) => {
            h111
        }
    }, match v0.clone() {
        Adt77::C0(_, _, _, h112, _, _, _) => {
            h112
        }
    }, match v0.clone() {
        Adt77::C0(_, _, _, _, h113, _, _) => {
            h113
        }
    }, match v0.clone() {
        Adt77::C0(_, _, _, _, _, h114, _) => {
            h114
        }
    }, match v0 {
        Adt77::C0(_, _, _, _, _, _, h115) => {
            h115
        }
    })
}

pub fn f8(v0: Str, v1: List<Str>) -> R<Str> {
    let v2: u64 = f21(f22(f23(v1.clone(), v0.clone()))?, 0u64);
    let m122 = {
        let a118 = {
            let a116 = v2;
            let a117 = 1u64;
            nat_add(a116, a117)?
        };
        let a119 = 4294967296u64;
        if nat_lt(a118, a119) {
            Some({
                let a120 = v2;
                let a121 = 1u64;
                nat_add(a120, a121)?
            })
        } else {
            None::<u64>
        }
    };
    match m122 {
        None => {
            let m128 = f24(f25(f26(1u64, {
                let a126 = {
                    let a124 = {
                        let a123 = v1.clone();
                        length_list(a123)
                    };
                    let a125 = 2u64;
                    nat_add(a124, a125)?
                };
                let a127 = 1u64;
                nat_sub(a126, a127)
            })?, v0)?, v1);
            match m128 {
                None => {
                    Ok(Str::lit(""))
                }
                Some(v3) => {
                    Ok(v3)
                }
            }
        }
        Some(v4) => {
            let a129 = List::cons(v0, List::cons(f27(v4)?, List::<Str>::nil()));
            let a130 = Str::lit("");
            Ok(join(a129, a130))
        }
    }
}

pub fn f9(v0: Adt21, v1: Adt2, v2: Adt77, v3: Str, v4: List<Str>) -> List<Str> {
    f28({
        let a144 = {
            let a142 = {
                let a139 = {
                    let a136 = {
                        let a133 = f29(f30(match v0.clone() {
                            Adt21::C0(_, _, _, _, _, _, _, h131, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                                h131
                            }
                        }));
                        let a134 = match v0 {
                            Adt21::C0(_, _, _, _, _, _, _, _, _, _, _, h132, _, _, _, _, _, _, _, _, _, _) => {
                                h132
                            }
                        };
                        append_list(a133, a134)
                    };
                    let a137 = f31(f32(match v1.clone() {
                        Adt2::C0(_, _, h135, _, _) => {
                            h135
                        }
                    }));
                    append_list(a136, a137)
                };
                let a140 = match v1 {
                    Adt2::C0(_, _, _, _, h138) => {
                        h138
                    }
                };
                append_list(a139, a140)
            };
            let a143 = match v2 {
                Adt77::C0(_, _, h141, _, _, _, _) => {
                    h141
                }
            };
            append_list(a142, a143)
        };
        let a145 = v4;
        append_list(a144, a145)
    }, v3)
}

pub fn f10(v0: List<Adt78>) -> List<Str> {
    let m146 = v0;
    match m146.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt78::C0(h147, _, _, _, _, _, _, _, _) => {
                    h147
                }
            }, f10(v2))
        }
    }
}

pub fn f11(v0: Adt77, v1: Str) -> Option<List<Str>> {
    let m149 = f33(match v0 {
        Adt77::C0(_, _, _, _, _, h148, _) => {
            h148
        }
    }, v1);
    match m149 {
        None => {
            None::<List<Str>>
        }
        Some(v2) => {
            Some(match v2 {
                Adt78::C0(_, _, _, _, _, h150, _, _, _) => {
                    h150
                }
            })
        }
    }
}

pub fn f12() -> Str {
    Str::lit("Prelude")
}

pub fn f13(v0: List<Adt0>) -> R<List<Str>> {
    let m151 = v0;
    match m151.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f17(v1)?, f13(v2)?))
        }
    }
}

pub fn f14(v0: List<Str>) -> Str {
    let m152 = v0;
    match m152.uncons() {
        None => {
            Str::lit("Unit")
        }
        Some((v1, v2)) => {
            let m153 = v2.clone();
            match m153.uncons() {
                None => {
                    v1
                }
                Some((_, _)) => {
                    let a156 = {
                        let a154 = List::cons(Str::lit("("), List::cons(v1, List::<Str>::nil()));
                        let a155 = List::cons(Str::lit(" * "), List::cons(f14(v2), List::cons(Str::lit(")"), List::<Str>::nil())));
                        append_list(a154, a155)
                    };
                    let a157 = Str::lit("");
                    join(a156, a157)
                }
            }
        }
    }
}

pub fn f15(v0: List<Adt0>) -> R<List<Str>> {
    let m158 = v0;
    match m158.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f5(v1)?, f15(v2)?))
        }
    }
}

pub fn f16(v0: Adt0) -> List<Str> {
    let m159 = v0;
    match m159 {
        Adt0::C0 => {
            List::<Str>::nil()
        }
        Adt0::C1 => {
            List::<Str>::nil()
        }
        Adt0::C2(_) => {
            List::<Str>::nil()
        }
        Adt0::C3(_) => {
            List::<Str>::nil()
        }
        Adt0::C4(_) => {
            List::<Str>::nil()
        }
        Adt0::C5(_) => {
            List::<Str>::nil()
        }
        Adt0::C6 => {
            List::<Str>::nil()
        }
        Adt0::C7 => {
            List::<Str>::nil()
        }
        Adt0::C8(_) => {
            List::<Str>::nil()
        }
        Adt0::C9 => {
            List::<Str>::nil()
        }
        Adt0::C10 => {
            List::<Str>::nil()
        }
        Adt0::C11 => {
            List::<Str>::nil()
        }
        Adt0::C12 => {
            List::<Str>::nil()
        }
        Adt0::C13 => {
            List::<Str>::nil()
        }
        Adt0::C14(_) => {
            List::<Str>::nil()
        }
        Adt0::C15(r160) => {
            let v7 = (*r160).clone();
            f16(v7)
        }
        Adt0::C16(r161, r162) => {
            let v8 = (*r161).clone();
            let v9 = (*r162).clone();
            let v10: List<Str> = f16(v8);
            let v11: List<Str> = f34(f16(v9), v10);
            v11
        }
        Adt0::C17(r163) => {
            let v12 = (*r163).clone();
            f16(v12)
        }
        Adt0::C18(v13) => {
            let v14: List<Str> = List::<Str>::nil();
            let v15: List<Str> = f35(v13, v14);
            v15
        }
        Adt0::C19(v16) => {
            let v17: List<Str> = List::<Str>::nil();
            let v18: List<Str> = f36(v16, v17);
            v18
        }
        Adt0::C20(r164, r165, _) => {
            let v19 = (*r164).clone();
            let v20 = (*r165).clone();
            let v22: List<Str> = f16(v19);
            let v23: List<Str> = f37(f16(v20), v22);
            v23
        }
        Adt0::C21(r166, _) => {
            let v24 = (*r166).clone();
            f16(v24)
        }
        Adt0::C22(v26, r167) => {
            let v27 = (*r167).clone();
            let v28: List<Str> = f16(v27);
            let v29: List<Str> = f38(v26, v28);
            v29
        }
        Adt0::C23(v30) => {
            f39(List::cons(v30, List::<Str>::nil()), List::<Str>::nil())
        }
    }
}

pub fn f17(v0: Adt0) -> R<Str> {
    let m168 = v0;
    match m168 {
        Adt0::C0 => {
            Ok(Str::lit("Unit"))
        }
        Adt0::C1 => {
            Ok(Str::lit("Bool"))
        }
        Adt0::C2(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt0::C3(_) => {
            Ok(Str::lit("Int"))
        }
        Adt0::C4(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt0::C5(_) => {
            Ok(f40())
        }
        Adt0::C6 => {
            Ok(f40())
        }
        Adt0::C7 => {
            let a171 = {
                let a169 = List::cons(Str::lit("Pair"), List::<Str>::nil());
                let a170 = List::cons(f40(), List::cons(f40(), List::<Str>::nil()));
                append_list(a169, a170)
            };
            let a172 = Str::lit("");
            Ok(join(a171, a172))
        }
        Adt0::C8(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt0::C9 => {
            Ok(Str::lit("String"))
        }
        Adt0::C10 => {
            Ok(Str::lit("String"))
        }
        Adt0::C11 => {
            Ok(Str::lit("Nat"))
        }
        Adt0::C12 => {
            Ok(Str::lit("ParseIntError"))
        }
        Adt0::C13 => {
            Ok(Str::lit("FilePath"))
        }
        Adt0::C14(v6) => {
            if f41(v6.clone(), Str::lit("::"))? {
                let a173 = List::cons(Str::lit("__Qualified"), List::cons(f42(f43(v6)?), List::<Str>::nil()));
                let a174 = Str::lit("");
                Ok(join(a173, a174))
            } else {
                Ok(v6)
            }
        }
        Adt0::C15(r215) => {
            let v7 = (*r215).clone();
            let a175 = List::cons(Str::lit("Option"), List::cons(f17(v7)?, List::<Str>::nil()));
            let a176 = Str::lit("");
            Ok(join(a175, a176))
        }
        Adt0::C16(r216, r217) => {
            let v8 = (*r216).clone();
            let v9 = (*r217).clone();
            let a179 = {
                let a177 = List::cons(Str::lit("Result"), List::<Str>::nil());
                let a178 = List::cons(f17(v8)?, List::cons(f17(v9)?, List::<Str>::nil()));
                append_list(a177, a178)
            };
            let a180 = Str::lit("");
            Ok(join(a179, a180))
        }
        Adt0::C17(r218) => {
            let v10 = (*r218).clone();
            let a181 = List::cons(Str::lit("List"), List::cons(f17(v10)?, List::<Str>::nil()));
            let a182 = Str::lit("");
            Ok(join(a181, a182))
        }
        Adt0::C18(v11) => {
            let a185 = List::cons(Str::lit("Tuple"), List::cons({
                let a183 = f44(v11)?;
                let a184 = Str::lit("");
                join(a183, a184)
            }, List::<Str>::nil()));
            let a186 = Str::lit("");
            Ok(join(a185, a186))
        }
        Adt0::C19(v12) => {
            let a189 = List::cons(Str::lit("Pair"), List::cons({
                let a187 = f45(v12)?;
                let a188 = Str::lit("");
                join(a187, a188)
            }, List::<Str>::nil()));
            let a190 = Str::lit("");
            Ok(join(a189, a190))
        }
        Adt0::C20(r219, r220, _) => {
            let v13 = (*r219).clone();
            let v14 = (*r220).clone();
            let a194 = {
                let a192 = {
                    let a191 = f16(v13.clone());
                    length_list(a191)
                };
                let a193 = 0u64;
                nat_eq(a192, a193)
            };
            if if bool_not(a194) {
                true
            } else {
                let a198 = {
                    let a196 = {
                        let a195 = f16(v14.clone());
                        length_list(a195)
                    };
                    let a197 = 0u64;
                    nat_eq(a196, a197)
                };
                bool_not(a198)
            } {
                let a201 = {
                    let a199 = List::cons(Str::lit("ListPair"), List::<Str>::nil());
                    let a200 = List::cons(f17(v13)?, List::cons(f17(v14)?, List::<Str>::nil()));
                    append_list(a199, a200)
                };
                let a202 = Str::lit("");
                Ok(join(a201, a202))
            } else {
                let a205 = {
                    let a203 = List::cons(Str::lit("ListTuple"), List::<Str>::nil());
                    let a204 = List::cons(f17(v13)?, List::cons(f17(v14)?, List::<Str>::nil()));
                    append_list(a203, a204)
                };
                let a206 = Str::lit("");
                Ok(join(a205, a206))
            }
        }
        Adt0::C21(r221, _) => {
            let v16 = (*r221).clone();
            let a207 = List::cons(Str::lit("List"), List::cons(f17(v16)?, List::<Str>::nil()));
            let a208 = Str::lit("");
            Ok(join(a207, a208))
        }
        Adt0::C22(v18, r222) => {
            let v19 = (*r222).clone();
            let a213 = {
                let a211 = List::cons(Str::lit("Fn"), List::cons({
                    let a209 = f46(v18)?;
                    let a210 = Str::lit("");
                    join(a209, a210)
                }, List::<Str>::nil()));
                let a212 = List::cons(Str::lit("To"), List::cons(f17(v19)?, List::<Str>::nil()));
                append_list(a211, a212)
            };
            let a214 = Str::lit("");
            Ok(join(a213, a214))
        }
        Adt0::C23(v20) => {
            Ok(v20)
        }
    }
}

pub fn f18(v0: List<Adt0>) -> R<List<Str>> {
    let m223 = v0;
    match m223.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f5(v1)?, f18(v2)?))
        }
    }
}

pub fn f19(v0: List<Str>, v1: Str) -> List<Str> {
    let m224 = v0;
    match m224.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a225 = v1.clone();
            let a226 = v2.clone();
            if equal(a225, a226) {
                List::cons(v2, v3)
            } else {
                let m229 = {
                    let a227 = v1.clone();
                    let a228 = v2.clone();
                    compare(a227, a228)
                };
                if match m229 {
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
                    List::cons(v2, f19(v3, v1))
                }
            }
        }
    }
}

pub fn f20(v0: List<Str>, v1: Str) -> List<Str> {
    let m230 = v0;
    match m230.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a231 = v1.clone();
            let a232 = v2.clone();
            if equal(a231, a232) {
                List::cons(v2, v3)
            } else {
                let m235 = {
                    let a233 = v1.clone();
                    let a234 = v2.clone();
                    compare(a233, a234)
                };
                if match m235 {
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
                    List::cons(v2, f20(v3, v1))
                }
            }
        }
    }
}

pub fn f21(p240: List<u64>, p241: u64) -> u64 {
    let m239 = (p240, p241);
    {
        let mut m239 = m239;
        loop {
            let step = {
                let (v0, v1) = m239;
                let m236 = v0;
                match m236.uncons() {
                    None => {
                        Err::<(List<u64>, u64), u64>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<u64>, u64), u64>((v3, {
                            let a237 = v1;
                            let a238 = v2;
                            if nat_le(a237, a238) {
                                v2
                            } else {
                                v1
                            }
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m239 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f22(v0: List<Str>) -> R<List<u64>> {
    let m242 = v0;
    match m242.uncons() {
        None => {
            Ok(List::<u64>::nil())
        }
        Some((v1, v2)) => {
            let m243 = f47(v1)?;
            match m243 {
                None => {
                    f22(v2)
                }
                Some(v3) => {
                    Ok(List::cons(v3, f22(v2)?))
                }
            }
        }
    }
}

pub fn f23(v0: List<Str>, v1: Str) -> List<Str> {
    let m244 = v0;
    match m244.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            let m245 = f48(v2, v1.clone());
            match m245 {
                None => {
                    f23(v3, v1)
                }
                Some(v4) => {
                    List::cons(v4, f23(v3, v1))
                }
            }
        }
    }
}

pub fn f24(p249: List<Str>, v1: List<Str>) -> Option<Str> {
    let m248 = p249;
    {
        let mut m248 = m248;
        loop {
            let step = {
                let v0 = m248;
                let m246 = v0;
                match m246.uncons() {
                    None => {
                        Err::<List<Str>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a247 = f49(v1.clone(), v2.clone());
                        if bool_not(a247) {
                            Err::<List<Str>, Option<Str>>(Some(v2))
                        } else {
                            Ok::<List<Str>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m248 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f25(v0: List<u64>, v1: Str) -> R<List<Str>> {
    let m250 = v0;
    match m250.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons({
                let a251 = List::cons(v1.clone(), List::cons(f27(v2)?, List::<Str>::nil()));
                let a252 = Str::lit("");
                join(a251, a252)
            }, f25(v3, v1)?))
        }
    }
}

pub fn f26(v0: u64, v1: u64) -> R<List<u64>> {
    let m253 = v1;
    if m253 == 0 {
        Ok(List::<u64>::nil())
    } else {
        let v2 = m253 - 1;
        Ok(List::cons(v0, f26({
            let a254 = v0;
            let a255 = 1u64;
            nat_add(a254, a255)?
        }, v2)?))
    }
}

pub fn f27(v0: u64) -> R<Str> {
    Ok(f50({
        let a256 = v0;
        let a257 = 1u64;
        nat_add(a256, a257)?
    }, v0))
}

pub fn f28(v0: List<Str>, v1: Str) -> List<Str> {
    let m258 = v0;
    match m258.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f51(v2.clone(), v1.clone()) {
                List::cons(v2, f28(v3, v1))
            } else {
                f28(v3, v1)
            }
        }
    }
}

pub fn f29(v0: List<(Str, Adt0)>) -> List<Str> {
    let m259 = v0;
    match m259.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            let v3: Str = {
                let (h260, _) = v1;
                h260
            };
            let _: Adt0 = {
                let (_, h261) = v1;
                h261
            };
            List::cons(v3, f29(v2))
        }
    }
}

pub fn f30(v0: List<Adt32>) -> List<(Str, Adt0)> {
    let m262 = v0;
    match m262.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt32::C0(_, h263) => {
                    h263
                }
            }, f30(v2))
        }
    }
}

pub fn f31(v0: List<Adt17>) -> List<Str> {
    let m264 = v0;
    match m264.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt17::C0(h265, _, _, _) => {
                    h265
                }
            }, f31(v2))
        }
    }
}

pub fn f32(v0: List<Adt16>) -> List<Adt17> {
    let m266 = v0;
    match m266.uncons() {
        None => {
            List::<Adt17>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt16::C0(_, h267) => {
                    h267
                }
            }, f32(v2))
        }
    }
}

pub fn f33(p273: List<Adt78>, v1: Str) -> Option<Adt78> {
    let m272 = p273;
    {
        let mut m272 = m272;
        loop {
            let step = {
                let v0 = m272;
                let m268 = v0;
                match m268.uncons() {
                    None => {
                        Err::<List<Adt78>, Option<Adt78>>(None::<Adt78>)
                    }
                    Some((v2, v3)) => {
                        let a270 = match v2.clone() {
                            Adt78::C0(h269, _, _, _, _, _, _, _, _) => {
                                h269
                            }
                        };
                        let a271 = v1.clone();
                        if equal(a270, a271) {
                            Err::<List<Adt78>, Option<Adt78>>(Some(v2))
                        } else {
                            Ok::<List<Adt78>, Option<Adt78>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m272 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f34(p276: List<Str>, p277: List<Str>) -> List<Str> {
    let m275 = (p276, p277);
    {
        let mut m275 = m275;
        loop {
            let step = {
                let (v0, v1) = m275;
                let m274 = v0;
                match m274.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f52(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m275 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f35(p280: List<Adt0>, p281: List<Str>) -> List<Str> {
    let m279 = (p280, p281);
    {
        let mut m279 = m279;
        loop {
            let step = {
                let (v0, v1) = m279;
                let m278 = v0;
                match m278.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f53(f16(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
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

pub fn f36(p284: List<Adt0>, p285: List<Str>) -> List<Str> {
    let m283 = (p284, p285);
    {
        let mut m283 = m283;
        loop {
            let step = {
                let (v0, v1) = m283;
                let m282 = v0;
                match m282.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f54(f16(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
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

pub fn f37(p288: List<Str>, p289: List<Str>) -> List<Str> {
    let m287 = (p288, p289);
    {
        let mut m287 = m287;
        loop {
            let step = {
                let (v0, v1) = m287;
                let m286 = v0;
                match m286.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f55(v1, v2)))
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

pub fn f38(p292: List<Adt0>, p293: List<Str>) -> List<Str> {
    let m291 = (p292, p293);
    {
        let mut m291 = m291;
        loop {
            let step = {
                let (v0, v1) = m291;
                let m290 = v0;
                match m290.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f56(f16(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m291 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f39(p296: List<Str>, p297: List<Str>) -> List<Str> {
    let m295 = (p296, p297);
    {
        let mut m295 = m295;
        loop {
            let step = {
                let (v0, v1) = m295;
                let m294 = v0;
                match m294.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f57(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m295 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f40() -> Str {
    Str::lit("LexLeanInt")
}

pub fn f41(v0: Str, v1: Str) -> R<bool> {
    let m298 = f58(v0, v1)?;
    match m298 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f42(v0: List<u64>) -> Str {
    let m300 = {
        let a299 = f59(v0);
        utf8_decode(a299)
    };
    match m300 {
        None => {
            Str::lit("")
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f43(v0: Str) -> R<List<u64>> {
    let v1: Bytes = {
        let a301 = v0;
        utf8_encode(a301)
    };
    f60({
        let a302 = v1.clone();
        length_bytes(a302)
    }, v1, 0u64)
}

pub fn f44(v0: List<Adt0>) -> R<List<Str>> {
    let m303 = v0;
    match m303.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f17(v1)?, f44(v2)?))
        }
    }
}

pub fn f45(v0: List<Adt0>) -> R<List<Str>> {
    let m304 = v0;
    match m304.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f17(v1)?, f45(v2)?))
        }
    }
}

pub fn f46(v0: List<Adt0>) -> R<List<Str>> {
    let m305 = v0;
    match m305.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f17(v1)?, f46(v2)?))
        }
    }
}

pub fn f47(v0: Str) -> R<Option<u64>> {
    let m306 = f61(v0, 4294967295u64)?;
    match m306 {
        Ok(v1) => {
            Ok(Some(v1))
        }
        Err(_) => {
            Ok(None::<u64>)
        }
    }
}

pub fn f48(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a307 = v0;
        utf8_encode(a307)
    };
    let v3: Bytes = {
        let a308 = v1;
        utf8_encode(a308)
    };
    if f62(v2.clone(), 0u64, v3.clone()) {
        Some(f63(v2.clone(), {
            let a309 = v3;
            length_bytes(a309)
        }, {
            let a310 = v2;
            length_bytes(a310)
        }))
    } else {
        None::<Str>
    }
}

pub fn f49(p315: List<Str>, v1: Str) -> bool {
    let m314 = p315;
    {
        let mut m314 = m314;
        loop {
            let step = {
                let v0 = m314;
                let m311 = v0;
                match m311.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a312 = v2;
                        let a313 = v1.clone();
                        if equal(a312, a313) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m314 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f50(v0: u64, v1: u64) -> Str {
    let m316 = v0;
    if m316 == 0 {
        Str::lit("")
    } else {
        let v2 = m316 - 1;
        let a317 = v1;
        let a318 = 10u64;
        if nat_lt(a317, a318) {
            f64(v1)
        } else {
            let a325 = List::cons(f50(v2, {
                let a319 = v1;
                let a320 = 10u64;
                let a321 = 0u64;
                nat_quot(a319, a320, a321)
            }), List::cons(f64({
                let a322 = v1;
                let a323 = 10u64;
                let a324 = 0u64;
                nat_rem(a322, a323, a324)
            }), List::<Str>::nil()));
            let a326 = Str::lit("");
            join(a325, a326)
        }
    }
}

pub fn f51(v0: Str, v1: Str) -> bool {
    f62({
        let a327 = v0;
        utf8_encode(a327)
    }, 0u64, {
        let a328 = v1;
        utf8_encode(a328)
    })
}

pub fn f52(v0: List<Str>, v1: Str) -> List<Str> {
    let m329 = v0;
    match m329.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a330 = v1.clone();
            let a331 = v2.clone();
            if equal(a330, a331) {
                List::cons(v2, v3)
            } else {
                let m334 = {
                    let a332 = v1.clone();
                    let a333 = v2.clone();
                    compare(a332, a333)
                };
                if match m334 {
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
                    List::cons(v2, f52(v3, v1))
                }
            }
        }
    }
}

pub fn f53(p337: List<Str>, p338: List<Str>) -> List<Str> {
    let m336 = (p337, p338);
    {
        let mut m336 = m336;
        loop {
            let step = {
                let (v0, v1) = m336;
                let m335 = v0;
                match m335.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f65(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m336 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f54(p341: List<Str>, p342: List<Str>) -> List<Str> {
    let m340 = (p341, p342);
    {
        let mut m340 = m340;
        loop {
            let step = {
                let (v0, v1) = m340;
                let m339 = v0;
                match m339.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f66(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m340 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f55(v0: List<Str>, v1: Str) -> List<Str> {
    let m343 = v0;
    match m343.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a344 = v1.clone();
            let a345 = v2.clone();
            if equal(a344, a345) {
                List::cons(v2, v3)
            } else {
                let m348 = {
                    let a346 = v1.clone();
                    let a347 = v2.clone();
                    compare(a346, a347)
                };
                if match m348 {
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
                    List::cons(v2, f55(v3, v1))
                }
            }
        }
    }
}

pub fn f56(p351: List<Str>, p352: List<Str>) -> List<Str> {
    let m350 = (p351, p352);
    {
        let mut m350 = m350;
        loop {
            let step = {
                let (v0, v1) = m350;
                let m349 = v0;
                match m349.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f67(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m350 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f57(v0: List<Str>, v1: Str) -> List<Str> {
    let m353 = v0;
    match m353.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a354 = v1.clone();
            let a355 = v2.clone();
            if equal(a354, a355) {
                List::cons(v2, v3)
            } else {
                let m358 = {
                    let a356 = v1.clone();
                    let a357 = v2.clone();
                    compare(a356, a357)
                };
                if match m358 {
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
                    List::cons(v2, f57(v3, v1))
                }
            }
        }
    }
}

pub fn f58(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a359 = v0;
        utf8_encode(a359)
    };
    f68({
        let a361 = {
            let a360 = v2.clone();
            length_bytes(a360)
        };
        let a362 = 1u64;
        nat_add(a361, a362)?
    }, v2, {
        let a363 = v1;
        utf8_encode(a363)
    }, 0u64)
}

pub fn f59(v0: List<u64>) -> Bytes {
    let m364 = v0;
    match m364.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, v2)) => {
            let a373 = {
                let a371 = f69({
                    let a365 = v1;
                    let a366 = 16u64;
                    let a367 = 0u64;
                    nat_quot(a365, a366, a367)
                });
                let a372 = f69({
                    let a368 = v1;
                    let a369 = 16u64;
                    let a370 = 0u64;
                    nat_rem(a368, a369, a370)
                });
                append_bytes(a371, a372)
            };
            let a374 = f59(v2);
            append_bytes(a373, a374)
        }
    }
}

pub fn f60(v0: u64, v1: Bytes, v2: u64) -> R<List<u64>> {
    let m375 = v0;
    if m375 == 0 {
        Ok(List::<u64>::nil())
    } else {
        let v3 = m375 - 1;
        let m378 = {
            let a376 = v1.clone();
            let a377 = v2;
            index_bytes(a376, a377)
        };
        match m378 {
            None => {
                Ok(List::<u64>::nil())
            }
            Some(v4) => {
                Ok(List::cons({
                    let v5: u8 = v4;
                    let a423 = {
                        let a399 = {
                            let a387 = {
                                let a381 = {
                                    let a379 = v5;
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
                                    let a383 = v5;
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
                                    let a389 = v5;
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
                                    let a393 = v5;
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
                                    let a401 = v5;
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
                                    let a405 = v5;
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
                                    let a411 = v5;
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
                                    let a415 = v5;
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
                    nat_add(a423, a424)?
                }, f60(v3, v1, {
                    let a425 = v2;
                    let a426 = 1u64;
                    nat_add(a425, a426)?
                })?))
            }
        }
    }
}

pub fn f61(v0: Str, v1: u64) -> R<Result<u64, Adt83>> {
    let v2: Bytes = {
        let a427 = v0;
        utf8_encode(a427)
    };
    let v3: u64 = {
        let a428 = v2.clone();
        length_bytes(a428)
    };
    let a429 = v3;
    let a430 = 0u64;
    if nat_eq(a429, a430) {
        Ok(Err::<u64, Adt83>(Adt83::C0))
    } else {
        let a431 = f70(v2.clone(), 0u64)?;
        let a432 = 43u64;
        if nat_eq(a431, a432) {
            let a433 = v3;
            let a434 = 1u64;
            if nat_eq(a433, a434) {
                Ok(Err::<u64, Adt83>(Adt83::C1))
            } else {
                f71(v3, v2, 1u64, 0u64, v1)
            }
        } else {
            f71(v3, v2, 0u64, 0u64, v1)
        }
    }
}

pub fn f62(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m439 = {
        let a436 = v0;
        let a437 = v1;
        let a438 = {
            let a435 = v2.clone();
            length_bytes(a435)
        };
        slice_bytes(a436, a437, a438)
    };
    match m439 {
        None => {
            false
        }
        Some(v3) => {
            let a440 = v3;
            let a441 = v2;
            equal(a440, a441)
        }
    }
}

pub fn f63(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m447 = {
        let a444 = v0;
        let a445 = v1;
        let a446 = {
            let a442 = v2;
            let a443 = v1;
            nat_sub(a442, a443)
        };
        slice_bytes(a444, a445, a446)
    };
    match m447 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m449 = {
                let a448 = v3;
                utf8_decode(a448)
            };
            match m449 {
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

pub fn f64(v0: u64) -> Str {
    let a450 = v0;
    let a451 = 0u64;
    if nat_eq(a450, a451) {
        Str::lit("0")
    } else {
        let a452 = v0;
        let a453 = 1u64;
        if nat_eq(a452, a453) {
            Str::lit("1")
        } else {
            let a454 = v0;
            let a455 = 2u64;
            if nat_eq(a454, a455) {
                Str::lit("2")
            } else {
                let a456 = v0;
                let a457 = 3u64;
                if nat_eq(a456, a457) {
                    Str::lit("3")
                } else {
                    let a458 = v0;
                    let a459 = 4u64;
                    if nat_eq(a458, a459) {
                        Str::lit("4")
                    } else {
                        let a460 = v0;
                        let a461 = 5u64;
                        if nat_eq(a460, a461) {
                            Str::lit("5")
                        } else {
                            let a462 = v0;
                            let a463 = 6u64;
                            if nat_eq(a462, a463) {
                                Str::lit("6")
                            } else {
                                let a464 = v0;
                                let a465 = 7u64;
                                if nat_eq(a464, a465) {
                                    Str::lit("7")
                                } else {
                                    let a466 = v0;
                                    let a467 = 8u64;
                                    if nat_eq(a466, a467) {
                                        Str::lit("8")
                                    } else {
                                        Str::lit("9")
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

pub fn f65(v0: List<Str>, v1: Str) -> List<Str> {
    let m468 = v0;
    match m468.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a469 = v1.clone();
            let a470 = v2.clone();
            if equal(a469, a470) {
                List::cons(v2, v3)
            } else {
                let m473 = {
                    let a471 = v1.clone();
                    let a472 = v2.clone();
                    compare(a471, a472)
                };
                if match m473 {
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
                    List::cons(v2, f65(v3, v1))
                }
            }
        }
    }
}

pub fn f66(v0: List<Str>, v1: Str) -> List<Str> {
    let m474 = v0;
    match m474.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a475 = v1.clone();
            let a476 = v2.clone();
            if equal(a475, a476) {
                List::cons(v2, v3)
            } else {
                let m479 = {
                    let a477 = v1.clone();
                    let a478 = v2.clone();
                    compare(a477, a478)
                };
                if match m479 {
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
                    List::cons(v2, f66(v3, v1))
                }
            }
        }
    }
}

pub fn f67(v0: List<Str>, v1: Str) -> List<Str> {
    let m480 = v0;
    match m480.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a481 = v1.clone();
            let a482 = v2.clone();
            if equal(a481, a482) {
                List::cons(v2, v3)
            } else {
                let m485 = {
                    let a483 = v1.clone();
                    let a484 = v2.clone();
                    compare(a483, a484)
                };
                if match m485 {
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
                    List::cons(v2, f67(v3, v1))
                }
            }
        }
    }
}

pub fn f68(p496: u64, v1: Bytes, v2: Bytes, p497: u64) -> R<Option<u64>> {
    let m495 = (p496, p497);
    {
        let mut m495 = m495;
        loop {
            let step = {
                let (v0, v3) = m495;
                let m486 = v0;
                if m486 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m486 - 1;
                    let a491 = {
                        let a487 = v1.clone();
                        length_bytes(a487)
                    };
                    let a492 = {
                        let a489 = v3;
                        let a490 = {
                            let a488 = v2.clone();
                            length_bytes(a488)
                        };
                        nat_add(a489, a490)?
                    };
                    if nat_lt(a491, a492) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f62(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a493 = v3;
                                let a494 = 1u64;
                                nat_add(a493, a494)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m495 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f69(v0: u64) -> Bytes {
    let m501 = {
        let a498 = Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]);
        let a499 = v0;
        let a500 = 1u64;
        slice_bytes(a498, a499, a500)
    };
    match m501 {
        None => {
            Bytes::lit(&[])
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f70(v0: Bytes, v1: u64) -> R<u64> {
    let m504 = {
        let a502 = v0;
        let a503 = v1;
        index_bytes(a502, a503)
    };
    match m504 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a549 = {
                let a525 = {
                    let a513 = {
                        let a507 = {
                            let a505 = v3;
                            let a506 = 128u8;
                            fixed_u8::bit_and(a505, a506)
                        };
                        let a508 = 128u8;
                        if equal(a507, a508) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a514 = {
                        let a511 = {
                            let a509 = v3;
                            let a510 = 64u8;
                            fixed_u8::bit_and(a509, a510)
                        };
                        let a512 = 64u8;
                        if equal(a511, a512) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a513, a514)?
                };
                let a526 = {
                    let a523 = {
                        let a517 = {
                            let a515 = v3;
                            let a516 = 32u8;
                            fixed_u8::bit_and(a515, a516)
                        };
                        let a518 = 32u8;
                        if equal(a517, a518) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a524 = {
                        let a521 = {
                            let a519 = v3;
                            let a520 = 16u8;
                            fixed_u8::bit_and(a519, a520)
                        };
                        let a522 = 16u8;
                        if equal(a521, a522) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a523, a524)?
                };
                nat_add(a525, a526)?
            };
            let a550 = {
                let a547 = {
                    let a535 = {
                        let a529 = {
                            let a527 = v3;
                            let a528 = 8u8;
                            fixed_u8::bit_and(a527, a528)
                        };
                        let a530 = 8u8;
                        if equal(a529, a530) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a536 = {
                        let a533 = {
                            let a531 = v3;
                            let a532 = 4u8;
                            fixed_u8::bit_and(a531, a532)
                        };
                        let a534 = 4u8;
                        if equal(a533, a534) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a535, a536)?
                };
                let a548 = {
                    let a545 = {
                        let a539 = {
                            let a537 = v3;
                            let a538 = 2u8;
                            fixed_u8::bit_and(a537, a538)
                        };
                        let a540 = 2u8;
                        if equal(a539, a540) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a546 = {
                        let a543 = {
                            let a541 = v3;
                            let a542 = 1u8;
                            fixed_u8::bit_and(a541, a542)
                        };
                        let a544 = 1u8;
                        if equal(a543, a544) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a545, a546)?
                };
                nat_add(a547, a548)?
            };
            nat_add(a549, a550)
        }
    }
}

pub fn f71(p570: u64, v1: Bytes, p571: u64, p572: u64, v4: u64) -> R<Result<u64, Adt83>> {
    let m569 = (p570, (p571, p572));
    {
        let mut m569 = m569;
        loop {
            let step = {
                let (v0, (v2, v3)) = m569;
                let m551 = v0;
                if m551 == 0 {
                    Err::<(u64, (u64, u64)), R<Result<u64, Adt83>>>(Ok(Ok::<u64, Adt83>(v3)))
                } else {
                    let v5 = m551 - 1;
                    let a553 = {
                        let a552 = v1.clone();
                        length_bytes(a552)
                    };
                    let a554 = v2;
                    if nat_le(a553, a554) {
                        Err::<(u64, (u64, u64)), R<Result<u64, Adt83>>>(Ok(Ok::<u64, Adt83>(v3)))
                    } else {
                        let v6: u64 = f70(v1.clone(), v2)?;
                        let a555 = 48u64;
                        let a556 = v6;
                        if if nat_le(a555, a556) {
                            let a557 = v6;
                            let a558 = 57u64;
                            nat_le(a557, a558)
                        } else {
                            false
                        } {
                            let v7: u64 = {
                                let a563 = {
                                    let a559 = v3;
                                    let a560 = 10u64;
                                    nat_mul(a559, a560)?
                                };
                                let a564 = {
                                    let a561 = v6;
                                    let a562 = 48u64;
                                    nat_sub(a561, a562)
                                };
                                nat_add(a563, a564)?
                            };
                            let a565 = v4;
                            let a566 = v7;
                            if nat_lt(a565, a566) {
                                Err::<(u64, (u64, u64)), R<Result<u64, Adt83>>>(Ok(Err::<u64, Adt83>(Adt83::C2)))
                            } else {
                                Ok::<(u64, (u64, u64)), R<Result<u64, Adt83>>>((v5, ({
                                    let a567 = v2;
                                    let a568 = 1u64;
                                    nat_add(a567, a568)?
                                }, v7)))
                            }
                        } else {
                            Err::<(u64, (u64, u64)), R<Result<u64, Adt83>>>(Ok(Err::<u64, Adt83>(Adt83::C1)))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m569 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn run(p0: Adt0, p1: Adt0, p2: Str, p3: Adt2, p4: Adt21, p5: Adt77) -> R<Adt82> {
    f0(p0, p1, p2, p3, p4, p5)
}
