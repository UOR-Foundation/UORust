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
    C0(Str),
    C1(Str),
    C2,
    C3(Str),
    C4(Str, List<Adt20>),
    C5(Str),
    C6(Str),
    C7(Str),
    C8(Str),
    C9(Str),
    C10(Adt83),
}

#[derive(Clone)]
pub enum Adt83 {
    C0(Str, Str),
    C1(Str),
    C2(Str),
    C3,
    C4(Str),
    C5(Str, Str),
    C6(Str, List<Adt84>),
}

#[derive(Clone)]
pub enum Adt84 {
    C0(Str, Adt85),
}

#[derive(Clone)]
pub enum Adt85 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Adt86 {
    C0(Str, Adt77),
}

#[derive(Clone)]
pub enum Adt87 {
    C0,
    C1,
    C2,
    C3,
}

pub fn f0(v0: Adt0, v1: Str, v2: Adt2, v3: Adt21, v4: Adt77) -> R<Result<((Adt79, Adt0), Adt77), Adt82>> {
    let v5: Adt86 = f1(v3.clone(), v2.clone(), v4, Str::lit("value"))?;
    let v6: Str = match v5.clone() {
        Adt86::C0(h1, _) => {
            h1
        }
    };
    let v7: Adt77 = match v5 {
        Adt86::C0(_, h2) => {
            h2
        }
    };
    let v8: Adt86 = f1(v3, v2, v7, Str::lit("error"))?;
    let v9: Str = match v8.clone() {
        Adt86::C0(h3, _) => {
            h3
        }
    };
    let v10: Adt77 = match v8 {
        Adt86::C0(_, h4) => {
            h4
        }
    };
    Ok(Ok::<((Adt79, Adt0), Adt77), Adt82>(((Adt79::C1(v1, List::cons(Adt80::C0({
        let a5 = List::cons(Str::lit("Result.ok "), List::cons(v6.clone(), List::<Str>::nil()));
        let a6 = Str::lit("");
        join(a5, a6)
    }, Adt79::C0(f2(v0.clone(), v6)?)), List::cons(Adt80::C0({
        let a7 = List::cons(Str::lit("Result.error "), List::cons(v9, List::<Str>::nil()));
        let a8 = Str::lit("");
        join(a7, a8)
    }, Adt79::C0(f3(v0.clone())?)), List::<Adt80>::nil()))), f4(v0)), v10)))
}

pub fn f1(v0: Adt21, v1: Adt2, v2: Adt77, v3: Str) -> R<Adt86> {
    let v4: Str = f5(v3.clone(), f6(v0, v1, v2.clone(), v3, List::<Str>::nil()))?;
    let v5: List<Str> = match v2.clone() {
        Adt77::C0(_, _, h9, _, _, _, _) => {
            h9
        }
    };
    let v6: List<Str> = {
        let a10 = v5;
        let a11 = List::cons(v4.clone(), List::<Str>::nil());
        append_list(a10, a11)
    };
    Ok(Adt86::C0(v4, Adt77::C0(match v2.clone() {
        Adt77::C0(h12, _, _, _, _, _, _) => {
            h12
        }
    }, match v2.clone() {
        Adt77::C0(_, h13, _, _, _, _, _) => {
            h13
        }
    }, v6, match v2.clone() {
        Adt77::C0(_, _, _, h14, _, _, _) => {
            h14
        }
    }, match v2.clone() {
        Adt77::C0(_, _, _, _, h15, _, _) => {
            h15
        }
    }, match v2.clone() {
        Adt77::C0(_, _, _, _, _, h16, _) => {
            h16
        }
    }, match v2 {
        Adt77::C0(_, _, _, _, _, _, h17) => {
            h17
        }
    })))
}

pub fn f2(v0: Adt0, v1: Str) -> R<Str> {
    let a20 = {
        let a18 = List::cons(Str::lit("(ctor Option.some ["), List::cons(f7(v0)?, List::<Str>::nil()));
        let a19 = List::cons(Str::lit("] "), List::cons(v1, List::cons(Str::lit(")"), List::<Str>::nil())));
        append_list(a18, a19)
    };
    let a21 = Str::lit("");
    Ok(join(a20, a21))
}

pub fn f3(v0: Adt0) -> R<Str> {
    let a24 = {
        let a22 = List::cons(Str::lit("(ctor Option.none ["), List::<Str>::nil());
        let a23 = List::cons(f7(v0)?, List::cons(Str::lit("])"), List::<Str>::nil()));
        append_list(a22, a23)
    };
    let a25 = Str::lit("");
    Ok(join(a24, a25))
}

pub fn f4(v0: Adt0) -> Adt0 {
    Adt0::C15(std::rc::Rc::new(v0))
}

pub fn f5(v0: Str, v1: List<Str>) -> R<Str> {
    let v2: u64 = f8(f9(f10(v1.clone(), v0.clone()))?, 0u64);
    let m32 = {
        let a28 = {
            let a26 = v2;
            let a27 = 1u64;
            nat_add(a26, a27)?
        };
        let a29 = 4294967296u64;
        if nat_lt(a28, a29) {
            Some({
                let a30 = v2;
                let a31 = 1u64;
                nat_add(a30, a31)?
            })
        } else {
            None::<u64>
        }
    };
    match m32 {
        None => {
            let m38 = f11(f12(f13(1u64, {
                let a36 = {
                    let a34 = {
                        let a33 = v1.clone();
                        length_list(a33)
                    };
                    let a35 = 2u64;
                    nat_add(a34, a35)?
                };
                let a37 = 1u64;
                nat_sub(a36, a37)
            })?, v0)?, v1);
            match m38 {
                None => {
                    Ok(Str::lit(""))
                }
                Some(v3) => {
                    Ok(v3)
                }
            }
        }
        Some(v4) => {
            let a39 = List::cons(v0, List::cons(f14(v4)?, List::<Str>::nil()));
            let a40 = Str::lit("");
            Ok(join(a39, a40))
        }
    }
}

pub fn f6(v0: Adt21, v1: Adt2, v2: Adt77, v3: Str, v4: List<Str>) -> List<Str> {
    f15({
        let a54 = {
            let a52 = {
                let a49 = {
                    let a46 = {
                        let a43 = f16(f17(match v0.clone() {
                            Adt21::C0(_, _, _, _, _, _, _, h41, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                                h41
                            }
                        }));
                        let a44 = match v0 {
                            Adt21::C0(_, _, _, _, _, _, _, _, _, _, _, h42, _, _, _, _, _, _, _, _, _, _) => {
                                h42
                            }
                        };
                        append_list(a43, a44)
                    };
                    let a47 = f18(f19(match v1.clone() {
                        Adt2::C0(_, _, h45, _, _) => {
                            h45
                        }
                    }));
                    append_list(a46, a47)
                };
                let a50 = match v1 {
                    Adt2::C0(_, _, _, _, h48) => {
                        h48
                    }
                };
                append_list(a49, a50)
            };
            let a53 = match v2 {
                Adt77::C0(_, _, h51, _, _, _, _) => {
                    h51
                }
            };
            append_list(a52, a53)
        };
        let a55 = v4;
        append_list(a54, a55)
    }, v3)
}

pub fn f7(v0: Adt0) -> R<Str> {
    let m56 = v0;
    match m56 {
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
            let a57 = List::cons(f20(), List::cons(Str::lit("::ParseIntError"), List::<Str>::nil()));
            let a58 = Str::lit("");
            Ok(join(a57, a58))
        }
        Adt0::C13 => {
            let a59 = List::cons(f20(), List::cons(Str::lit("::FilePath"), List::<Str>::nil()));
            let a60 = Str::lit("");
            Ok(join(a59, a60))
        }
        Adt0::C14(v6) => {
            Ok(v6)
        }
        Adt0::C15(r105) => {
            let v7 = (*r105).clone();
            let a63 = {
                let a61 = List::cons(Str::lit("(Option "), List::<Str>::nil());
                let a62 = List::cons(f7(v7)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a61, a62)
            };
            let a64 = Str::lit("");
            Ok(join(a63, a64))
        }
        Adt0::C16(r106, r107) => {
            let v8 = (*r106).clone();
            let v9 = (*r107).clone();
            let a67 = {
                let a65 = List::cons(Str::lit("(Result "), List::cons(f7(v8)?, List::<Str>::nil()));
                let a66 = List::cons(Str::lit(" "), List::cons(f7(v9)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a65, a66)
            };
            let a68 = Str::lit("");
            Ok(join(a67, a68))
        }
        Adt0::C17(r108) => {
            let v10 = (*r108).clone();
            let a71 = {
                let a69 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a70 = List::cons(f7(v10)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a69, a70)
            };
            let a72 = Str::lit("");
            Ok(join(a71, a72))
        }
        Adt0::C18(v11) => {
            let a75 = List::cons(Str::lit("Tuple"), List::cons({
                let a73 = f21(v11)?;
                let a74 = Str::lit("");
                join(a73, a74)
            }, List::<Str>::nil()));
            let a76 = Str::lit("");
            Ok(join(a75, a76))
        }
        Adt0::C19(v12) => {
            Ok(f22(f23(v12)?))
        }
        Adt0::C20(r109, r110, _) => {
            let v13 = (*r109).clone();
            let v14 = (*r110).clone();
            let a80 = {
                let a78 = {
                    let a77 = f24(v13.clone());
                    length_list(a77)
                };
                let a79 = 0u64;
                nat_eq(a78, a79)
            };
            if if bool_not(a80) {
                true
            } else {
                let a84 = {
                    let a82 = {
                        let a81 = f24(v14.clone());
                        length_list(a81)
                    };
                    let a83 = 0u64;
                    nat_eq(a82, a83)
                };
                bool_not(a84)
            } {
                let a87 = {
                    let a85 = List::cons(Str::lit("(List ("), List::cons(f7(v13)?, List::<Str>::nil()));
                    let a86 = List::cons(Str::lit(" * "), List::cons(f7(v14)?, List::cons(Str::lit("))"), List::<Str>::nil())));
                    append_list(a85, a86)
                };
                let a88 = Str::lit("");
                Ok(join(a87, a88))
            } else {
                let a91 = {
                    let a89 = List::cons(Str::lit("(List Tuple"), List::cons(f25(v13)?, List::<Str>::nil()));
                    let a90 = List::cons(f25(v14)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                    append_list(a89, a90)
                };
                let a92 = Str::lit("");
                Ok(join(a91, a92))
            }
        }
        Adt0::C21(r111, _) => {
            let v16 = (*r111).clone();
            let a95 = {
                let a93 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a94 = List::cons(f7(v16)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a93, a94)
            };
            let a96 = Str::lit("");
            Ok(join(a95, a96))
        }
        Adt0::C22(v18, r112) => {
            let v19 = (*r112).clone();
            let a101 = {
                let a99 = List::cons(Str::lit("(Fn ("), List::cons({
                    let a97 = f26(v18)?;
                    let a98 = Str::lit(" ");
                    join(a97, a98)
                }, List::<Str>::nil()));
                let a100 = List::cons(Str::lit(") "), List::cons(f7(v19)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a99, a100)
            };
            let a102 = Str::lit("");
            Ok(join(a101, a102))
        }
        Adt0::C23(v20) => {
            let a103 = List::cons(Str::lit("'"), List::cons(v20, List::<Str>::nil()));
            let a104 = Str::lit("");
            Ok(join(a103, a104))
        }
    }
}

pub fn f8(p117: List<u64>, p118: u64) -> u64 {
    let m116 = (p117, p118);
    {
        let mut m116 = m116;
        loop {
            let step = {
                let (v0, v1) = m116;
                let m113 = v0;
                match m113.uncons() {
                    None => {
                        Err::<(List<u64>, u64), u64>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<u64>, u64), u64>((v3, {
                            let a114 = v1;
                            let a115 = v2;
                            if nat_le(a114, a115) {
                                v2
                            } else {
                                v1
                            }
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m116 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f9(v0: List<Str>) -> R<List<u64>> {
    let m119 = v0;
    match m119.uncons() {
        None => {
            Ok(List::<u64>::nil())
        }
        Some((v1, v2)) => {
            let m120 = f27(v1)?;
            match m120 {
                None => {
                    f9(v2)
                }
                Some(v3) => {
                    Ok(List::cons(v3, f9(v2)?))
                }
            }
        }
    }
}

pub fn f10(v0: List<Str>, v1: Str) -> List<Str> {
    let m121 = v0;
    match m121.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            let m122 = f28(v2, v1.clone());
            match m122 {
                None => {
                    f10(v3, v1)
                }
                Some(v4) => {
                    List::cons(v4, f10(v3, v1))
                }
            }
        }
    }
}

pub fn f11(p126: List<Str>, v1: List<Str>) -> Option<Str> {
    let m125 = p126;
    {
        let mut m125 = m125;
        loop {
            let step = {
                let v0 = m125;
                let m123 = v0;
                match m123.uncons() {
                    None => {
                        Err::<List<Str>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a124 = f29(v1.clone(), v2.clone());
                        if bool_not(a124) {
                            Err::<List<Str>, Option<Str>>(Some(v2))
                        } else {
                            Ok::<List<Str>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m125 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f12(v0: List<u64>, v1: Str) -> R<List<Str>> {
    let m127 = v0;
    match m127.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons({
                let a128 = List::cons(v1.clone(), List::cons(f14(v2)?, List::<Str>::nil()));
                let a129 = Str::lit("");
                join(a128, a129)
            }, f12(v3, v1)?))
        }
    }
}

pub fn f13(v0: u64, v1: u64) -> R<List<u64>> {
    let m130 = v1;
    if m130 == 0 {
        Ok(List::<u64>::nil())
    } else {
        let v2 = m130 - 1;
        Ok(List::cons(v0, f13({
            let a131 = v0;
            let a132 = 1u64;
            nat_add(a131, a132)?
        }, v2)?))
    }
}

pub fn f14(v0: u64) -> R<Str> {
    Ok(f30({
        let a133 = v0;
        let a134 = 1u64;
        nat_add(a133, a134)?
    }, v0))
}

pub fn f15(v0: List<Str>, v1: Str) -> List<Str> {
    let m135 = v0;
    match m135.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            if f31(v2.clone(), v1.clone()) {
                List::cons(v2, f15(v3, v1))
            } else {
                f15(v3, v1)
            }
        }
    }
}

pub fn f16(v0: List<(Str, Adt0)>) -> List<Str> {
    let m136 = v0;
    match m136.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            let v3: Str = {
                let (h137, _) = v1;
                h137
            };
            let _: Adt0 = {
                let (_, h138) = v1;
                h138
            };
            List::cons(v3, f16(v2))
        }
    }
}

pub fn f17(v0: List<Adt32>) -> List<(Str, Adt0)> {
    let m139 = v0;
    match m139.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt32::C0(_, h140) => {
                    h140
                }
            }, f17(v2))
        }
    }
}

pub fn f18(v0: List<Adt17>) -> List<Str> {
    let m141 = v0;
    match m141.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt17::C0(h142, _, _, _) => {
                    h142
                }
            }, f18(v2))
        }
    }
}

pub fn f19(v0: List<Adt16>) -> List<Adt17> {
    let m143 = v0;
    match m143.uncons() {
        None => {
            List::<Adt17>::nil()
        }
        Some((v1, v2)) => {
            List::cons(match v1 {
                Adt16::C0(_, h144) => {
                    h144
                }
            }, f19(v2))
        }
    }
}

pub fn f20() -> Str {
    Str::lit("Prelude")
}

pub fn f21(v0: List<Adt0>) -> R<List<Str>> {
    let m145 = v0;
    match m145.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f25(v1)?, f21(v2)?))
        }
    }
}

pub fn f22(v0: List<Str>) -> Str {
    let m146 = v0;
    match m146.uncons() {
        None => {
            Str::lit("Unit")
        }
        Some((v1, v2)) => {
            let m147 = v2.clone();
            match m147.uncons() {
                None => {
                    v1
                }
                Some((_, _)) => {
                    let a150 = {
                        let a148 = List::cons(Str::lit("("), List::cons(v1, List::<Str>::nil()));
                        let a149 = List::cons(Str::lit(" * "), List::cons(f22(v2), List::cons(Str::lit(")"), List::<Str>::nil())));
                        append_list(a148, a149)
                    };
                    let a151 = Str::lit("");
                    join(a150, a151)
                }
            }
        }
    }
}

pub fn f23(v0: List<Adt0>) -> R<List<Str>> {
    let m152 = v0;
    match m152.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f23(v2)?))
        }
    }
}

pub fn f24(v0: Adt0) -> List<Str> {
    let m153 = v0;
    match m153 {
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
        Adt0::C15(r154) => {
            let v7 = (*r154).clone();
            f24(v7)
        }
        Adt0::C16(r155, r156) => {
            let v8 = (*r155).clone();
            let v9 = (*r156).clone();
            let v10: List<Str> = f24(v8);
            let v11: List<Str> = f32(f24(v9), v10);
            v11
        }
        Adt0::C17(r157) => {
            let v12 = (*r157).clone();
            f24(v12)
        }
        Adt0::C18(v13) => {
            let v14: List<Str> = List::<Str>::nil();
            let v15: List<Str> = f33(v13, v14);
            v15
        }
        Adt0::C19(v16) => {
            let v17: List<Str> = List::<Str>::nil();
            let v18: List<Str> = f34(v16, v17);
            v18
        }
        Adt0::C20(r158, r159, _) => {
            let v19 = (*r158).clone();
            let v20 = (*r159).clone();
            let v22: List<Str> = f24(v19);
            let v23: List<Str> = f35(f24(v20), v22);
            v23
        }
        Adt0::C21(r160, _) => {
            let v24 = (*r160).clone();
            f24(v24)
        }
        Adt0::C22(v26, r161) => {
            let v27 = (*r161).clone();
            let v28: List<Str> = f24(v27);
            let v29: List<Str> = f36(v26, v28);
            v29
        }
        Adt0::C23(v30) => {
            f37(List::cons(v30, List::<Str>::nil()), List::<Str>::nil())
        }
    }
}

pub fn f25(v0: Adt0) -> R<Str> {
    let m162 = v0;
    match m162 {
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
            Ok(f38())
        }
        Adt0::C6 => {
            Ok(f38())
        }
        Adt0::C7 => {
            let a165 = {
                let a163 = List::cons(Str::lit("Pair"), List::<Str>::nil());
                let a164 = List::cons(f38(), List::cons(f38(), List::<Str>::nil()));
                append_list(a163, a164)
            };
            let a166 = Str::lit("");
            Ok(join(a165, a166))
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
            if f39(v6.clone(), Str::lit("::"))? {
                let a167 = List::cons(Str::lit("__Qualified"), List::cons(f40(f41(v6)?), List::<Str>::nil()));
                let a168 = Str::lit("");
                Ok(join(a167, a168))
            } else {
                Ok(v6)
            }
        }
        Adt0::C15(r209) => {
            let v7 = (*r209).clone();
            let a169 = List::cons(Str::lit("Option"), List::cons(f25(v7)?, List::<Str>::nil()));
            let a170 = Str::lit("");
            Ok(join(a169, a170))
        }
        Adt0::C16(r210, r211) => {
            let v8 = (*r210).clone();
            let v9 = (*r211).clone();
            let a173 = {
                let a171 = List::cons(Str::lit("Result"), List::<Str>::nil());
                let a172 = List::cons(f25(v8)?, List::cons(f25(v9)?, List::<Str>::nil()));
                append_list(a171, a172)
            };
            let a174 = Str::lit("");
            Ok(join(a173, a174))
        }
        Adt0::C17(r212) => {
            let v10 = (*r212).clone();
            let a175 = List::cons(Str::lit("List"), List::cons(f25(v10)?, List::<Str>::nil()));
            let a176 = Str::lit("");
            Ok(join(a175, a176))
        }
        Adt0::C18(v11) => {
            let a179 = List::cons(Str::lit("Tuple"), List::cons({
                let a177 = f42(v11)?;
                let a178 = Str::lit("");
                join(a177, a178)
            }, List::<Str>::nil()));
            let a180 = Str::lit("");
            Ok(join(a179, a180))
        }
        Adt0::C19(v12) => {
            let a183 = List::cons(Str::lit("Pair"), List::cons({
                let a181 = f43(v12)?;
                let a182 = Str::lit("");
                join(a181, a182)
            }, List::<Str>::nil()));
            let a184 = Str::lit("");
            Ok(join(a183, a184))
        }
        Adt0::C20(r213, r214, _) => {
            let v13 = (*r213).clone();
            let v14 = (*r214).clone();
            let a188 = {
                let a186 = {
                    let a185 = f24(v13.clone());
                    length_list(a185)
                };
                let a187 = 0u64;
                nat_eq(a186, a187)
            };
            if if bool_not(a188) {
                true
            } else {
                let a192 = {
                    let a190 = {
                        let a189 = f24(v14.clone());
                        length_list(a189)
                    };
                    let a191 = 0u64;
                    nat_eq(a190, a191)
                };
                bool_not(a192)
            } {
                let a195 = {
                    let a193 = List::cons(Str::lit("ListPair"), List::<Str>::nil());
                    let a194 = List::cons(f25(v13)?, List::cons(f25(v14)?, List::<Str>::nil()));
                    append_list(a193, a194)
                };
                let a196 = Str::lit("");
                Ok(join(a195, a196))
            } else {
                let a199 = {
                    let a197 = List::cons(Str::lit("ListTuple"), List::<Str>::nil());
                    let a198 = List::cons(f25(v13)?, List::cons(f25(v14)?, List::<Str>::nil()));
                    append_list(a197, a198)
                };
                let a200 = Str::lit("");
                Ok(join(a199, a200))
            }
        }
        Adt0::C21(r215, _) => {
            let v16 = (*r215).clone();
            let a201 = List::cons(Str::lit("List"), List::cons(f25(v16)?, List::<Str>::nil()));
            let a202 = Str::lit("");
            Ok(join(a201, a202))
        }
        Adt0::C22(v18, r216) => {
            let v19 = (*r216).clone();
            let a207 = {
                let a205 = List::cons(Str::lit("Fn"), List::cons({
                    let a203 = f44(v18)?;
                    let a204 = Str::lit("");
                    join(a203, a204)
                }, List::<Str>::nil()));
                let a206 = List::cons(Str::lit("To"), List::cons(f25(v19)?, List::<Str>::nil()));
                append_list(a205, a206)
            };
            let a208 = Str::lit("");
            Ok(join(a207, a208))
        }
        Adt0::C23(v20) => {
            Ok(v20)
        }
    }
}

pub fn f26(v0: List<Adt0>) -> R<List<Str>> {
    let m217 = v0;
    match m217.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f26(v2)?))
        }
    }
}

pub fn f27(v0: Str) -> R<Option<u64>> {
    let m218 = f45(v0, 4294967295u64)?;
    match m218 {
        Ok(v1) => {
            Ok(Some(v1))
        }
        Err(_) => {
            Ok(None::<u64>)
        }
    }
}

pub fn f28(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a219 = v0;
        utf8_encode(a219)
    };
    let v3: Bytes = {
        let a220 = v1;
        utf8_encode(a220)
    };
    if f46(v2.clone(), 0u64, v3.clone()) {
        Some(f47(v2.clone(), {
            let a221 = v3;
            length_bytes(a221)
        }, {
            let a222 = v2;
            length_bytes(a222)
        }))
    } else {
        None::<Str>
    }
}

pub fn f29(p227: List<Str>, v1: Str) -> bool {
    let m226 = p227;
    {
        let mut m226 = m226;
        loop {
            let step = {
                let v0 = m226;
                let m223 = v0;
                match m223.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a224 = v2;
                        let a225 = v1.clone();
                        if equal(a224, a225) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m226 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f30(v0: u64, v1: u64) -> Str {
    let m228 = v0;
    if m228 == 0 {
        Str::lit("")
    } else {
        let v2 = m228 - 1;
        let a229 = v1;
        let a230 = 10u64;
        if nat_lt(a229, a230) {
            f48(v1)
        } else {
            let a237 = List::cons(f30(v2, {
                let a231 = v1;
                let a232 = 10u64;
                let a233 = 0u64;
                nat_quot(a231, a232, a233)
            }), List::cons(f48({
                let a234 = v1;
                let a235 = 10u64;
                let a236 = 0u64;
                nat_rem(a234, a235, a236)
            }), List::<Str>::nil()));
            let a238 = Str::lit("");
            join(a237, a238)
        }
    }
}

pub fn f31(v0: Str, v1: Str) -> bool {
    f46({
        let a239 = v0;
        utf8_encode(a239)
    }, 0u64, {
        let a240 = v1;
        utf8_encode(a240)
    })
}

pub fn f32(p243: List<Str>, p244: List<Str>) -> List<Str> {
    let m242 = (p243, p244);
    {
        let mut m242 = m242;
        loop {
            let step = {
                let (v0, v1) = m242;
                let m241 = v0;
                match m241.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f49(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m242 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f33(p247: List<Adt0>, p248: List<Str>) -> List<Str> {
    let m246 = (p247, p248);
    {
        let mut m246 = m246;
        loop {
            let step = {
                let (v0, v1) = m246;
                let m245 = v0;
                match m245.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f50(f24(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m246 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f34(p251: List<Adt0>, p252: List<Str>) -> List<Str> {
    let m250 = (p251, p252);
    {
        let mut m250 = m250;
        loop {
            let step = {
                let (v0, v1) = m250;
                let m249 = v0;
                match m249.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f51(f24(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m250 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f35(p255: List<Str>, p256: List<Str>) -> List<Str> {
    let m254 = (p255, p256);
    {
        let mut m254 = m254;
        loop {
            let step = {
                let (v0, v1) = m254;
                let m253 = v0;
                match m253.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f52(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m254 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f36(p259: List<Adt0>, p260: List<Str>) -> List<Str> {
    let m258 = (p259, p260);
    {
        let mut m258 = m258;
        loop {
            let step = {
                let (v0, v1) = m258;
                let m257 = v0;
                match m257.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f53(f24(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m258 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f37(p263: List<Str>, p264: List<Str>) -> List<Str> {
    let m262 = (p263, p264);
    {
        let mut m262 = m262;
        loop {
            let step = {
                let (v0, v1) = m262;
                let m261 = v0;
                match m261.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f54(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m262 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f38() -> Str {
    Str::lit("LexLeanInt")
}

pub fn f39(v0: Str, v1: Str) -> R<bool> {
    let m265 = f55(v0, v1)?;
    match m265 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f40(v0: List<u64>) -> Str {
    let m267 = {
        let a266 = f56(v0);
        utf8_decode(a266)
    };
    match m267 {
        None => {
            Str::lit("")
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f41(v0: Str) -> R<List<u64>> {
    let v1: Bytes = {
        let a268 = v0;
        utf8_encode(a268)
    };
    f57({
        let a269 = v1.clone();
        length_bytes(a269)
    }, v1, 0u64)
}

pub fn f42(v0: List<Adt0>) -> R<List<Str>> {
    let m270 = v0;
    match m270.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f25(v1)?, f42(v2)?))
        }
    }
}

pub fn f43(v0: List<Adt0>) -> R<List<Str>> {
    let m271 = v0;
    match m271.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f25(v1)?, f43(v2)?))
        }
    }
}

pub fn f44(v0: List<Adt0>) -> R<List<Str>> {
    let m272 = v0;
    match m272.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f25(v1)?, f44(v2)?))
        }
    }
}

pub fn f45(v0: Str, v1: u64) -> R<Result<u64, Adt87>> {
    let v2: Bytes = {
        let a273 = v0;
        utf8_encode(a273)
    };
    let v3: u64 = {
        let a274 = v2.clone();
        length_bytes(a274)
    };
    let a275 = v3;
    let a276 = 0u64;
    if nat_eq(a275, a276) {
        Ok(Err::<u64, Adt87>(Adt87::C0))
    } else {
        let a277 = f58(v2.clone(), 0u64)?;
        let a278 = 43u64;
        if nat_eq(a277, a278) {
            let a279 = v3;
            let a280 = 1u64;
            if nat_eq(a279, a280) {
                Ok(Err::<u64, Adt87>(Adt87::C1))
            } else {
                f59(v3, v2, 1u64, 0u64, v1)
            }
        } else {
            f59(v3, v2, 0u64, 0u64, v1)
        }
    }
}

pub fn f46(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m285 = {
        let a282 = v0;
        let a283 = v1;
        let a284 = {
            let a281 = v2.clone();
            length_bytes(a281)
        };
        slice_bytes(a282, a283, a284)
    };
    match m285 {
        None => {
            false
        }
        Some(v3) => {
            let a286 = v3;
            let a287 = v2;
            equal(a286, a287)
        }
    }
}

pub fn f47(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m293 = {
        let a290 = v0;
        let a291 = v1;
        let a292 = {
            let a288 = v2;
            let a289 = v1;
            nat_sub(a288, a289)
        };
        slice_bytes(a290, a291, a292)
    };
    match m293 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m295 = {
                let a294 = v3;
                utf8_decode(a294)
            };
            match m295 {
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

pub fn f48(v0: u64) -> Str {
    let a296 = v0;
    let a297 = 0u64;
    if nat_eq(a296, a297) {
        Str::lit("0")
    } else {
        let a298 = v0;
        let a299 = 1u64;
        if nat_eq(a298, a299) {
            Str::lit("1")
        } else {
            let a300 = v0;
            let a301 = 2u64;
            if nat_eq(a300, a301) {
                Str::lit("2")
            } else {
                let a302 = v0;
                let a303 = 3u64;
                if nat_eq(a302, a303) {
                    Str::lit("3")
                } else {
                    let a304 = v0;
                    let a305 = 4u64;
                    if nat_eq(a304, a305) {
                        Str::lit("4")
                    } else {
                        let a306 = v0;
                        let a307 = 5u64;
                        if nat_eq(a306, a307) {
                            Str::lit("5")
                        } else {
                            let a308 = v0;
                            let a309 = 6u64;
                            if nat_eq(a308, a309) {
                                Str::lit("6")
                            } else {
                                let a310 = v0;
                                let a311 = 7u64;
                                if nat_eq(a310, a311) {
                                    Str::lit("7")
                                } else {
                                    let a312 = v0;
                                    let a313 = 8u64;
                                    if nat_eq(a312, a313) {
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

pub fn f49(v0: List<Str>, v1: Str) -> List<Str> {
    let m314 = v0;
    match m314.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a315 = v1.clone();
            let a316 = v2.clone();
            if equal(a315, a316) {
                List::cons(v2, v3)
            } else {
                let m319 = {
                    let a317 = v1.clone();
                    let a318 = v2.clone();
                    compare(a317, a318)
                };
                if match m319 {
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
                    List::cons(v2, f49(v3, v1))
                }
            }
        }
    }
}

pub fn f50(p322: List<Str>, p323: List<Str>) -> List<Str> {
    let m321 = (p322, p323);
    {
        let mut m321 = m321;
        loop {
            let step = {
                let (v0, v1) = m321;
                let m320 = v0;
                match m320.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f60(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m321 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f51(p326: List<Str>, p327: List<Str>) -> List<Str> {
    let m325 = (p326, p327);
    {
        let mut m325 = m325;
        loop {
            let step = {
                let (v0, v1) = m325;
                let m324 = v0;
                match m324.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f61(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m325 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f52(v0: List<Str>, v1: Str) -> List<Str> {
    let m328 = v0;
    match m328.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a329 = v1.clone();
            let a330 = v2.clone();
            if equal(a329, a330) {
                List::cons(v2, v3)
            } else {
                let m333 = {
                    let a331 = v1.clone();
                    let a332 = v2.clone();
                    compare(a331, a332)
                };
                if match m333 {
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

pub fn f53(p336: List<Str>, p337: List<Str>) -> List<Str> {
    let m335 = (p336, p337);
    {
        let mut m335 = m335;
        loop {
            let step = {
                let (v0, v1) = m335;
                let m334 = v0;
                match m334.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f62(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m335 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f54(v0: List<Str>, v1: Str) -> List<Str> {
    let m338 = v0;
    match m338.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a339 = v1.clone();
            let a340 = v2.clone();
            if equal(a339, a340) {
                List::cons(v2, v3)
            } else {
                let m343 = {
                    let a341 = v1.clone();
                    let a342 = v2.clone();
                    compare(a341, a342)
                };
                if match m343 {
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
                    List::cons(v2, f54(v3, v1))
                }
            }
        }
    }
}

pub fn f55(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a344 = v0;
        utf8_encode(a344)
    };
    f63({
        let a346 = {
            let a345 = v2.clone();
            length_bytes(a345)
        };
        let a347 = 1u64;
        nat_add(a346, a347)?
    }, v2, {
        let a348 = v1;
        utf8_encode(a348)
    }, 0u64)
}

pub fn f56(v0: List<u64>) -> Bytes {
    let m349 = v0;
    match m349.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, v2)) => {
            let a358 = {
                let a356 = f64({
                    let a350 = v1;
                    let a351 = 16u64;
                    let a352 = 0u64;
                    nat_quot(a350, a351, a352)
                });
                let a357 = f64({
                    let a353 = v1;
                    let a354 = 16u64;
                    let a355 = 0u64;
                    nat_rem(a353, a354, a355)
                });
                append_bytes(a356, a357)
            };
            let a359 = f56(v2);
            append_bytes(a358, a359)
        }
    }
}

pub fn f57(v0: u64, v1: Bytes, v2: u64) -> R<List<u64>> {
    let m360 = v0;
    if m360 == 0 {
        Ok(List::<u64>::nil())
    } else {
        let v3 = m360 - 1;
        let m363 = {
            let a361 = v1.clone();
            let a362 = v2;
            index_bytes(a361, a362)
        };
        match m363 {
            None => {
                Ok(List::<u64>::nil())
            }
            Some(v4) => {
                Ok(List::cons({
                    let v5: u8 = v4;
                    let a408 = {
                        let a384 = {
                            let a372 = {
                                let a366 = {
                                    let a364 = v5;
                                    let a365 = 128u8;
                                    fixed_u8::bit_and(a364, a365)
                                };
                                let a367 = 128u8;
                                if equal(a366, a367) {
                                    128u64
                                } else {
                                    0u64
                                }
                            };
                            let a373 = {
                                let a370 = {
                                    let a368 = v5;
                                    let a369 = 64u8;
                                    fixed_u8::bit_and(a368, a369)
                                };
                                let a371 = 64u8;
                                if equal(a370, a371) {
                                    64u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a372, a373)?
                        };
                        let a385 = {
                            let a382 = {
                                let a376 = {
                                    let a374 = v5;
                                    let a375 = 32u8;
                                    fixed_u8::bit_and(a374, a375)
                                };
                                let a377 = 32u8;
                                if equal(a376, a377) {
                                    32u64
                                } else {
                                    0u64
                                }
                            };
                            let a383 = {
                                let a380 = {
                                    let a378 = v5;
                                    let a379 = 16u8;
                                    fixed_u8::bit_and(a378, a379)
                                };
                                let a381 = 16u8;
                                if equal(a380, a381) {
                                    16u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a382, a383)?
                        };
                        nat_add(a384, a385)?
                    };
                    let a409 = {
                        let a406 = {
                            let a394 = {
                                let a388 = {
                                    let a386 = v5;
                                    let a387 = 8u8;
                                    fixed_u8::bit_and(a386, a387)
                                };
                                let a389 = 8u8;
                                if equal(a388, a389) {
                                    8u64
                                } else {
                                    0u64
                                }
                            };
                            let a395 = {
                                let a392 = {
                                    let a390 = v5;
                                    let a391 = 4u8;
                                    fixed_u8::bit_and(a390, a391)
                                };
                                let a393 = 4u8;
                                if equal(a392, a393) {
                                    4u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a394, a395)?
                        };
                        let a407 = {
                            let a404 = {
                                let a398 = {
                                    let a396 = v5;
                                    let a397 = 2u8;
                                    fixed_u8::bit_and(a396, a397)
                                };
                                let a399 = 2u8;
                                if equal(a398, a399) {
                                    2u64
                                } else {
                                    0u64
                                }
                            };
                            let a405 = {
                                let a402 = {
                                    let a400 = v5;
                                    let a401 = 1u8;
                                    fixed_u8::bit_and(a400, a401)
                                };
                                let a403 = 1u8;
                                if equal(a402, a403) {
                                    1u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a404, a405)?
                        };
                        nat_add(a406, a407)?
                    };
                    nat_add(a408, a409)?
                }, f57(v3, v1, {
                    let a410 = v2;
                    let a411 = 1u64;
                    nat_add(a410, a411)?
                })?))
            }
        }
    }
}

pub fn f58(v0: Bytes, v1: u64) -> R<u64> {
    let m414 = {
        let a412 = v0;
        let a413 = v1;
        index_bytes(a412, a413)
    };
    match m414 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a459 = {
                let a435 = {
                    let a423 = {
                        let a417 = {
                            let a415 = v3;
                            let a416 = 128u8;
                            fixed_u8::bit_and(a415, a416)
                        };
                        let a418 = 128u8;
                        if equal(a417, a418) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a424 = {
                        let a421 = {
                            let a419 = v3;
                            let a420 = 64u8;
                            fixed_u8::bit_and(a419, a420)
                        };
                        let a422 = 64u8;
                        if equal(a421, a422) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a423, a424)?
                };
                let a436 = {
                    let a433 = {
                        let a427 = {
                            let a425 = v3;
                            let a426 = 32u8;
                            fixed_u8::bit_and(a425, a426)
                        };
                        let a428 = 32u8;
                        if equal(a427, a428) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a434 = {
                        let a431 = {
                            let a429 = v3;
                            let a430 = 16u8;
                            fixed_u8::bit_and(a429, a430)
                        };
                        let a432 = 16u8;
                        if equal(a431, a432) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a433, a434)?
                };
                nat_add(a435, a436)?
            };
            let a460 = {
                let a457 = {
                    let a445 = {
                        let a439 = {
                            let a437 = v3;
                            let a438 = 8u8;
                            fixed_u8::bit_and(a437, a438)
                        };
                        let a440 = 8u8;
                        if equal(a439, a440) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a446 = {
                        let a443 = {
                            let a441 = v3;
                            let a442 = 4u8;
                            fixed_u8::bit_and(a441, a442)
                        };
                        let a444 = 4u8;
                        if equal(a443, a444) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a445, a446)?
                };
                let a458 = {
                    let a455 = {
                        let a449 = {
                            let a447 = v3;
                            let a448 = 2u8;
                            fixed_u8::bit_and(a447, a448)
                        };
                        let a450 = 2u8;
                        if equal(a449, a450) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a456 = {
                        let a453 = {
                            let a451 = v3;
                            let a452 = 1u8;
                            fixed_u8::bit_and(a451, a452)
                        };
                        let a454 = 1u8;
                        if equal(a453, a454) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a455, a456)?
                };
                nat_add(a457, a458)?
            };
            nat_add(a459, a460)
        }
    }
}

pub fn f59(p480: u64, v1: Bytes, p481: u64, p482: u64, v4: u64) -> R<Result<u64, Adt87>> {
    let m479 = (p480, (p481, p482));
    {
        let mut m479 = m479;
        loop {
            let step = {
                let (v0, (v2, v3)) = m479;
                let m461 = v0;
                if m461 == 0 {
                    Err::<(u64, (u64, u64)), R<Result<u64, Adt87>>>(Ok(Ok::<u64, Adt87>(v3)))
                } else {
                    let v5 = m461 - 1;
                    let a463 = {
                        let a462 = v1.clone();
                        length_bytes(a462)
                    };
                    let a464 = v2;
                    if nat_le(a463, a464) {
                        Err::<(u64, (u64, u64)), R<Result<u64, Adt87>>>(Ok(Ok::<u64, Adt87>(v3)))
                    } else {
                        let v6: u64 = f58(v1.clone(), v2)?;
                        let a465 = 48u64;
                        let a466 = v6;
                        if if nat_le(a465, a466) {
                            let a467 = v6;
                            let a468 = 57u64;
                            nat_le(a467, a468)
                        } else {
                            false
                        } {
                            let v7: u64 = {
                                let a473 = {
                                    let a469 = v3;
                                    let a470 = 10u64;
                                    nat_mul(a469, a470)?
                                };
                                let a474 = {
                                    let a471 = v6;
                                    let a472 = 48u64;
                                    nat_sub(a471, a472)
                                };
                                nat_add(a473, a474)?
                            };
                            let a475 = v4;
                            let a476 = v7;
                            if nat_lt(a475, a476) {
                                Err::<(u64, (u64, u64)), R<Result<u64, Adt87>>>(Ok(Err::<u64, Adt87>(Adt87::C2)))
                            } else {
                                Ok::<(u64, (u64, u64)), R<Result<u64, Adt87>>>((v5, ({
                                    let a477 = v2;
                                    let a478 = 1u64;
                                    nat_add(a477, a478)?
                                }, v7)))
                            }
                        } else {
                            Err::<(u64, (u64, u64)), R<Result<u64, Adt87>>>(Ok(Err::<u64, Adt87>(Adt87::C1)))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m479 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f60(v0: List<Str>, v1: Str) -> List<Str> {
    let m483 = v0;
    match m483.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a484 = v1.clone();
            let a485 = v2.clone();
            if equal(a484, a485) {
                List::cons(v2, v3)
            } else {
                let m488 = {
                    let a486 = v1.clone();
                    let a487 = v2.clone();
                    compare(a486, a487)
                };
                if match m488 {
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
                    List::cons(v2, f60(v3, v1))
                }
            }
        }
    }
}

pub fn f61(v0: List<Str>, v1: Str) -> List<Str> {
    let m489 = v0;
    match m489.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a490 = v1.clone();
            let a491 = v2.clone();
            if equal(a490, a491) {
                List::cons(v2, v3)
            } else {
                let m494 = {
                    let a492 = v1.clone();
                    let a493 = v2.clone();
                    compare(a492, a493)
                };
                if match m494 {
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
                    List::cons(v2, f61(v3, v1))
                }
            }
        }
    }
}

pub fn f62(v0: List<Str>, v1: Str) -> List<Str> {
    let m495 = v0;
    match m495.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a496 = v1.clone();
            let a497 = v2.clone();
            if equal(a496, a497) {
                List::cons(v2, v3)
            } else {
                let m500 = {
                    let a498 = v1.clone();
                    let a499 = v2.clone();
                    compare(a498, a499)
                };
                if match m500 {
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
                    List::cons(v2, f62(v3, v1))
                }
            }
        }
    }
}

pub fn f63(p511: u64, v1: Bytes, v2: Bytes, p512: u64) -> R<Option<u64>> {
    let m510 = (p511, p512);
    {
        let mut m510 = m510;
        loop {
            let step = {
                let (v0, v3) = m510;
                let m501 = v0;
                if m501 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m501 - 1;
                    let a506 = {
                        let a502 = v1.clone();
                        length_bytes(a502)
                    };
                    let a507 = {
                        let a504 = v3;
                        let a505 = {
                            let a503 = v2.clone();
                            length_bytes(a503)
                        };
                        nat_add(a504, a505)?
                    };
                    if nat_lt(a506, a507) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f46(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a508 = v3;
                                let a509 = 1u64;
                                nat_add(a508, a509)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m510 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f64(v0: u64) -> Bytes {
    let m516 = {
        let a513 = Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]);
        let a514 = v0;
        let a515 = 1u64;
        slice_bytes(a513, a514, a515)
    };
    match m516 {
        None => {
            Bytes::lit(&[])
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn run(p0: Adt0, p1: Str, p2: Adt2, p3: Adt21, p4: Adt77) -> R<Result<((Adt79, Adt0), Adt77), Adt82>> {
    f0(p0, p1, p2, p3, p4)
}
