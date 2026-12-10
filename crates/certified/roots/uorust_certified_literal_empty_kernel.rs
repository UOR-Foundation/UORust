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
    C0(Str, List<Str>, List<Adt1>),
    C1(Str, List<Str>, List<Str>),
    C2(Str, List<Str>, List<Adt2>, Option<Str>),
    C3(Str, List<Str>, List<Adt1>, Str, Adt3, List<Str>, Option<Str>, Option<Adt2>, Option<Str>),
    C4(Str, List<Str>, List<Adt1>, Str, Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(Str, Str),
}

#[derive(Clone)]
pub enum Adt2 {
    C0(Str, List<Str>),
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
    C0,
    C1,
    C2(Option<u64>),
    C3(u64),
    C4(Adt6),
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
    C15(std::rc::Rc<Adt5>),
    C16(std::rc::Rc<Adt5>, std::rc::Rc<Adt5>),
    C17(std::rc::Rc<Adt5>),
    C18(List<Adt5>),
    C19(List<Adt5>),
    C20(std::rc::Rc<Adt5>, std::rc::Rc<Adt5>, bool),
    C21(std::rc::Rc<Adt5>, bool),
    C22(List<Adt5>, std::rc::Rc<Adt5>),
    C23(Str),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(u64, u64),
}

pub fn f0(v0: List<Adt0>, v1: Str, v2: Adt5) -> R<bool> {
    let m1 = v2;
    match m1 {
        Adt5::C0 => {
            Ok(false)
        }
        Adt5::C1 => {
            Ok(false)
        }
        Adt5::C2(_) => {
            Ok(false)
        }
        Adt5::C3(_) => {
            Ok(false)
        }
        Adt5::C4(_) => {
            Ok(false)
        }
        Adt5::C5(_) => {
            Ok(false)
        }
        Adt5::C6 => {
            Ok(false)
        }
        Adt5::C7 => {
            Ok(false)
        }
        Adt5::C8(_) => {
            Ok(false)
        }
        Adt5::C9 => {
            Ok(false)
        }
        Adt5::C10 => {
            Ok(false)
        }
        Adt5::C11 => {
            Ok(false)
        }
        Adt5::C12 => {
            Ok(false)
        }
        Adt5::C13 => {
            Ok(false)
        }
        Adt5::C14(_) => {
            Ok(false)
        }
        Adt5::C15(_) => {
            Ok(false)
        }
        Adt5::C16(_, _) => {
            Ok(false)
        }
        Adt5::C17(r50) => {
            let v12 = (*r50).clone();
            let v13: Str = f1(v12.clone())?;
            let v14: Str = {
                let a4 = {
                    let a2 = List::cons(Str::lit("(nil "), List::<Str>::nil());
                    let a3 = List::cons(v13, List::cons(Str::lit(")"), List::<Str>::nil()));
                    append_list(a2, a3)
                };
                let a5 = Str::lit("");
                join(a4, a5)
            };
            let v15: List<Adt0> = f2(v0, v1);
            let m8 = {
                let a6 = v15.clone();
                let a7 = 0u64;
                index_list(a6, a7)
            };
            match m8 {
                None => {
                    Ok(false)
                }
                Some(v16) => {
                    let m9 = v16;
                    match m9 {
                        Adt0::C0(_, _, _) => {
                            Ok(false)
                        }
                        Adt0::C1(_, _, _) => {
                            Ok(false)
                        }
                        Adt0::C2(_, _, _, _) => {
                            Ok(false)
                        }
                        Adt0::C3(_, _, v29, v30, v31, _, _, _, _) => {
                            let m10 = v31;
                            match m10 {
                                Adt3::C0(v36) => {
                                    if if if f3(v15) {
                                        let a12 = {
                                            let a11 = v29;
                                            length_list(a11)
                                        };
                                        let a13 = 0u64;
                                        nat_eq(a12, a13)
                                    } else {
                                        false
                                    } {
                                        let a14 = v30;
                                        let a15 = f1(Adt5::C17(std::rc::Rc::new(v12)))?;
                                        equal(a14, a15)
                                    } else {
                                        false
                                    } {
                                        let a16 = v36;
                                        let a17 = v14;
                                        Ok(equal(a16, a17))
                                    } else {
                                        Ok(false)
                                    }
                                }
                                Adt3::C1(_, _) => {
                                    Ok(false)
                                }
                                Adt3::C2(_, _, _) => {
                                    Ok(false)
                                }
                                Adt3::C3(_, _, _, _) => {
                                    Ok(false)
                                }
                            }
                        }
                        Adt0::C4(_, _, _, _, _, _) => {
                            Ok(false)
                        }
                    }
                }
            }
        }
        Adt5::C18(_) => {
            Ok(false)
        }
        Adt5::C19(_) => {
            Ok(false)
        }
        Adt5::C20(r51, r52, v56) => {
            let v54 = (*r51).clone();
            let v55 = (*r52).clone();
            let v57: Str = f1(f4(Adt5::C20(std::rc::Rc::new(v54.clone()), std::rc::Rc::new(v55.clone()), v56)))?;
            let v58: Str = {
                let a20 = {
                    let a18 = List::cons(Str::lit("(nil "), List::<Str>::nil());
                    let a19 = List::cons(v57, List::cons(Str::lit(")"), List::<Str>::nil()));
                    append_list(a18, a19)
                };
                let a21 = Str::lit("");
                join(a20, a21)
            };
            let v59: List<Adt0> = f5(v0, v1);
            let m24 = {
                let a22 = v59.clone();
                let a23 = 0u64;
                index_list(a22, a23)
            };
            match m24 {
                None => {
                    Ok(false)
                }
                Some(v60) => {
                    let m25 = v60;
                    match m25 {
                        Adt0::C0(_, _, _) => {
                            Ok(false)
                        }
                        Adt0::C1(_, _, _) => {
                            Ok(false)
                        }
                        Adt0::C2(_, _, _, _) => {
                            Ok(false)
                        }
                        Adt0::C3(_, _, v73, v74, v75, _, _, _, _) => {
                            let m26 = v75;
                            match m26 {
                                Adt3::C0(v80) => {
                                    if if if f6(v59) {
                                        let a28 = {
                                            let a27 = v73;
                                            length_list(a27)
                                        };
                                        let a29 = 0u64;
                                        nat_eq(a28, a29)
                                    } else {
                                        false
                                    } {
                                        let a30 = v74;
                                        let a31 = f1(Adt5::C20(std::rc::Rc::new(v54), std::rc::Rc::new(v55), v56))?;
                                        equal(a30, a31)
                                    } else {
                                        false
                                    } {
                                        let a32 = v80;
                                        let a33 = v58;
                                        Ok(equal(a32, a33))
                                    } else {
                                        Ok(false)
                                    }
                                }
                                Adt3::C1(_, _) => {
                                    Ok(false)
                                }
                                Adt3::C2(_, _, _) => {
                                    Ok(false)
                                }
                                Adt3::C3(_, _, _, _) => {
                                    Ok(false)
                                }
                            }
                        }
                        Adt0::C4(_, _, _, _, _, _) => {
                            Ok(false)
                        }
                    }
                }
            }
        }
        Adt5::C21(r53, v97) => {
            let v96 = (*r53).clone();
            let v98: Str = f1(v96.clone())?;
            let v99: Str = {
                let a36 = {
                    let a34 = List::cons(Str::lit("(nil "), List::<Str>::nil());
                    let a35 = List::cons(v98, List::cons(Str::lit(")"), List::<Str>::nil()));
                    append_list(a34, a35)
                };
                let a37 = Str::lit("");
                join(a36, a37)
            };
            let v100: List<Adt0> = f7(v0, v1);
            let m40 = {
                let a38 = v100.clone();
                let a39 = 0u64;
                index_list(a38, a39)
            };
            match m40 {
                None => {
                    Ok(false)
                }
                Some(v101) => {
                    let m41 = v101;
                    match m41 {
                        Adt0::C0(_, _, _) => {
                            Ok(false)
                        }
                        Adt0::C1(_, _, _) => {
                            Ok(false)
                        }
                        Adt0::C2(_, _, _, _) => {
                            Ok(false)
                        }
                        Adt0::C3(_, _, v114, v115, v116, _, _, _, _) => {
                            let m42 = v116;
                            match m42 {
                                Adt3::C0(v121) => {
                                    if if if f8(v100) {
                                        let a44 = {
                                            let a43 = v114;
                                            length_list(a43)
                                        };
                                        let a45 = 0u64;
                                        nat_eq(a44, a45)
                                    } else {
                                        false
                                    } {
                                        let a46 = v115;
                                        let a47 = f1(Adt5::C21(std::rc::Rc::new(v96), v97))?;
                                        equal(a46, a47)
                                    } else {
                                        false
                                    } {
                                        let a48 = v121;
                                        let a49 = v99;
                                        Ok(equal(a48, a49))
                                    } else {
                                        Ok(false)
                                    }
                                }
                                Adt3::C1(_, _) => {
                                    Ok(false)
                                }
                                Adt3::C2(_, _, _) => {
                                    Ok(false)
                                }
                                Adt3::C3(_, _, _, _) => {
                                    Ok(false)
                                }
                            }
                        }
                        Adt0::C4(_, _, _, _, _, _) => {
                            Ok(false)
                        }
                    }
                }
            }
        }
        Adt5::C22(_, _) => {
            Ok(false)
        }
        Adt5::C23(_) => {
            Ok(false)
        }
    }
}

pub fn f1(v0: Adt5) -> R<Str> {
    let m54 = v0;
    match m54 {
        Adt5::C0 => {
            Ok(Str::lit("Unit"))
        }
        Adt5::C1 => {
            Ok(Str::lit("Bool"))
        }
        Adt5::C2(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt5::C3(_) => {
            Ok(Str::lit("Int64"))
        }
        Adt5::C4(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt5::C5(_) => {
            Ok(Str::lit("Int"))
        }
        Adt5::C6 => {
            Ok(Str::lit("Int"))
        }
        Adt5::C7 => {
            Ok(Str::lit("(Int * Int)"))
        }
        Adt5::C8(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt5::C9 => {
            Ok(Str::lit("String"))
        }
        Adt5::C10 => {
            Ok(Str::lit("String"))
        }
        Adt5::C11 => {
            Ok(Str::lit("Nat"))
        }
        Adt5::C12 => {
            let a55 = List::cons(f9(), List::cons(Str::lit("::ParseIntError"), List::<Str>::nil()));
            let a56 = Str::lit("");
            Ok(join(a55, a56))
        }
        Adt5::C13 => {
            let a57 = List::cons(f9(), List::cons(Str::lit("::FilePath"), List::<Str>::nil()));
            let a58 = Str::lit("");
            Ok(join(a57, a58))
        }
        Adt5::C14(v6) => {
            Ok(v6)
        }
        Adt5::C15(r103) => {
            let v7 = (*r103).clone();
            let a61 = {
                let a59 = List::cons(Str::lit("(Option "), List::<Str>::nil());
                let a60 = List::cons(f1(v7)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a59, a60)
            };
            let a62 = Str::lit("");
            Ok(join(a61, a62))
        }
        Adt5::C16(r104, r105) => {
            let v8 = (*r104).clone();
            let v9 = (*r105).clone();
            let a65 = {
                let a63 = List::cons(Str::lit("(Result "), List::cons(f1(v8)?, List::<Str>::nil()));
                let a64 = List::cons(Str::lit(" "), List::cons(f1(v9)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a63, a64)
            };
            let a66 = Str::lit("");
            Ok(join(a65, a66))
        }
        Adt5::C17(r106) => {
            let v10 = (*r106).clone();
            let a69 = {
                let a67 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a68 = List::cons(f1(v10)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a67, a68)
            };
            let a70 = Str::lit("");
            Ok(join(a69, a70))
        }
        Adt5::C18(v11) => {
            let a73 = List::cons(Str::lit("Tuple"), List::cons({
                let a71 = f10(v11)?;
                let a72 = Str::lit("");
                join(a71, a72)
            }, List::<Str>::nil()));
            let a74 = Str::lit("");
            Ok(join(a73, a74))
        }
        Adt5::C19(v12) => {
            Ok(f11(f12(v12)?))
        }
        Adt5::C20(r107, r108, _) => {
            let v13 = (*r107).clone();
            let v14 = (*r108).clone();
            let a78 = {
                let a76 = {
                    let a75 = f13(v13.clone());
                    length_list(a75)
                };
                let a77 = 0u64;
                nat_eq(a76, a77)
            };
            if if bool_not(a78) {
                true
            } else {
                let a82 = {
                    let a80 = {
                        let a79 = f13(v14.clone());
                        length_list(a79)
                    };
                    let a81 = 0u64;
                    nat_eq(a80, a81)
                };
                bool_not(a82)
            } {
                let a85 = {
                    let a83 = List::cons(Str::lit("(List ("), List::cons(f1(v13)?, List::<Str>::nil()));
                    let a84 = List::cons(Str::lit(" * "), List::cons(f1(v14)?, List::cons(Str::lit("))"), List::<Str>::nil())));
                    append_list(a83, a84)
                };
                let a86 = Str::lit("");
                Ok(join(a85, a86))
            } else {
                let a89 = {
                    let a87 = List::cons(Str::lit("(List Tuple"), List::cons(f14(v13)?, List::<Str>::nil()));
                    let a88 = List::cons(f14(v14)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                    append_list(a87, a88)
                };
                let a90 = Str::lit("");
                Ok(join(a89, a90))
            }
        }
        Adt5::C21(r109, _) => {
            let v16 = (*r109).clone();
            let a93 = {
                let a91 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a92 = List::cons(f1(v16)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a91, a92)
            };
            let a94 = Str::lit("");
            Ok(join(a93, a94))
        }
        Adt5::C22(v18, r110) => {
            let v19 = (*r110).clone();
            let a99 = {
                let a97 = List::cons(Str::lit("(Fn ("), List::cons({
                    let a95 = f15(v18)?;
                    let a96 = Str::lit(" ");
                    join(a95, a96)
                }, List::<Str>::nil()));
                let a98 = List::cons(Str::lit(") "), List::cons(f1(v19)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a97, a98)
            };
            let a100 = Str::lit("");
            Ok(join(a99, a100))
        }
        Adt5::C23(v20) => {
            let a101 = List::cons(Str::lit("'"), List::cons(v20, List::<Str>::nil()));
            let a102 = Str::lit("");
            Ok(join(a101, a102))
        }
    }
}

pub fn f2(v0: List<Adt0>, v1: Str) -> List<Adt0> {
    let m111 = v0;
    match m111.uncons() {
        None => {
            List::<Adt0>::nil()
        }
        Some((v2, v3)) => {
            let a112 = f16(v2.clone());
            let a113 = v1.clone();
            if equal(a112, a113) {
                List::cons(v2, f2(v3, v1))
            } else {
                f2(v3, v1)
            }
        }
    }
}

pub fn f3(v0: List<Adt0>) -> bool {
    let m116 = {
        let a114 = v0;
        let a115 = 0u64;
        index_list(a114, a115)
    };
    match m116 {
        None => {
            true
        }
        Some(_) => {
            false
        }
    }
}

pub fn f4(v0: Adt5) -> Adt5 {
    let m117 = v0;
    match m117 {
        Adt5::C0 => {
            let v1: Adt5 = Adt5::C0;
            v1
        }
        Adt5::C1 => {
            let v2: Adt5 = Adt5::C1;
            v2
        }
        Adt5::C2(v3) => {
            let v4: Adt5 = Adt5::C2(v3);
            v4
        }
        Adt5::C3(v5) => {
            let v6: Adt5 = Adt5::C3(v5);
            v6
        }
        Adt5::C4(v7) => {
            let v8: Adt5 = Adt5::C4(v7);
            v8
        }
        Adt5::C5(v9) => {
            let v10: Adt5 = Adt5::C5(v9);
            v10
        }
        Adt5::C6 => {
            let v11: Adt5 = Adt5::C6;
            v11
        }
        Adt5::C7 => {
            let v12: Adt5 = Adt5::C7;
            v12
        }
        Adt5::C8(v13) => {
            let v14: Adt5 = Adt5::C8(v13);
            v14
        }
        Adt5::C9 => {
            let v15: Adt5 = Adt5::C9;
            v15
        }
        Adt5::C10 => {
            let v16: Adt5 = Adt5::C10;
            v16
        }
        Adt5::C11 => {
            let v17: Adt5 = Adt5::C11;
            v17
        }
        Adt5::C12 => {
            let v18: Adt5 = Adt5::C12;
            v18
        }
        Adt5::C13 => {
            let v19: Adt5 = Adt5::C13;
            v19
        }
        Adt5::C14(v20) => {
            let v21: Adt5 = Adt5::C14(v20);
            v21
        }
        Adt5::C15(r126) => {
            let v22 = (*r126).clone();
            let v23: Adt5 = Adt5::C15(std::rc::Rc::new(v22));
            v23
        }
        Adt5::C16(r127, r128) => {
            let v24 = (*r127).clone();
            let v25 = (*r128).clone();
            let v26: Adt5 = Adt5::C16(std::rc::Rc::new(v24), std::rc::Rc::new(v25));
            v26
        }
        Adt5::C17(r129) => {
            let v27 = (*r129).clone();
            let v28: Adt5 = Adt5::C17(std::rc::Rc::new(v27));
            v28
        }
        Adt5::C18(v29) => {
            let v30: Adt5 = Adt5::C18(v29);
            v30
        }
        Adt5::C19(v31) => {
            let v32: Adt5 = Adt5::C19(v31);
            v32
        }
        Adt5::C20(r130, r131, _) => {
            let v33 = (*r130).clone();
            let v34 = (*r131).clone();
            let v36: List<Adt5> = List::cons(v33.clone(), List::cons(v34.clone(), List::<Adt5>::nil()));
            let a121 = {
                let a119 = {
                    let a118 = f13(v33);
                    length_list(a118)
                };
                let a120 = 0u64;
                nat_eq(a119, a120)
            };
            if if bool_not(a121) {
                true
            } else {
                let a125 = {
                    let a123 = {
                        let a122 = f13(v34);
                        length_list(a122)
                    };
                    let a124 = 0u64;
                    nat_eq(a123, a124)
                };
                bool_not(a125)
            } {
                Adt5::C19(v36)
            } else {
                Adt5::C18(v36)
            }
        }
        Adt5::C21(r132, v38) => {
            let v37 = (*r132).clone();
            let v39: Adt5 = Adt5::C21(std::rc::Rc::new(v37), v38);
            v39
        }
        Adt5::C22(v40, r133) => {
            let v41 = (*r133).clone();
            let v42: Adt5 = Adt5::C22(v40, std::rc::Rc::new(v41));
            v42
        }
        Adt5::C23(v43) => {
            let v44: Adt5 = Adt5::C23(v43);
            v44
        }
    }
}

pub fn f5(v0: List<Adt0>, v1: Str) -> List<Adt0> {
    let m134 = v0;
    match m134.uncons() {
        None => {
            List::<Adt0>::nil()
        }
        Some((v2, v3)) => {
            let a135 = f16(v2.clone());
            let a136 = v1.clone();
            if equal(a135, a136) {
                List::cons(v2, f5(v3, v1))
            } else {
                f5(v3, v1)
            }
        }
    }
}

pub fn f6(v0: List<Adt0>) -> bool {
    let m139 = {
        let a137 = v0;
        let a138 = 0u64;
        index_list(a137, a138)
    };
    match m139 {
        None => {
            true
        }
        Some(_) => {
            false
        }
    }
}

pub fn f7(v0: List<Adt0>, v1: Str) -> List<Adt0> {
    let m140 = v0;
    match m140.uncons() {
        None => {
            List::<Adt0>::nil()
        }
        Some((v2, v3)) => {
            let a141 = f16(v2.clone());
            let a142 = v1.clone();
            if equal(a141, a142) {
                List::cons(v2, f7(v3, v1))
            } else {
                f7(v3, v1)
            }
        }
    }
}

pub fn f8(v0: List<Adt0>) -> bool {
    let m145 = {
        let a143 = v0;
        let a144 = 0u64;
        index_list(a143, a144)
    };
    match m145 {
        None => {
            true
        }
        Some(_) => {
            false
        }
    }
}

pub fn f9() -> Str {
    Str::lit("Prelude")
}

pub fn f10(v0: List<Adt5>) -> R<List<Str>> {
    let m146 = v0;
    match m146.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f14(v1)?, f10(v2)?))
        }
    }
}

pub fn f11(v0: List<Str>) -> Str {
    let m147 = v0;
    match m147.uncons() {
        None => {
            Str::lit("Unit")
        }
        Some((v1, v2)) => {
            let m148 = v2.clone();
            match m148.uncons() {
                None => {
                    v1
                }
                Some((_, _)) => {
                    let a151 = {
                        let a149 = List::cons(Str::lit("("), List::cons(v1, List::<Str>::nil()));
                        let a150 = List::cons(Str::lit(" * "), List::cons(f11(v2), List::cons(Str::lit(")"), List::<Str>::nil())));
                        append_list(a149, a150)
                    };
                    let a152 = Str::lit("");
                    join(a151, a152)
                }
            }
        }
    }
}

pub fn f12(v0: List<Adt5>) -> R<List<Str>> {
    let m153 = v0;
    match m153.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f1(v1)?, f12(v2)?))
        }
    }
}

pub fn f13(v0: Adt5) -> List<Str> {
    let m154 = v0;
    match m154 {
        Adt5::C0 => {
            List::<Str>::nil()
        }
        Adt5::C1 => {
            List::<Str>::nil()
        }
        Adt5::C2(_) => {
            List::<Str>::nil()
        }
        Adt5::C3(_) => {
            List::<Str>::nil()
        }
        Adt5::C4(_) => {
            List::<Str>::nil()
        }
        Adt5::C5(_) => {
            List::<Str>::nil()
        }
        Adt5::C6 => {
            List::<Str>::nil()
        }
        Adt5::C7 => {
            List::<Str>::nil()
        }
        Adt5::C8(_) => {
            List::<Str>::nil()
        }
        Adt5::C9 => {
            List::<Str>::nil()
        }
        Adt5::C10 => {
            List::<Str>::nil()
        }
        Adt5::C11 => {
            List::<Str>::nil()
        }
        Adt5::C12 => {
            List::<Str>::nil()
        }
        Adt5::C13 => {
            List::<Str>::nil()
        }
        Adt5::C14(_) => {
            List::<Str>::nil()
        }
        Adt5::C15(r155) => {
            let v7 = (*r155).clone();
            f13(v7)
        }
        Adt5::C16(r156, r157) => {
            let v8 = (*r156).clone();
            let v9 = (*r157).clone();
            let v10: List<Str> = f13(v8);
            let v11: List<Str> = f17(f13(v9), v10);
            v11
        }
        Adt5::C17(r158) => {
            let v12 = (*r158).clone();
            f13(v12)
        }
        Adt5::C18(v13) => {
            let v14: List<Str> = List::<Str>::nil();
            let v15: List<Str> = f18(v13, v14);
            v15
        }
        Adt5::C19(v16) => {
            let v17: List<Str> = List::<Str>::nil();
            let v18: List<Str> = f19(v16, v17);
            v18
        }
        Adt5::C20(r159, r160, _) => {
            let v19 = (*r159).clone();
            let v20 = (*r160).clone();
            let v22: List<Str> = f13(v19);
            let v23: List<Str> = f20(f13(v20), v22);
            v23
        }
        Adt5::C21(r161, _) => {
            let v24 = (*r161).clone();
            f13(v24)
        }
        Adt5::C22(v26, r162) => {
            let v27 = (*r162).clone();
            let v28: List<Str> = f13(v27);
            let v29: List<Str> = f21(v26, v28);
            v29
        }
        Adt5::C23(v30) => {
            f22(List::cons(v30, List::<Str>::nil()), List::<Str>::nil())
        }
    }
}

pub fn f14(v0: Adt5) -> R<Str> {
    let m163 = v0;
    match m163 {
        Adt5::C0 => {
            Ok(Str::lit("Unit"))
        }
        Adt5::C1 => {
            Ok(Str::lit("Bool"))
        }
        Adt5::C2(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt5::C3(_) => {
            Ok(Str::lit("Int"))
        }
        Adt5::C4(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt5::C5(_) => {
            Ok(f23())
        }
        Adt5::C6 => {
            Ok(f23())
        }
        Adt5::C7 => {
            let a166 = {
                let a164 = List::cons(Str::lit("Pair"), List::<Str>::nil());
                let a165 = List::cons(f23(), List::cons(f23(), List::<Str>::nil()));
                append_list(a164, a165)
            };
            let a167 = Str::lit("");
            Ok(join(a166, a167))
        }
        Adt5::C8(_) => {
            Ok(Str::lit("Nat"))
        }
        Adt5::C9 => {
            Ok(Str::lit("String"))
        }
        Adt5::C10 => {
            Ok(Str::lit("String"))
        }
        Adt5::C11 => {
            Ok(Str::lit("Nat"))
        }
        Adt5::C12 => {
            Ok(Str::lit("ParseIntError"))
        }
        Adt5::C13 => {
            Ok(Str::lit("FilePath"))
        }
        Adt5::C14(v6) => {
            if f24(v6.clone(), Str::lit("::"))? {
                let a168 = List::cons(Str::lit("__Qualified"), List::cons(f25(f26(v6)?), List::<Str>::nil()));
                let a169 = Str::lit("");
                Ok(join(a168, a169))
            } else {
                Ok(v6)
            }
        }
        Adt5::C15(r210) => {
            let v7 = (*r210).clone();
            let a170 = List::cons(Str::lit("Option"), List::cons(f14(v7)?, List::<Str>::nil()));
            let a171 = Str::lit("");
            Ok(join(a170, a171))
        }
        Adt5::C16(r211, r212) => {
            let v8 = (*r211).clone();
            let v9 = (*r212).clone();
            let a174 = {
                let a172 = List::cons(Str::lit("Result"), List::<Str>::nil());
                let a173 = List::cons(f14(v8)?, List::cons(f14(v9)?, List::<Str>::nil()));
                append_list(a172, a173)
            };
            let a175 = Str::lit("");
            Ok(join(a174, a175))
        }
        Adt5::C17(r213) => {
            let v10 = (*r213).clone();
            let a176 = List::cons(Str::lit("List"), List::cons(f14(v10)?, List::<Str>::nil()));
            let a177 = Str::lit("");
            Ok(join(a176, a177))
        }
        Adt5::C18(v11) => {
            let a180 = List::cons(Str::lit("Tuple"), List::cons({
                let a178 = f27(v11)?;
                let a179 = Str::lit("");
                join(a178, a179)
            }, List::<Str>::nil()));
            let a181 = Str::lit("");
            Ok(join(a180, a181))
        }
        Adt5::C19(v12) => {
            let a184 = List::cons(Str::lit("Pair"), List::cons({
                let a182 = f28(v12)?;
                let a183 = Str::lit("");
                join(a182, a183)
            }, List::<Str>::nil()));
            let a185 = Str::lit("");
            Ok(join(a184, a185))
        }
        Adt5::C20(r214, r215, _) => {
            let v13 = (*r214).clone();
            let v14 = (*r215).clone();
            let a189 = {
                let a187 = {
                    let a186 = f13(v13.clone());
                    length_list(a186)
                };
                let a188 = 0u64;
                nat_eq(a187, a188)
            };
            if if bool_not(a189) {
                true
            } else {
                let a193 = {
                    let a191 = {
                        let a190 = f13(v14.clone());
                        length_list(a190)
                    };
                    let a192 = 0u64;
                    nat_eq(a191, a192)
                };
                bool_not(a193)
            } {
                let a196 = {
                    let a194 = List::cons(Str::lit("ListPair"), List::<Str>::nil());
                    let a195 = List::cons(f14(v13)?, List::cons(f14(v14)?, List::<Str>::nil()));
                    append_list(a194, a195)
                };
                let a197 = Str::lit("");
                Ok(join(a196, a197))
            } else {
                let a200 = {
                    let a198 = List::cons(Str::lit("ListTuple"), List::<Str>::nil());
                    let a199 = List::cons(f14(v13)?, List::cons(f14(v14)?, List::<Str>::nil()));
                    append_list(a198, a199)
                };
                let a201 = Str::lit("");
                Ok(join(a200, a201))
            }
        }
        Adt5::C21(r216, _) => {
            let v16 = (*r216).clone();
            let a202 = List::cons(Str::lit("List"), List::cons(f14(v16)?, List::<Str>::nil()));
            let a203 = Str::lit("");
            Ok(join(a202, a203))
        }
        Adt5::C22(v18, r217) => {
            let v19 = (*r217).clone();
            let a208 = {
                let a206 = List::cons(Str::lit("Fn"), List::cons({
                    let a204 = f29(v18)?;
                    let a205 = Str::lit("");
                    join(a204, a205)
                }, List::<Str>::nil()));
                let a207 = List::cons(Str::lit("To"), List::cons(f14(v19)?, List::<Str>::nil()));
                append_list(a206, a207)
            };
            let a209 = Str::lit("");
            Ok(join(a208, a209))
        }
        Adt5::C23(v20) => {
            Ok(v20)
        }
    }
}

pub fn f15(v0: List<Adt5>) -> R<List<Str>> {
    let m218 = v0;
    match m218.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f1(v1)?, f15(v2)?))
        }
    }
}

pub fn f16(v0: Adt0) -> Str {
    let m219 = v0;
    match m219 {
        Adt0::C0(v1, _, _) => {
            v1
        }
        Adt0::C1(v4, _, _) => {
            v4
        }
        Adt0::C2(v7, _, _, _) => {
            v7
        }
        Adt0::C3(v11, _, _, _, _, _, _, _, _) => {
            v11
        }
        Adt0::C4(v20, _, _, _, _, _) => {
            v20
        }
    }
}

pub fn f17(p222: List<Str>, p223: List<Str>) -> List<Str> {
    let m221 = (p222, p223);
    {
        let mut m221 = m221;
        loop {
            let step = {
                let (v0, v1) = m221;
                let m220 = v0;
                match m220.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f30(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m221 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f18(p226: List<Adt5>, p227: List<Str>) -> List<Str> {
    let m225 = (p226, p227);
    {
        let mut m225 = m225;
        loop {
            let step = {
                let (v0, v1) = m225;
                let m224 = v0;
                match m224.uncons() {
                    None => {
                        Err::<(List<Adt5>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f31(f13(v2), v1);
                        Ok::<(List<Adt5>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m225 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f19(p230: List<Adt5>, p231: List<Str>) -> List<Str> {
    let m229 = (p230, p231);
    {
        let mut m229 = m229;
        loop {
            let step = {
                let (v0, v1) = m229;
                let m228 = v0;
                match m228.uncons() {
                    None => {
                        Err::<(List<Adt5>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f32(f13(v2), v1);
                        Ok::<(List<Adt5>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m229 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f20(p234: List<Str>, p235: List<Str>) -> List<Str> {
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
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f33(v1, v2)))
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

pub fn f21(p238: List<Adt5>, p239: List<Str>) -> List<Str> {
    let m237 = (p238, p239);
    {
        let mut m237 = m237;
        loop {
            let step = {
                let (v0, v1) = m237;
                let m236 = v0;
                match m236.uncons() {
                    None => {
                        Err::<(List<Adt5>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f34(f13(v2), v1);
                        Ok::<(List<Adt5>, List<Str>), List<Str>>((v3, v4))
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

pub fn f22(p242: List<Str>, p243: List<Str>) -> List<Str> {
    let m241 = (p242, p243);
    {
        let mut m241 = m241;
        loop {
            let step = {
                let (v0, v1) = m241;
                let m240 = v0;
                match m240.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f35(v1, v2)))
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

pub fn f23() -> Str {
    Str::lit("LexLeanInt")
}

pub fn f24(v0: Str, v1: Str) -> R<bool> {
    let m244 = f36(v0, v1)?;
    match m244 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f25(v0: List<u64>) -> Str {
    let m246 = {
        let a245 = f37(v0);
        utf8_decode(a245)
    };
    match m246 {
        None => {
            Str::lit("")
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f26(v0: Str) -> R<List<u64>> {
    let v1: Bytes = {
        let a247 = v0;
        utf8_encode(a247)
    };
    f38({
        let a248 = v1.clone();
        length_bytes(a248)
    }, v1, 0u64)
}

pub fn f27(v0: List<Adt5>) -> R<List<Str>> {
    let m249 = v0;
    match m249.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f14(v1)?, f27(v2)?))
        }
    }
}

pub fn f28(v0: List<Adt5>) -> R<List<Str>> {
    let m250 = v0;
    match m250.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f14(v1)?, f28(v2)?))
        }
    }
}

pub fn f29(v0: List<Adt5>) -> R<List<Str>> {
    let m251 = v0;
    match m251.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f14(v1)?, f29(v2)?))
        }
    }
}

pub fn f30(v0: List<Str>, v1: Str) -> List<Str> {
    let m252 = v0;
    match m252.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a253 = v1.clone();
            let a254 = v2.clone();
            if equal(a253, a254) {
                List::cons(v2, v3)
            } else {
                let m257 = {
                    let a255 = v1.clone();
                    let a256 = v2.clone();
                    compare(a255, a256)
                };
                if match m257 {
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
                    List::cons(v2, f30(v3, v1))
                }
            }
        }
    }
}

pub fn f31(p260: List<Str>, p261: List<Str>) -> List<Str> {
    let m259 = (p260, p261);
    {
        let mut m259 = m259;
        loop {
            let step = {
                let (v0, v1) = m259;
                let m258 = v0;
                match m258.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f39(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m259 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f32(p264: List<Str>, p265: List<Str>) -> List<Str> {
    let m263 = (p264, p265);
    {
        let mut m263 = m263;
        loop {
            let step = {
                let (v0, v1) = m263;
                let m262 = v0;
                match m262.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f40(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m263 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f33(v0: List<Str>, v1: Str) -> List<Str> {
    let m266 = v0;
    match m266.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a267 = v1.clone();
            let a268 = v2.clone();
            if equal(a267, a268) {
                List::cons(v2, v3)
            } else {
                let m271 = {
                    let a269 = v1.clone();
                    let a270 = v2.clone();
                    compare(a269, a270)
                };
                if match m271 {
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

pub fn f34(p274: List<Str>, p275: List<Str>) -> List<Str> {
    let m273 = (p274, p275);
    {
        let mut m273 = m273;
        loop {
            let step = {
                let (v0, v1) = m273;
                let m272 = v0;
                match m272.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f41(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m273 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f35(v0: List<Str>, v1: Str) -> List<Str> {
    let m276 = v0;
    match m276.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a277 = v1.clone();
            let a278 = v2.clone();
            if equal(a277, a278) {
                List::cons(v2, v3)
            } else {
                let m281 = {
                    let a279 = v1.clone();
                    let a280 = v2.clone();
                    compare(a279, a280)
                };
                if match m281 {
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

pub fn f36(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a282 = v0;
        utf8_encode(a282)
    };
    f42({
        let a284 = {
            let a283 = v2.clone();
            length_bytes(a283)
        };
        let a285 = 1u64;
        nat_add(a284, a285)?
    }, v2, {
        let a286 = v1;
        utf8_encode(a286)
    }, 0u64)
}

pub fn f37(v0: List<u64>) -> Bytes {
    let m287 = v0;
    match m287.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, v2)) => {
            let a296 = {
                let a294 = f43({
                    let a288 = v1;
                    let a289 = 16u64;
                    let a290 = 0u64;
                    nat_quot(a288, a289, a290)
                });
                let a295 = f43({
                    let a291 = v1;
                    let a292 = 16u64;
                    let a293 = 0u64;
                    nat_rem(a291, a292, a293)
                });
                append_bytes(a294, a295)
            };
            let a297 = f37(v2);
            append_bytes(a296, a297)
        }
    }
}

pub fn f38(v0: u64, v1: Bytes, v2: u64) -> R<List<u64>> {
    let m298 = v0;
    if m298 == 0 {
        Ok(List::<u64>::nil())
    } else {
        let v3 = m298 - 1;
        let m301 = {
            let a299 = v1.clone();
            let a300 = v2;
            index_bytes(a299, a300)
        };
        match m301 {
            None => {
                Ok(List::<u64>::nil())
            }
            Some(v4) => {
                Ok(List::cons({
                    let v5: u8 = v4;
                    let a346 = {
                        let a322 = {
                            let a310 = {
                                let a304 = {
                                    let a302 = v5;
                                    let a303 = 128u8;
                                    fixed_u8::bit_and(a302, a303)
                                };
                                let a305 = 128u8;
                                if equal(a304, a305) {
                                    128u64
                                } else {
                                    0u64
                                }
                            };
                            let a311 = {
                                let a308 = {
                                    let a306 = v5;
                                    let a307 = 64u8;
                                    fixed_u8::bit_and(a306, a307)
                                };
                                let a309 = 64u8;
                                if equal(a308, a309) {
                                    64u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a310, a311)?
                        };
                        let a323 = {
                            let a320 = {
                                let a314 = {
                                    let a312 = v5;
                                    let a313 = 32u8;
                                    fixed_u8::bit_and(a312, a313)
                                };
                                let a315 = 32u8;
                                if equal(a314, a315) {
                                    32u64
                                } else {
                                    0u64
                                }
                            };
                            let a321 = {
                                let a318 = {
                                    let a316 = v5;
                                    let a317 = 16u8;
                                    fixed_u8::bit_and(a316, a317)
                                };
                                let a319 = 16u8;
                                if equal(a318, a319) {
                                    16u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a320, a321)?
                        };
                        nat_add(a322, a323)?
                    };
                    let a347 = {
                        let a344 = {
                            let a332 = {
                                let a326 = {
                                    let a324 = v5;
                                    let a325 = 8u8;
                                    fixed_u8::bit_and(a324, a325)
                                };
                                let a327 = 8u8;
                                if equal(a326, a327) {
                                    8u64
                                } else {
                                    0u64
                                }
                            };
                            let a333 = {
                                let a330 = {
                                    let a328 = v5;
                                    let a329 = 4u8;
                                    fixed_u8::bit_and(a328, a329)
                                };
                                let a331 = 4u8;
                                if equal(a330, a331) {
                                    4u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a332, a333)?
                        };
                        let a345 = {
                            let a342 = {
                                let a336 = {
                                    let a334 = v5;
                                    let a335 = 2u8;
                                    fixed_u8::bit_and(a334, a335)
                                };
                                let a337 = 2u8;
                                if equal(a336, a337) {
                                    2u64
                                } else {
                                    0u64
                                }
                            };
                            let a343 = {
                                let a340 = {
                                    let a338 = v5;
                                    let a339 = 1u8;
                                    fixed_u8::bit_and(a338, a339)
                                };
                                let a341 = 1u8;
                                if equal(a340, a341) {
                                    1u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a342, a343)?
                        };
                        nat_add(a344, a345)?
                    };
                    nat_add(a346, a347)?
                }, f38(v3, v1, {
                    let a348 = v2;
                    let a349 = 1u64;
                    nat_add(a348, a349)?
                })?))
            }
        }
    }
}

pub fn f39(v0: List<Str>, v1: Str) -> List<Str> {
    let m350 = v0;
    match m350.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a351 = v1.clone();
            let a352 = v2.clone();
            if equal(a351, a352) {
                List::cons(v2, v3)
            } else {
                let m355 = {
                    let a353 = v1.clone();
                    let a354 = v2.clone();
                    compare(a353, a354)
                };
                if match m355 {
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
                    List::cons(v2, f39(v3, v1))
                }
            }
        }
    }
}

pub fn f40(v0: List<Str>, v1: Str) -> List<Str> {
    let m356 = v0;
    match m356.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a357 = v1.clone();
            let a358 = v2.clone();
            if equal(a357, a358) {
                List::cons(v2, v3)
            } else {
                let m361 = {
                    let a359 = v1.clone();
                    let a360 = v2.clone();
                    compare(a359, a360)
                };
                if match m361 {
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

pub fn f41(v0: List<Str>, v1: Str) -> List<Str> {
    let m362 = v0;
    match m362.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a363 = v1.clone();
            let a364 = v2.clone();
            if equal(a363, a364) {
                List::cons(v2, v3)
            } else {
                let m367 = {
                    let a365 = v1.clone();
                    let a366 = v2.clone();
                    compare(a365, a366)
                };
                if match m367 {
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
                    List::cons(v2, f41(v3, v1))
                }
            }
        }
    }
}

pub fn f42(p378: u64, v1: Bytes, v2: Bytes, p379: u64) -> R<Option<u64>> {
    let m377 = (p378, p379);
    {
        let mut m377 = m377;
        loop {
            let step = {
                let (v0, v3) = m377;
                let m368 = v0;
                if m368 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m368 - 1;
                    let a373 = {
                        let a369 = v1.clone();
                        length_bytes(a369)
                    };
                    let a374 = {
                        let a371 = v3;
                        let a372 = {
                            let a370 = v2.clone();
                            length_bytes(a370)
                        };
                        nat_add(a371, a372)?
                    };
                    if nat_lt(a373, a374) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f44(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a375 = v3;
                                let a376 = 1u64;
                                nat_add(a375, a376)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m377 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f43(v0: u64) -> Bytes {
    let m383 = {
        let a380 = Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]);
        let a381 = v0;
        let a382 = 1u64;
        slice_bytes(a380, a381, a382)
    };
    match m383 {
        None => {
            Bytes::lit(&[])
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f44(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m388 = {
        let a385 = v0;
        let a386 = v1;
        let a387 = {
            let a384 = v2.clone();
            length_bytes(a384)
        };
        slice_bytes(a385, a386, a387)
    };
    match m388 {
        None => {
            false
        }
        Some(v3) => {
            let a389 = v3;
            let a390 = v2;
            equal(a389, a390)
        }
    }
}

pub fn run(p0: List<Adt0>, p1: Str, p2: Adt5) -> R<bool> {
    f0(p0, p1, p2)
}
