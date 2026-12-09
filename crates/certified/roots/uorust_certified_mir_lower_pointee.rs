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
    C0(Str, bool),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(Str, Str),
}

#[derive(Clone)]
pub enum Adt2 {
    C0(Str, i64, Str, Str, List<Str>, u64),
}

#[derive(Clone)]
pub enum Adt3 {
    C0(Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt4 {
    C0(List<Str>, Str),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(List<bool>, bool),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(bool, bool, bool),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(i64, bool, Str, bool, u64, bool, bool),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(Str, Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt9 {
    C0(Str, Str, u64),
}

#[derive(Clone)]
pub enum Adt10 {
    C0(Str, u64),
}

#[derive(Clone)]
pub enum Adt11 {
    C0(Adt12, bool),
}

#[derive(Clone)]
pub enum Adt12 {
    C0(Adt13, Option<Str>),
}

#[derive(Clone)]
pub enum Adt13 {
    C0(Str, Option<Str>),
}

#[derive(Clone)]
pub enum Adt14 {
    C0(i64, bool, Str, bool, u64, bool),
}

#[derive(Clone)]
pub enum Adt15 {
    C0(i64, bool, Str, bool, bool),
}

#[derive(Clone)]
pub enum Adt16 {
    C0(bool, bool),
}

#[derive(Clone)]
pub enum Adt17 {
    C0(i64, bool, bool),
}

#[derive(Clone)]
pub enum Adt18 {
    C0(i64, bool),
}

pub fn f0(v0: Str) -> R<Option<Adt0>> {
    let v1: Str = f1(v0)?;
    let v2: Option<Str> = f2(v1.clone())?;
    let m1 = f3(v1, v2);
    match m1 {
        None => {
            Ok(None::<Adt0>)
        }
        Some(v3) => {
            let v4: Str = f1(v3)?;
            if f4(v4.clone(), Str::lit("dyn ")) {
                Ok(None::<Adt0>)
            } else {
                let v5: bool = if if f4(v4.clone(), Str::lit("[")) {
                    let a2 = f5(v4.clone(), Str::lit(";"))?;
                    bool_not(a2)
                } else {
                    false
                } {
                    true
                } else {
                    let a3 = v4.clone();
                    let a4 = Str::lit("str");
                    equal(a3, a4)
                };
                Ok(Some(Adt0::C0(v4, v5)))
            }
        }
    }
}

pub fn f1(v0: Str) -> R<Str> {
    f6(f7(v0)?)
}

pub fn f2(v0: Str) -> R<Option<Str>> {
    let m5 = f8(v0)?;
    match m5 {
        None => {
            Ok(None::<Str>)
        }
        Some(v1) => {
            let _: Str = match v1.clone() {
                Adt1::C0(h6, _) => {
                    h6
                }
            };
            let v3: Str = match v1 {
                Adt1::C0(_, h7) => {
                    h7
                }
            };
            Ok(Some(v3))
        }
    }
}

pub fn f3(v0: Str, v1: Option<Str>) -> Option<Str> {
    let m8 = f9(v0);
    match m8 {
        None => {
            v1
        }
        Some(v2) => {
            Some(v2)
        }
    }
}

pub fn f4(v0: Str, v1: Str) -> bool {
    f10({
        let a9 = v0;
        utf8_encode(a9)
    }, 0u64, {
        let a10 = v1;
        utf8_encode(a10)
    })
}

pub fn f5(v0: Str, v1: Str) -> R<bool> {
    let m11 = f11(v0, v1)?;
    match m11 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f6(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a12 = v0;
        utf8_encode(a12)
    };
    let v2: u64 = {
        let a13 = v1.clone();
        length_bytes(a13)
    };
    Ok(f12(v1.clone(), 0u64, f13(v2, v1, v2)?))
}

pub fn f7(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a14 = v0;
        utf8_encode(a14)
    };
    let v2: u64 = {
        let a15 = v1.clone();
        length_bytes(a15)
    };
    Ok(f12(v1.clone(), f14(v2, v1, 0u64)?, v2))
}

pub fn f8(v0: Str) -> R<Option<Adt1>> {
    let m16 = f15(v0)?;
    match m16 {
        None => {
            Ok(None::<Adt1>)
        }
        Some(v1) => {
            let v2: Str = match v1.clone() {
                Adt1::C0(h17, _) => {
                    h17
                }
            };
            let _: Str = match v1.clone() {
                Adt1::C0(_, h18) => {
                    h18
                }
            };
            let a19 = v2.clone();
            let a20 = Str::lit("NonNull");
            if if equal(a19, a20) {
                true
            } else {
                let a21 = v2;
                let a22 = Str::lit("Unique");
                equal(a21, a22)
            } {
                Ok(Some(v1))
            } else {
                Ok(None::<Adt1>)
            }
        }
    }
}

pub fn f9(v0: Str) -> Option<Str> {
    let m23 = f16(v0.clone(), Str::lit("*const "));
    match m23 {
        None => {
            f16(v0, Str::lit("*mut "))
        }
        Some(v1) => {
            Some(v1)
        }
    }
}

pub fn f10(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m28 = {
        let a25 = v0;
        let a26 = v1;
        let a27 = {
            let a24 = v2.clone();
            length_bytes(a24)
        };
        slice_bytes(a25, a26, a27)
    };
    match m28 {
        None => {
            false
        }
        Some(v3) => {
            let a29 = v3;
            let a30 = v2;
            equal(a29, a30)
        }
    }
}

pub fn f11(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a31 = v0;
        utf8_encode(a31)
    };
    f17({
        let a33 = {
            let a32 = v2.clone();
            length_bytes(a32)
        };
        let a34 = 1u64;
        nat_add(a33, a34)?
    }, v2, {
        let a35 = v1;
        utf8_encode(a35)
    }, 0u64)
}

pub fn f12(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m41 = {
        let a38 = v0;
        let a39 = v1;
        let a40 = {
            let a36 = v2;
            let a37 = v1;
            nat_sub(a36, a37)
        };
        slice_bytes(a38, a39, a40)
    };
    match m41 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m43 = {
                let a42 = v3;
                utf8_decode(a42)
            };
            match m43 {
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

pub fn f13(p50: u64, v1: Bytes, p51: u64) -> R<u64> {
    let m49 = (p50, p51);
    {
        let mut m49 = m49;
        loop {
            let step = {
                let (v0, v2) = m49;
                let m44 = v0;
                if m44 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m44 - 1;
                    let v4: u64 = f18(v1.clone(), v2)?;
                    let a45 = v4;
                    let a46 = 0u64;
                    if nat_eq(a45, a46) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a47 = v2;
                            let a48 = v4;
                            nat_sub(a47, a48)
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m49 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f14(p58: u64, v1: Bytes, p59: u64) -> R<u64> {
    let m57 = (p58, p59);
    {
        let mut m57 = m57;
        loop {
            let step = {
                let (v0, v2) = m57;
                let m52 = v0;
                if m52 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m52 - 1;
                    let v4: u64 = f19(v1.clone(), v2)?;
                    let a53 = v4;
                    let a54 = 0u64;
                    if nat_eq(a53, a54) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a55 = v2;
                            let a56 = v4;
                            nat_add(a55, a56)?
                        }))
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

pub fn f15(v0: Str) -> R<Option<Adt1>> {
    let v1: Str = f1(v0)?;
    let m65 = {
        let a63 = f20(v1.clone())?;
        let a64 = {
            let a61 = {
                let a60 = f20(v1)?;
                length_list(a60)
            };
            let a62 = 1u64;
            nat_sub(a61, a62)
        };
        index_list(a63, a64)
    };
    match m65 {
        None => {
            Ok(None::<Adt1>)
        }
        Some(v2) => {
            let m66 = f21(v2)?;
            match m66 {
                None => {
                    Ok(None::<Adt1>)
                }
                Some(v3) => {
                    let v4: Adt1 = v3;
                    let v5: Str = match v4.clone() {
                        Adt1::C0(h67, _) => {
                            h67
                        }
                    };
                    let v6: Str = match v4 {
                        Adt1::C0(_, h68) => {
                            h68
                        }
                    };
                    let m69 = f22(v6, Str::lit(">"));
                    match m69 {
                        None => {
                            Ok(None::<Adt1>)
                        }
                        Some(v7) => {
                            let v8: bool = {
                                let a70 = f23(v7.clone(), Str::lit(","))?;
                                if bool_not(a70) {
                                    f24(f25(v7.clone())?)?
                                } else {
                                    false
                                }
                            };
                            if v8 {
                                Ok(Some(Adt1::C0(f26(v5, Str::lit("::")), v7)))
                            } else {
                                Ok(None::<Adt1>)
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f16(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a71 = v0;
        utf8_encode(a71)
    };
    let v3: Bytes = {
        let a72 = v1;
        utf8_encode(a72)
    };
    if f10(v2.clone(), 0u64, v3.clone()) {
        Some(f12(v2.clone(), {
            let a73 = v3;
            length_bytes(a73)
        }, {
            let a74 = v2;
            length_bytes(a74)
        }))
    } else {
        None::<Str>
    }
}

pub fn f17(p85: u64, v1: Bytes, v2: Bytes, p86: u64) -> R<Option<u64>> {
    let m84 = (p85, p86);
    {
        let mut m84 = m84;
        loop {
            let step = {
                let (v0, v3) = m84;
                let m75 = v0;
                if m75 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m75 - 1;
                    let a80 = {
                        let a76 = v1.clone();
                        length_bytes(a76)
                    };
                    let a81 = {
                        let a78 = v3;
                        let a79 = {
                            let a77 = v2.clone();
                            length_bytes(a77)
                        };
                        nat_add(a78, a79)?
                    };
                    if nat_lt(a80, a81) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f10(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a82 = v3;
                                let a83 = 1u64;
                                nat_add(a82, a83)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m84 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f18(v0: Bytes, v1: u64) -> R<u64> {
    let a87 = v1;
    let a88 = 0u64;
    if nat_eq(a87, a88) {
        Ok(0u64)
    } else {
        if f27(f28(v0.clone(), {
            let a89 = v1;
            let a90 = 1u64;
            nat_sub(a89, a90)
        })?) {
            Ok(1u64)
        } else {
            let a91 = 2u64;
            let a92 = v1;
            if if nat_le(a91, a92) {
                let a95 = f19(v0.clone(), {
                    let a93 = v1;
                    let a94 = 2u64;
                    nat_sub(a93, a94)
                })?;
                let a96 = 2u64;
                nat_eq(a95, a96)
            } else {
                false
            } {
                Ok(2u64)
            } else {
                let a97 = 3u64;
                let a98 = v1;
                if if nat_le(a97, a98) {
                    let a101 = f19(v0, {
                        let a99 = v1;
                        let a100 = 3u64;
                        nat_sub(a99, a100)
                    })?;
                    let a102 = 3u64;
                    nat_eq(a101, a102)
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

pub fn f19(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f28(v0.clone(), v1)?;
    let v3: u64 = f28(v0.clone(), {
        let a103 = v1;
        let a104 = 1u64;
        nat_add(a103, a104)?
    })?;
    let v4: u64 = f28(v0, {
        let a105 = v1;
        let a106 = 2u64;
        nat_add(a105, a106)?
    })?;
    if f27(v2) {
        Ok(1u64)
    } else {
        let a107 = v2;
        let a108 = 194u64;
        if nat_eq(a107, a108) {
            let a109 = v3;
            let a110 = 133u64;
            if if nat_eq(a109, a110) {
                true
            } else {
                let a111 = v3;
                let a112 = 160u64;
                nat_eq(a111, a112)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            let a113 = v2;
            let a114 = 225u64;
            if nat_eq(a113, a114) {
                let a115 = v3;
                let a116 = 154u64;
                if if nat_eq(a115, a116) {
                    let a117 = v4;
                    let a118 = 128u64;
                    nat_eq(a117, a118)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                let a119 = v2;
                let a120 = 226u64;
                if nat_eq(a119, a120) {
                    let a121 = v3;
                    let a122 = 128u64;
                    if nat_eq(a121, a122) {
                        let a123 = 128u64;
                        let a124 = v4;
                        if if if nat_le(a123, a124) {
                            let a125 = v4;
                            let a126 = 138u64;
                            nat_le(a125, a126)
                        } else {
                            false
                        } {
                            true
                        } else {
                            let a127 = v4;
                            let a128 = 168u64;
                            if nat_eq(a127, a128) {
                                true
                            } else {
                                let a129 = v4;
                                let a130 = 169u64;
                                if nat_eq(a129, a130) {
                                    true
                                } else {
                                    let a131 = v4;
                                    let a132 = 175u64;
                                    nat_eq(a131, a132)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        let a133 = v3;
                        let a134 = 129u64;
                        if if nat_eq(a133, a134) {
                            let a135 = v4;
                            let a136 = 159u64;
                            nat_eq(a135, a136)
                        } else {
                            false
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    }
                } else {
                    let a137 = v2;
                    let a138 = 227u64;
                    if if nat_eq(a137, a138) {
                        let a139 = v3;
                        let a140 = 128u64;
                        if nat_eq(a139, a140) {
                            let a141 = v4;
                            let a142 = 128u64;
                            nat_eq(a141, a142)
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

pub fn f20(v0: Str) -> R<List<Str>> {
    let v1: List<Str> = List::<Str>::nil();
    let v2: Adt1 = Adt1::C0(Str::lit(""), Str::lit(""));
    let v3: Str = match v2.clone() {
        Adt1::C0(h143, _) => {
            h143
        }
    };
    let v4: Str = match v2 {
        Adt1::C0(_, h144) => {
            h144
        }
    };
    let v5: i64 = 0i64;
    let v6: Str = Str::lit(" ");
    let v7: u64 = 0u64;
    let v8: Adt2 = f29(f25(v0.clone())?, Adt2::C0(v3, v5, v4, v6, v1, v7));
    let v9: Str = match v8.clone() {
        Adt2::C0(h145, _, _, _, _, _) => {
            h145
        }
    };
    let _: i64 = match v8.clone() {
        Adt2::C0(_, h146, _, _, _, _) => {
            h146
        }
    };
    let v11: Str = match v8.clone() {
        Adt2::C0(_, _, h147, _, _, _) => {
            h147
        }
    };
    let _: Str = match v8.clone() {
        Adt2::C0(_, _, _, h148, _, _) => {
            h148
        }
    };
    let v13: List<Str> = match v8.clone() {
        Adt2::C0(_, _, _, _, h149, _) => {
            h149
        }
    };
    let v14: u64 = match v8 {
        Adt2::C0(_, _, _, _, _, h150) => {
            h150
        }
    };
    let v16: Str = {
        let a151 = v14;
        let a152 = 1u64;
        if nat_eq(a151, a152) {
            let v15: Str = {
                let a153 = List::cons(v9, List::cons(Str::lit(":"), List::<Str>::nil()));
                let a154 = Str::lit("");
                join(a153, a154)
            };
            v15
        } else {
            v9
        }
    };
    let v22: Adt3 = {
        let a155 = v14;
        let a156 = 2u64;
        if nat_eq(a155, a156) {
            let v17: List<Str> = {
                let a157 = v13;
                let a158 = List::cons(v16, List::<Str>::nil());
                append_list(a157, a158)
            };
            let v18: Str = Str::lit("");
            Adt3::C0(v18, v17)
        } else {
            let v21: Str = {
                let a159 = 3u64;
                let a160 = v14;
                if nat_le(a159, a160) {
                    let v19: Str = {
                        let a161 = List::cons(v16, List::cons(Str::lit("::"), List::<Str>::nil()));
                        let a162 = Str::lit("");
                        join(a161, a162)
                    };
                    let v20: Str = {
                        let a163 = List::cons(v19, List::cons(v11, List::<Str>::nil()));
                        let a164 = Str::lit("");
                        join(a163, a164)
                    };
                    v20
                } else {
                    v16
                }
            };
            Adt3::C0(v21, v13)
        }
    };
    let v23: Str = match v22.clone() {
        Adt3::C0(h165, _) => {
            h165
        }
    };
    let v24: List<Str> = match v22 {
        Adt3::C0(_, h166) => {
            h166
        }
    };
    let v25: List<Str> = {
        let a167 = v24;
        let a168 = List::cons(v23, List::<Str>::nil());
        append_list(a167, a168)
    };
    let v26: List<Str> = List::<Str>::nil();
    let v27: Str = v0;
    let v28: Adt4 = f30(v25, Adt4::C0(v26, v27));
    let v29: List<Str> = match v28.clone() {
        Adt4::C0(h169, _) => {
            h169
        }
    };
    let _: Str = match v28 {
        Adt4::C0(_, h170) => {
            h170
        }
    };
    Ok(v29)
}

pub fn f21(v0: Str) -> R<Option<Adt1>> {
    let m171 = f11(v0.clone(), Str::lit("<"))?;
    match m171 {
        None => {
            Ok(None::<Adt1>)
        }
        Some(v1) => {
            Ok(Some(Adt1::C0(f31(v0.clone(), 0u64, v1), f31(v0.clone(), {
                let a172 = v1;
                let a173 = f32(Str::lit("<"));
                nat_add(a172, a173)?
            }, f32(v0)))))
        }
    }
}

pub fn f22(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a174 = v0.clone();
        utf8_encode(a174)
    };
    let v3: u64 = {
        let a175 = v2.clone();
        length_bytes(a175)
    };
    let v4: u64 = f32(v1.clone());
    if f33(v0, v1) {
        Some(f12(v2, 0u64, {
            let a176 = v3;
            let a177 = v4;
            nat_sub(a176, a177)
        }))
    } else {
        None::<Str>
    }
}

pub fn f23(v0: Str, v1: Str) -> R<bool> {
    let v2: List<Str> = f25(v0)?;
    let v3: bool = false;
    let v4: List<bool> = List::<bool>::nil();
    let v5: Adt5 = f34(f35(v2.clone()), Adt5::C0(v4, v3));
    let v6: List<bool> = match v5.clone() {
        Adt5::C0(h178, _) => {
            h178
        }
    };
    let _: bool = match v5 {
        Adt5::C0(_, h179) => {
            h179
        }
    };
    let v8: List<bool> = f36(v6);
    let v9: List<Option<Str>> = {
        let a180 = f37(f38(v2.clone(), 1u64));
        let a181 = List::cons(None::<Str>, List::<Option<Str>>::nil());
        append_list(a180, a181)
    };
    let v10: List<Option<Str>> = {
        let a182 = f39(f40(v2.clone(), 2u64));
        let a183 = List::cons(None::<Str>, List::cons(None::<Str>, List::<Option<Str>>::nil()));
        append_list(a182, a183)
    };
    let v11: List<bool> = {
        let a186 = f41(v8, 3u64);
        let a187 = {
            let a184 = List::cons(false, List::<bool>::nil());
            let a185 = List::cons(false, List::cons(false, List::<bool>::nil()));
            append_list(a184, a185)
        };
        append_list(a186, a187)
    };
    let v12: i64 = 0i64;
    let v13: Adt6 = Adt6::C0(false, false, false);
    let v14: bool = match v13.clone() {
        Adt6::C0(h188, _, _) => {
            h188
        }
    };
    let v15: bool = match v13.clone() {
        Adt6::C0(_, h189, _) => {
            h189
        }
    };
    let v16: bool = match v13 {
        Adt6::C0(_, _, h190) => {
            h190
        }
    };
    let v17: Str = Str::lit(" ");
    let v18: u64 = 0u64;
    let v19: bool = false;
    let v20: Adt7 = f42(f43(f44(f45(v2, v9), v10), v11), Adt7::C0(v12, v15, v17, v14, v18, v16, v19), v1)?;
    let _: i64 = match v20.clone() {
        Adt7::C0(h191, _, _, _, _, _, _) => {
            h191
        }
    };
    let _: bool = match v20.clone() {
        Adt7::C0(_, h192, _, _, _, _, _) => {
            h192
        }
    };
    let _: Str = match v20.clone() {
        Adt7::C0(_, _, h193, _, _, _, _) => {
            h193
        }
    };
    let _: bool = match v20.clone() {
        Adt7::C0(_, _, _, h194, _, _, _) => {
            h194
        }
    };
    let _: u64 = match v20.clone() {
        Adt7::C0(_, _, _, _, h195, _, _) => {
            h195
        }
    };
    let v26: bool = match v20.clone() {
        Adt7::C0(_, _, _, _, _, h196, _) => {
            h196
        }
    };
    let _: bool = match v20 {
        Adt7::C0(_, _, _, _, _, _, h197) => {
            h197
        }
    };
    Ok(v26)
}

pub fn f24(p201: List<Str>) -> R<bool> {
    let m200 = p201;
    {
        let mut m200 = m200;
        loop {
            let step = {
                let v0 = m200;
                let m198 = v0;
                match m198.uncons() {
                    None => {
                        Err::<List<Str>, R<bool>>(Ok(false))
                    }
                    Some((v1, v2)) => {
                        let a199 = f46(v1)?;
                        if bool_not(a199) {
                            Err::<List<Str>, R<bool>>(Ok(true))
                        } else {
                            Ok::<List<Str>, R<bool>>(v2)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m200 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f25(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a202 = v0;
        utf8_encode(a202)
    };
    f47({
        let a203 = v1.clone();
        length_bytes(a203)
    }, v1, 0u64)
}

pub fn f26(v0: Str, v1: Str) -> Str {
    let v2: Bytes = {
        let a204 = v0.clone();
        utf8_encode(a204)
    };
    let v3: Bytes = {
        let a205 = v1;
        utf8_encode(a205)
    };
    let a207 = {
        let a206 = v3.clone();
        length_bytes(a206)
    };
    let a208 = 0u64;
    if nat_eq(a207, a208) {
        v0
    } else {
        f12(v2.clone(), 0u64, f48({
            let a209 = v2.clone();
            length_bytes(a209)
        }, v2.clone(), v3, {
            let a210 = v2;
            length_bytes(a210)
        }))
    }
}

pub fn f27(v0: u64) -> bool {
    let a211 = v0;
    let a212 = 32u64;
    if nat_eq(a211, a212) {
        true
    } else {
        let a213 = 9u64;
        let a214 = v0;
        if nat_le(a213, a214) {
            let a215 = v0;
            let a216 = 13u64;
            nat_le(a215, a216)
        } else {
            false
        }
    }
}

pub fn f28(v0: Bytes, v1: u64) -> R<u64> {
    let m219 = {
        let a217 = v0;
        let a218 = v1;
        index_bytes(a217, a218)
    };
    match m219 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a264 = {
                let a240 = {
                    let a228 = {
                        let a222 = {
                            let a220 = v3;
                            let a221 = 128u8;
                            fixed_u8::bit_and(a220, a221)
                        };
                        let a223 = 128u8;
                        if equal(a222, a223) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a229 = {
                        let a226 = {
                            let a224 = v3;
                            let a225 = 64u8;
                            fixed_u8::bit_and(a224, a225)
                        };
                        let a227 = 64u8;
                        if equal(a226, a227) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a228, a229)?
                };
                let a241 = {
                    let a238 = {
                        let a232 = {
                            let a230 = v3;
                            let a231 = 32u8;
                            fixed_u8::bit_and(a230, a231)
                        };
                        let a233 = 32u8;
                        if equal(a232, a233) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a239 = {
                        let a236 = {
                            let a234 = v3;
                            let a235 = 16u8;
                            fixed_u8::bit_and(a234, a235)
                        };
                        let a237 = 16u8;
                        if equal(a236, a237) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a238, a239)?
                };
                nat_add(a240, a241)?
            };
            let a265 = {
                let a262 = {
                    let a250 = {
                        let a244 = {
                            let a242 = v3;
                            let a243 = 8u8;
                            fixed_u8::bit_and(a242, a243)
                        };
                        let a245 = 8u8;
                        if equal(a244, a245) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a251 = {
                        let a248 = {
                            let a246 = v3;
                            let a247 = 4u8;
                            fixed_u8::bit_and(a246, a247)
                        };
                        let a249 = 4u8;
                        if equal(a248, a249) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a250, a251)?
                };
                let a263 = {
                    let a260 = {
                        let a254 = {
                            let a252 = v3;
                            let a253 = 2u8;
                            fixed_u8::bit_and(a252, a253)
                        };
                        let a255 = 2u8;
                        if equal(a254, a255) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a261 = {
                        let a258 = {
                            let a256 = v3;
                            let a257 = 1u8;
                            fixed_u8::bit_and(a256, a257)
                        };
                        let a259 = 1u8;
                        if equal(a258, a259) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a260, a261)?
                };
                nat_add(a262, a263)?
            };
            nat_add(a264, a265)
        }
    }
}

pub fn f29(p353: List<Str>, p354: Adt2) -> Adt2 {
    let m352 = (p353, p354);
    {
        let mut m352 = m352;
        loop {
            let step = {
                let (v0, v1) = m352;
                let m266 = v0;
                match m266.uncons() {
                    None => {
                        Err::<(List<Str>, Adt2), Adt2>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: Str = match v1.clone() {
                            Adt2::C0(h267, _, _, _, _, _) => {
                                h267
                            }
                        };
                        let v5: i64 = match v1.clone() {
                            Adt2::C0(_, h268, _, _, _, _) => {
                                h268
                            }
                        };
                        let v6: Str = match v1.clone() {
                            Adt2::C0(_, _, h269, _, _, _) => {
                                h269
                            }
                        };
                        let v7: Str = match v1.clone() {
                            Adt2::C0(_, _, _, h270, _, _) => {
                                h270
                            }
                        };
                        let v8: List<Str> = match v1.clone() {
                            Adt2::C0(_, _, _, _, h271, _) => {
                                h271
                            }
                        };
                        let v9: u64 = match v1 {
                            Adt2::C0(_, _, _, _, _, h272) => {
                                h272
                            }
                        };
                        let v10: u64 = v9;
                        let v11: u64 = {
                            let a273 = v10;
                            let a274 = 1u64;
                            if nat_eq(a273, a274) {
                                let a275 = v2.clone();
                                let a276 = Str::lit(":");
                                if equal(a275, a276) {
                                    2u64
                                } else {
                                    0u64
                                }
                            } else {
                                let a277 = v10;
                                let a278 = 2u64;
                                if nat_eq(a277, a278) {
                                    let a279 = v2.clone();
                                    let a280 = Str::lit("<");
                                    if equal(a279, a280) {
                                        3u64
                                    } else {
                                        0u64
                                    }
                                } else {
                                    let a281 = v10;
                                    let a282 = 3u64;
                                    if if nat_eq(a281, a282) {
                                        let a283 = v2.clone();
                                        let a284 = Str::lit("i");
                                        equal(a283, a284)
                                    } else {
                                        false
                                    } {
                                        4u64
                                    } else {
                                        let a285 = v10;
                                        let a286 = 4u64;
                                        if if nat_eq(a285, a286) {
                                            let a287 = v2.clone();
                                            let a288 = Str::lit("m");
                                            equal(a287, a288)
                                        } else {
                                            false
                                        } {
                                            5u64
                                        } else {
                                            let a289 = v10;
                                            let a290 = 5u64;
                                            if if nat_eq(a289, a290) {
                                                let a291 = v2.clone();
                                                let a292 = Str::lit("p");
                                                equal(a291, a292)
                                            } else {
                                                false
                                            } {
                                                6u64
                                            } else {
                                                let a293 = v10;
                                                let a294 = 6u64;
                                                if if nat_eq(a293, a294) {
                                                    let a295 = v2.clone();
                                                    let a296 = Str::lit("l");
                                                    equal(a295, a296)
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
                            let a297 = v10;
                            let a298 = 1u64;
                            if if nat_eq(a297, a298) {
                                let a299 = v11;
                                let a300 = 0u64;
                                nat_eq(a299, a300)
                            } else {
                                false
                            } {
                                let v12: Str = {
                                    let a301 = List::cons(v4, List::cons(Str::lit(":"), List::<Str>::nil()));
                                    let a302 = Str::lit("");
                                    join(a301, a302)
                                };
                                v12
                            } else {
                                v4
                            }
                        };
                        let v23: Adt8 = {
                            let a303 = v10;
                            let a304 = 2u64;
                            if if if nat_eq(a303, a304) {
                                let a305 = v11;
                                let a306 = 0u64;
                                nat_eq(a305, a306)
                            } else {
                                false
                            } {
                                true
                            } else {
                                let a307 = v10;
                                let a308 = 7u64;
                                if nat_eq(a307, a308) {
                                    let a309 = v2.clone();
                                    let a310 = Str::lit(" ");
                                    equal(a309, a310)
                                } else {
                                    false
                                }
                            } {
                                let v14: List<Str> = {
                                    let a311 = v8;
                                    let a312 = List::cons(v13, List::<Str>::nil());
                                    append_list(a311, a312)
                                };
                                let v15: Str = v6;
                                let v16: Str = Str::lit("");
                                Adt8::C0(v15, v16, v14)
                            } else {
                                let v20: Adt1 = {
                                    let a313 = 3u64;
                                    let a314 = v10;
                                    if if nat_le(a313, a314) {
                                        let a315 = v11;
                                        let a316 = 0u64;
                                        nat_eq(a315, a316)
                                    } else {
                                        false
                                    } {
                                        let v17: Str = {
                                            let a317 = List::cons(v13, List::cons(Str::lit("::"), List::<Str>::nil()));
                                            let a318 = Str::lit("");
                                            join(a317, a318)
                                        };
                                        let v18: Str = {
                                            let a319 = List::cons(v17, List::cons(v6, List::<Str>::nil()));
                                            let a320 = Str::lit("");
                                            join(a319, a320)
                                        };
                                        let v19: Str = Str::lit("");
                                        Adt1::C0(v18, v19)
                                    } else {
                                        Adt1::C0(v13, v6)
                                    }
                                };
                                let v21: Str = match v20.clone() {
                                    Adt1::C0(h321, _) => {
                                        h321
                                    }
                                };
                                let v22: Str = match v20 {
                                    Adt1::C0(_, h322) => {
                                        h322
                                    }
                                };
                                Adt8::C0(v21, v22, v8)
                            }
                        };
                        let v24: Str = match v23.clone() {
                            Adt8::C0(h323, _, _) => {
                                h323
                            }
                        };
                        let v25: Str = match v23.clone() {
                            Adt8::C0(_, h324, _) => {
                                h324
                            }
                        };
                        let v26: List<Str> = match v23 {
                            Adt8::C0(_, _, h325) => {
                                h325
                            }
                        };
                        let v36: Adt9 = {
                            let a326 = 3u64;
                            let a327 = v11;
                            if nat_le(a326, a327) {
                                let v27: Str = {
                                    let a328 = List::cons(v25, List::cons(v2.clone(), List::<Str>::nil()));
                                    let a329 = Str::lit("");
                                    join(a328, a329)
                                };
                                Adt9::C0(v24, v27, v11)
                            } else {
                                let v33: Adt10 = {
                                    let a330 = v11;
                                    let a331 = 0u64;
                                    if nat_eq(a330, a331) {
                                        let v30: Adt10 = {
                                            let a332 = v2.clone();
                                            let a333 = Str::lit(":");
                                            if if equal(a332, a333) {
                                                let a334 = v5;
                                                let a335 = 0i64;
                                                equal(a334, a335)
                                            } else {
                                                false
                                            } {
                                                let v28: u64 = 1u64;
                                                Adt10::C0(v24, v28)
                                            } else {
                                                let v29: Str = {
                                                    let a336 = List::cons(v24, List::cons(v2.clone(), List::<Str>::nil()));
                                                    let a337 = Str::lit("");
                                                    join(a336, a337)
                                                };
                                                Adt10::C0(v29, v11)
                                            }
                                        };
                                        let v31: Str = match v30.clone() {
                                            Adt10::C0(h338, _) => {
                                                h338
                                            }
                                        };
                                        let v32: u64 = match v30 {
                                            Adt10::C0(_, h339) => {
                                                h339
                                            }
                                        };
                                        Adt10::C0(v31, v32)
                                    } else {
                                        Adt10::C0(v24, v11)
                                    }
                                };
                                let v34: Str = match v33.clone() {
                                    Adt10::C0(h340, _) => {
                                        h340
                                    }
                                };
                                let v35: u64 = match v33 {
                                    Adt10::C0(_, h341) => {
                                        h341
                                    }
                                };
                                Adt9::C0(v34, v25, v35)
                            }
                        };
                        let v37: Str = match v36.clone() {
                            Adt9::C0(h342, _, _) => {
                                h342
                            }
                        };
                        let v38: Str = match v36.clone() {
                            Adt9::C0(_, h343, _) => {
                                h343
                            }
                        };
                        let v39: u64 = match v36 {
                            Adt9::C0(_, _, h344) => {
                                h344
                            }
                        };
                        let v43: i64 = {
                            let a345 = v2.clone();
                            let a346 = Str::lit("<");
                            if equal(a345, a346) {
                                let v40: i64 = f49(v5);
                                v40
                            } else {
                                let v42: i64 = {
                                    let a347 = v2.clone();
                                    let a348 = Str::lit(">");
                                    if if equal(a347, a348) {
                                        let a351 = {
                                            let a349 = v7;
                                            let a350 = Str::lit("-");
                                            equal(a349, a350)
                                        };
                                        bool_not(a351)
                                    } else {
                                        false
                                    } {
                                        let v41: i64 = f50(v5);
                                        v41
                                    } else {
                                        v5
                                    }
                                };
                                v42
                            }
                        };
                        let v44: Str = v2;
                        Ok::<(List<Str>, Adt2), Adt2>((v3, Adt2::C0(v37, v43, v38, v44, v26, v39)))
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

pub fn f30(p361: List<Str>, p362: Adt4) -> Adt4 {
    let m360 = (p361, p362);
    {
        let mut m360 = m360;
        loop {
            let step = {
                let (v0, v1) = m360;
                let m355 = v0;
                match m355.uncons() {
                    None => {
                        Err::<(List<Str>, Adt4), Adt4>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = match v1.clone() {
                            Adt4::C0(h356, _) => {
                                h356
                            }
                        };
                        let v5: Str = match v1 {
                            Adt4::C0(_, h357) => {
                                h357
                            }
                        };
                        let v6: Str = f51(v5.clone(), v2);
                        let v7: List<Str> = {
                            let a358 = v4;
                            let a359 = List::cons(f52(v5, v6.clone()), List::<Str>::nil());
                            append_list(a358, a359)
                        };
                        let v8: Str = f53(v6);
                        Ok::<(List<Str>, Adt4), Adt4>((v3, Adt4::C0(v7, v8)))
                    }
                }
            };
            match step {
                Ok(next) => { m360 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f31(v0: Str, v1: u64, v2: u64) -> Str {
    f12({
        let a363 = v0;
        utf8_encode(a363)
    }, v1, v2)
}

pub fn f32(v0: Str) -> u64 {
    let a365 = {
        let a364 = v0;
        utf8_encode(a364)
    };
    length_bytes(a365)
}

pub fn f33(v0: Str, v1: Str) -> bool {
    let v2: Bytes = {
        let a366 = v0;
        utf8_encode(a366)
    };
    let v3: Bytes = {
        let a367 = v1;
        utf8_encode(a367)
    };
    let v4: u64 = {
        let a368 = v2.clone();
        length_bytes(a368)
    };
    let v5: u64 = {
        let a369 = v3.clone();
        length_bytes(a369)
    };
    let a370 = v5;
    let a371 = v4;
    if nat_le(a370, a371) {
        f10(v2, {
            let a372 = v4;
            let a373 = v5;
            nat_sub(a372, a373)
        }, v3)
    } else {
        false
    }
}

pub fn f34(p382: List<Str>, p383: Adt5) -> Adt5 {
    let m381 = (p382, p383);
    {
        let mut m381 = m381;
        loop {
            let step = {
                let (v0, v1) = m381;
                let m374 = v0;
                match m374.uncons() {
                    None => {
                        Err::<(List<Str>, Adt5), Adt5>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<bool> = match v1.clone() {
                            Adt5::C0(h375, _) => {
                                h375
                            }
                        };
                        let v5: bool = match v1 {
                            Adt5::C0(_, h376) => {
                                h376
                            }
                        };
                        let v6: bool = if v5 {
                            true
                        } else {
                            let a377 = v2;
                            let a378 = Str::lit("'");
                            equal(a377, a378)
                        };
                        let v7: List<bool> = {
                            let a379 = v4;
                            let a380 = List::cons(v6, List::<bool>::nil());
                            append_list(a379, a380)
                        };
                        Ok::<(List<Str>, Adt5), Adt5>((v3, Adt5::C0(v7, v6)))
                    }
                }
            };
            match step {
                Ok(next) => { m381 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f35(v0: List<Str>) -> List<Str> {
    let m384 = v0;
    match m384.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            let a385 = f35(v2);
            let a386 = List::cons(v1, List::<Str>::nil());
            append_list(a385, a386)
        }
    }
}

pub fn f36(v0: List<bool>) -> List<bool> {
    let m387 = v0;
    match m387.uncons() {
        None => {
            List::<bool>::nil()
        }
        Some((v1, v2)) => {
            let a388 = f36(v2);
            let a389 = List::cons(v1, List::<bool>::nil());
            append_list(a388, a389)
        }
    }
}

pub fn f37(v0: List<Str>) -> List<Option<Str>> {
    let m390 = v0;
    match m390.uncons() {
        None => {
            List::<Option<Str>>::nil()
        }
        Some((v1, v2)) => {
            List::cons(Some(v1), f37(v2))
        }
    }
}

pub fn f38(v0: List<Str>, v1: u64) -> List<Str> {
    let m391 = v0;
    match m391.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            let a392 = v1;
            let a393 = 0u64;
            if nat_eq(a392, a393) {
                List::cons(v2, f38(v3, v1))
            } else {
                f38(v3, {
                    let a394 = v1;
                    let a395 = 1u64;
                    nat_sub(a394, a395)
                })
            }
        }
    }
}

pub fn f39(v0: List<Str>) -> List<Option<Str>> {
    let m396 = v0;
    match m396.uncons() {
        None => {
            List::<Option<Str>>::nil()
        }
        Some((v1, v2)) => {
            List::cons(Some(v1), f39(v2))
        }
    }
}

pub fn f40(v0: List<Str>, v1: u64) -> List<Str> {
    let m397 = v0;
    match m397.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            let a398 = v1;
            let a399 = 0u64;
            if nat_eq(a398, a399) {
                List::cons(v2, f40(v3, v1))
            } else {
                f40(v3, {
                    let a400 = v1;
                    let a401 = 1u64;
                    nat_sub(a400, a401)
                })
            }
        }
    }
}

pub fn f41(v0: List<bool>, v1: u64) -> List<bool> {
    let m402 = v0;
    match m402.uncons() {
        None => {
            List::<bool>::nil()
        }
        Some((v2, v3)) => {
            let a403 = v1;
            let a404 = 0u64;
            if nat_eq(a403, a404) {
                List::cons(v2, f41(v3, v1))
            } else {
                f41(v3, {
                    let a405 = v1;
                    let a406 = 1u64;
                    nat_sub(a405, a406)
                })
            }
        }
    }
}

pub fn f42(p507: List<Adt11>, p508: Adt7, v2: Str) -> R<Adt7> {
    let m506 = (p507, p508);
    {
        let mut m506 = m506;
        loop {
            let step = {
                let (v0, v1) = m506;
                let m407 = v0;
                match m407.uncons() {
                    None => {
                        Err::<(List<Adt11>, Adt7), R<Adt7>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        let v5: i64 = match v1.clone() {
                            Adt7::C0(h408, _, _, _, _, _, _) => {
                                h408
                            }
                        };
                        let v6: bool = match v1.clone() {
                            Adt7::C0(_, h409, _, _, _, _, _) => {
                                h409
                            }
                        };
                        let v7: Str = match v1.clone() {
                            Adt7::C0(_, _, h410, _, _, _, _) => {
                                h410
                            }
                        };
                        let v8: bool = match v1.clone() {
                            Adt7::C0(_, _, _, h411, _, _, _) => {
                                h411
                            }
                        };
                        let v9: u64 = match v1.clone() {
                            Adt7::C0(_, _, _, _, h412, _, _) => {
                                h412
                            }
                        };
                        let v10: bool = match v1.clone() {
                            Adt7::C0(_, _, _, _, _, h413, _) => {
                                h413
                            }
                        };
                        let v11: bool = match v1 {
                            Adt7::C0(_, _, _, _, _, _, h414) => {
                                h414
                            }
                        };
                        let v12: Adt12 = match v3.clone() {
                            Adt11::C0(h415, _) => {
                                h415
                            }
                        };
                        let v13: Adt13 = match v12.clone() {
                            Adt12::C0(h416, _) => {
                                h416
                            }
                        };
                        let v14: Str = match v13.clone() {
                            Adt13::C0(h417, _) => {
                                h417
                            }
                        };
                        let v15: Option<Str> = match v13 {
                            Adt13::C0(_, h418) => {
                                h418
                            }
                        };
                        let v16: Option<Str> = match v12 {
                            Adt12::C0(_, h419) => {
                                h419
                            }
                        };
                        let v17: bool = match v3 {
                            Adt11::C0(_, h420) => {
                                h420
                            }
                        };
                        let v18: Str = v14;
                        let v19: bool = {
                            let a421 = v18.clone();
                            let a422 = Str::lit("'");
                            if equal(a421, a422) {
                                let a423 = v8;
                                bool_not(a423)
                            } else {
                                false
                            }
                        };
                        let v86: Adt7 = {
                            let a424 = 0u64;
                            let a425 = v9;
                            if nat_lt(a424, a425) {
                                let v20: u64 = {
                                    let a426 = v9;
                                    let a427 = 2u64;
                                    if nat_eq(a426, a427) {
                                        1u64
                                    } else {
                                        0u64
                                    }
                                };
                                Adt7::C0(v5, v6, v7, v8, v20, v10, v11)
                            } else {
                                let v78: Adt7 = if v11 {
                                    let v21: bool = {
                                        let a430 = {
                                            let a428 = v18;
                                            let a429 = Str::lit("'");
                                            equal(a428, a429)
                                        };
                                        bool_not(a430)
                                    };
                                    Adt7::C0(v5, v6, v7, v8, v9, v10, v21)
                                } else {
                                    let v70: Adt7 = if if if if v19 {
                                        f54(v15.clone())
                                    } else {
                                        false
                                    } {
                                        f55(v16.clone())?
                                    } else {
                                        false
                                    } {
                                        v17
                                    } else {
                                        false
                                    } {
                                        let v22: u64 = 2u64;
                                        let v23: bool = true;
                                        let v24: Str = Str::lit("'");
                                        Adt7::C0(v5, v6, v24, v8, v22, v10, v23)
                                    } else {
                                        let v63: Adt14 = if if if if v19 {
                                            f56(v15.clone())
                                        } else {
                                            false
                                        } {
                                            f57(v15)
                                        } else {
                                            false
                                        } {
                                            f58(v16)
                                        } else {
                                            false
                                        } {
                                            let v25: u64 = 2u64;
                                            let v26: Str = Str::lit("'");
                                            Adt14::C0(v5, v6, v26, v8, v25, v10)
                                        } else {
                                            let v57: Adt15 = if v8 {
                                                let v34: Adt16 = if v6 {
                                                    let v27: bool = false;
                                                    Adt16::C0(v27, v8)
                                                } else {
                                                    let v31: Adt16 = {
                                                        let a431 = v18.clone();
                                                        let a432 = Str::lit("\\");
                                                        if equal(a431, a432) {
                                                            let v28: bool = true;
                                                            Adt16::C0(v28, v8)
                                                        } else {
                                                            let v30: bool = {
                                                                let a433 = v18.clone();
                                                                let a434 = Str::lit("\"");
                                                                if equal(a433, a434) {
                                                                    let v29: bool = false;
                                                                    v29
                                                                } else {
                                                                    v8
                                                                }
                                                            };
                                                            Adt16::C0(v6, v30)
                                                        }
                                                    };
                                                    let v32: bool = match v31.clone() {
                                                        Adt16::C0(h435, _) => {
                                                            h435
                                                        }
                                                    };
                                                    let v33: bool = match v31 {
                                                        Adt16::C0(_, h436) => {
                                                            h436
                                                        }
                                                    };
                                                    Adt16::C0(v32, v33)
                                                };
                                                let v35: bool = match v34.clone() {
                                                    Adt16::C0(h437, _) => {
                                                        h437
                                                    }
                                                };
                                                let v36: bool = match v34 {
                                                    Adt16::C0(_, h438) => {
                                                        h438
                                                    }
                                                };
                                                let v37: Str = v18;
                                                Adt15::C0(v5, v35, v37, v36, v10)
                                            } else {
                                                let v52: Adt17 = {
                                                    let a439 = v18.clone();
                                                    let a440 = Str::lit("\"");
                                                    if equal(a439, a440) {
                                                        let v38: bool = true;
                                                        Adt17::C0(v5, v38, v10)
                                                    } else {
                                                        let v49: Adt18 = {
                                                            let a441 = v18.clone();
                                                            let a442 = Str::lit("(");
                                                            if if if if equal(a441, a442) {
                                                                true
                                                            } else {
                                                                let a443 = v18.clone();
                                                                let a444 = Str::lit("[");
                                                                equal(a443, a444)
                                                            } {
                                                                true
                                                            } else {
                                                                let a445 = v18.clone();
                                                                let a446 = Str::lit("{");
                                                                equal(a445, a446)
                                                            } {
                                                                true
                                                            } else {
                                                                let a447 = v18.clone();
                                                                let a448 = Str::lit("<");
                                                                equal(a447, a448)
                                                            } {
                                                                let v39: i64 = f59(v5);
                                                                Adt18::C0(v39, v10)
                                                            } else {
                                                                let v46: Adt18 = {
                                                                    let a449 = v18.clone();
                                                                    let a450 = Str::lit(">");
                                                                    if if equal(a449, a450) {
                                                                        let a451 = v7;
                                                                        let a452 = Str::lit("-");
                                                                        equal(a451, a452)
                                                                    } else {
                                                                        false
                                                                    } {
                                                                        Adt18::C0(v5, v10)
                                                                    } else {
                                                                        let v43: Adt18 = {
                                                                            let a453 = v18.clone();
                                                                            let a454 = Str::lit(")");
                                                                            if if if if equal(a453, a454) {
                                                                                true
                                                                            } else {
                                                                                let a455 = v18.clone();
                                                                                let a456 = Str::lit("]");
                                                                                equal(a455, a456)
                                                                            } {
                                                                                true
                                                                            } else {
                                                                                let a457 = v18.clone();
                                                                                let a458 = Str::lit("}");
                                                                                equal(a457, a458)
                                                                            } {
                                                                                true
                                                                            } else {
                                                                                let a459 = v18.clone();
                                                                                let a460 = Str::lit(">");
                                                                                equal(a459, a460)
                                                                            } {
                                                                                let v40: i64 = f60(v5);
                                                                                Adt18::C0(v40, v10)
                                                                            } else {
                                                                                let v42: bool = {
                                                                                    let a461 = v18.clone();
                                                                                    let a462 = v2.clone();
                                                                                    if if equal(a461, a462) {
                                                                                        let a463 = v5;
                                                                                        let a464 = 0i64;
                                                                                        equal(a463, a464)
                                                                                    } else {
                                                                                        false
                                                                                    } {
                                                                                        let v41: bool = true;
                                                                                        v41
                                                                                    } else {
                                                                                        v10
                                                                                    }
                                                                                };
                                                                                Adt18::C0(v5, v42)
                                                                            }
                                                                        };
                                                                        let v44: i64 = match v43.clone() {
                                                                            Adt18::C0(h465, _) => {
                                                                                h465
                                                                            }
                                                                        };
                                                                        let v45: bool = match v43 {
                                                                            Adt18::C0(_, h466) => {
                                                                                h466
                                                                            }
                                                                        };
                                                                        Adt18::C0(v44, v45)
                                                                    }
                                                                };
                                                                let v47: i64 = match v46.clone() {
                                                                    Adt18::C0(h467, _) => {
                                                                        h467
                                                                    }
                                                                };
                                                                let v48: bool = match v46 {
                                                                    Adt18::C0(_, h468) => {
                                                                        h468
                                                                    }
                                                                };
                                                                Adt18::C0(v47, v48)
                                                            }
                                                        };
                                                        let v50: i64 = match v49.clone() {
                                                            Adt18::C0(h469, _) => {
                                                                h469
                                                            }
                                                        };
                                                        let v51: bool = match v49 {
                                                            Adt18::C0(_, h470) => {
                                                                h470
                                                            }
                                                        };
                                                        Adt17::C0(v50, v8, v51)
                                                    }
                                                };
                                                let v53: i64 = match v52.clone() {
                                                    Adt17::C0(h471, _, _) => {
                                                        h471
                                                    }
                                                };
                                                let v54: bool = match v52.clone() {
                                                    Adt17::C0(_, h472, _) => {
                                                        h472
                                                    }
                                                };
                                                let v55: bool = match v52 {
                                                    Adt17::C0(_, _, h473) => {
                                                        h473
                                                    }
                                                };
                                                let v56: Str = v18;
                                                Adt15::C0(v53, v6, v56, v54, v55)
                                            };
                                            let v58: i64 = match v57.clone() {
                                                Adt15::C0(h474, _, _, _, _) => {
                                                    h474
                                                }
                                            };
                                            let v59: bool = match v57.clone() {
                                                Adt15::C0(_, h475, _, _, _) => {
                                                    h475
                                                }
                                            };
                                            let v60: Str = match v57.clone() {
                                                Adt15::C0(_, _, h476, _, _) => {
                                                    h476
                                                }
                                            };
                                            let v61: bool = match v57.clone() {
                                                Adt15::C0(_, _, _, h477, _) => {
                                                    h477
                                                }
                                            };
                                            let v62: bool = match v57 {
                                                Adt15::C0(_, _, _, _, h478) => {
                                                    h478
                                                }
                                            };
                                            Adt14::C0(v58, v59, v60, v61, v9, v62)
                                        };
                                        let v64: i64 = match v63.clone() {
                                            Adt14::C0(h479, _, _, _, _, _) => {
                                                h479
                                            }
                                        };
                                        let v65: bool = match v63.clone() {
                                            Adt14::C0(_, h480, _, _, _, _) => {
                                                h480
                                            }
                                        };
                                        let v66: Str = match v63.clone() {
                                            Adt14::C0(_, _, h481, _, _, _) => {
                                                h481
                                            }
                                        };
                                        let v67: bool = match v63.clone() {
                                            Adt14::C0(_, _, _, h482, _, _) => {
                                                h482
                                            }
                                        };
                                        let v68: u64 = match v63.clone() {
                                            Adt14::C0(_, _, _, _, h483, _) => {
                                                h483
                                            }
                                        };
                                        let v69: bool = match v63 {
                                            Adt14::C0(_, _, _, _, _, h484) => {
                                                h484
                                            }
                                        };
                                        Adt7::C0(v64, v65, v66, v67, v68, v69, v11)
                                    };
                                    let v71: i64 = match v70.clone() {
                                        Adt7::C0(h485, _, _, _, _, _, _) => {
                                            h485
                                        }
                                    };
                                    let v72: bool = match v70.clone() {
                                        Adt7::C0(_, h486, _, _, _, _, _) => {
                                            h486
                                        }
                                    };
                                    let v73: Str = match v70.clone() {
                                        Adt7::C0(_, _, h487, _, _, _, _) => {
                                            h487
                                        }
                                    };
                                    let v74: bool = match v70.clone() {
                                        Adt7::C0(_, _, _, h488, _, _, _) => {
                                            h488
                                        }
                                    };
                                    let v75: u64 = match v70.clone() {
                                        Adt7::C0(_, _, _, _, h489, _, _) => {
                                            h489
                                        }
                                    };
                                    let v76: bool = match v70.clone() {
                                        Adt7::C0(_, _, _, _, _, h490, _) => {
                                            h490
                                        }
                                    };
                                    let v77: bool = match v70 {
                                        Adt7::C0(_, _, _, _, _, _, h491) => {
                                            h491
                                        }
                                    };
                                    Adt7::C0(v71, v72, v73, v74, v75, v76, v77)
                                };
                                let v79: i64 = match v78.clone() {
                                    Adt7::C0(h492, _, _, _, _, _, _) => {
                                        h492
                                    }
                                };
                                let v80: bool = match v78.clone() {
                                    Adt7::C0(_, h493, _, _, _, _, _) => {
                                        h493
                                    }
                                };
                                let v81: Str = match v78.clone() {
                                    Adt7::C0(_, _, h494, _, _, _, _) => {
                                        h494
                                    }
                                };
                                let v82: bool = match v78.clone() {
                                    Adt7::C0(_, _, _, h495, _, _, _) => {
                                        h495
                                    }
                                };
                                let v83: u64 = match v78.clone() {
                                    Adt7::C0(_, _, _, _, h496, _, _) => {
                                        h496
                                    }
                                };
                                let v84: bool = match v78.clone() {
                                    Adt7::C0(_, _, _, _, _, h497, _) => {
                                        h497
                                    }
                                };
                                let v85: bool = match v78 {
                                    Adt7::C0(_, _, _, _, _, _, h498) => {
                                        h498
                                    }
                                };
                                Adt7::C0(v79, v80, v81, v82, v83, v84, v85)
                            }
                        };
                        let v87: i64 = match v86.clone() {
                            Adt7::C0(h499, _, _, _, _, _, _) => {
                                h499
                            }
                        };
                        let v88: bool = match v86.clone() {
                            Adt7::C0(_, h500, _, _, _, _, _) => {
                                h500
                            }
                        };
                        let v89: Str = match v86.clone() {
                            Adt7::C0(_, _, h501, _, _, _, _) => {
                                h501
                            }
                        };
                        let v90: bool = match v86.clone() {
                            Adt7::C0(_, _, _, h502, _, _, _) => {
                                h502
                            }
                        };
                        let v91: u64 = match v86.clone() {
                            Adt7::C0(_, _, _, _, h503, _, _) => {
                                h503
                            }
                        };
                        let v92: bool = match v86.clone() {
                            Adt7::C0(_, _, _, _, _, h504, _) => {
                                h504
                            }
                        };
                        let v93: bool = match v86 {
                            Adt7::C0(_, _, _, _, _, _, h505) => {
                                h505
                            }
                        };
                        Ok::<(List<Adt11>, Adt7), R<Adt7>>((v4, Adt7::C0(v87, v88, v89, v90, v91, v92, v93)))
                    }
                }
            };
            match step {
                Ok(next) => { m506 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f43(v0: List<Adt12>, v1: List<bool>) -> List<Adt11> {
    let m509 = v0;
    match m509.uncons() {
        None => {
            List::<Adt11>::nil()
        }
        Some((v2, v3)) => {
            let m510 = v1;
            match m510.uncons() {
                None => {
                    List::<Adt11>::nil()
                }
                Some((v4, v5)) => {
                    List::cons(Adt11::C0(v2, v4), f43(v3, v5))
                }
            }
        }
    }
}

pub fn f44(v0: List<Adt13>, v1: List<Option<Str>>) -> List<Adt12> {
    let m511 = v0;
    match m511.uncons() {
        None => {
            List::<Adt12>::nil()
        }
        Some((v2, v3)) => {
            let m512 = v1;
            match m512.uncons() {
                None => {
                    List::<Adt12>::nil()
                }
                Some((v4, v5)) => {
                    List::cons(Adt12::C0(v2, v4), f44(v3, v5))
                }
            }
        }
    }
}

pub fn f45(v0: List<Str>, v1: List<Option<Str>>) -> List<Adt13> {
    let m513 = v0;
    match m513.uncons() {
        None => {
            List::<Adt13>::nil()
        }
        Some((v2, v3)) => {
            let m514 = v1;
            match m514.uncons() {
                None => {
                    List::<Adt13>::nil()
                }
                Some((v4, v5)) => {
                    List::cons(Adt13::C0(v2, v4), f45(v3, v5))
                }
            }
        }
    }
}

pub fn f46(v0: Str) -> R<bool> {
    let a518 = {
        let a516 = f19({
            let a515 = v0;
            utf8_encode(a515)
        }, 0u64)?;
        let a517 = 0u64;
        nat_eq(a516, a517)
    };
    Ok(bool_not(a518))
}

pub fn f47(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m519 = v0;
    if m519 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m519 - 1;
        let a521 = {
            let a520 = v1.clone();
            length_bytes(a520)
        };
        let a522 = v2;
        if nat_le(a521, a522) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f61(f28(v1.clone(), v2)?);
            Ok(List::cons(f12(v1.clone(), v2, {
                let a523 = v2;
                let a524 = v4;
                nat_add(a523, a524)?
            }), f47(v3, v1, {
                let a525 = v2;
                let a526 = v4;
                nat_add(a525, a526)?
            })?))
        }
    }
}

pub fn f48(p538: u64, v1: Bytes, v2: Bytes, p539: u64) -> u64 {
    let m537 = (p538, p539);
    {
        let mut m537 = m537;
        loop {
            let step = {
                let (v0, v3) = m537;
                let m527 = v0;
                if m527 == 0 {
                    Err::<(u64, u64), u64>(v3)
                } else {
                    let v4 = m527 - 1;
                    let a529 = {
                        let a528 = v2.clone();
                        length_bytes(a528)
                    };
                    let a530 = v3;
                    if if nat_le(a529, a530) {
                        f10(v1.clone(), {
                            let a532 = v3;
                            let a533 = {
                                let a531 = v2.clone();
                                length_bytes(a531)
                            };
                            nat_sub(a532, a533)
                        }, v2.clone())
                    } else {
                        false
                    } {
                        Ok::<(u64, u64), u64>((v4, {
                            let a535 = v3;
                            let a536 = {
                                let a534 = v2.clone();
                                length_bytes(a534)
                            };
                            nat_sub(a535, a536)
                        }))
                    } else {
                        Err::<(u64, u64), u64>(v3)
                    }
                }
            };
            match step {
                Ok(next) => { m537 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f49(v0: i64) -> i64 {
    let m542 = {
        let a540 = v0;
        let a541 = 1i64;
        fixed_i64::checked_add(a540, a541)
    };
    match m542 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f50(v0: i64) -> i64 {
    let m545 = {
        let a543 = v0;
        let a544 = 1i64;
        fixed_i64::checked_sub(a543, a544)
    };
    match m545 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f51(v0: Str, v1: Str) -> Str {
    let m546 = f16(v0, v1);
    match m546 {
        None => {
            Str::lit("")
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f52(v0: Str, v1: Str) -> Str {
    let m547 = f22(v0, v1);
    match m547 {
        None => {
            Str::lit("")
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f53(v0: Str) -> Str {
    let m548 = f16(v0.clone(), Str::lit("::"));
    match m548 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f54(v0: Option<Str>) -> bool {
    let m549 = v0;
    match m549 {
        None => {
            let m550 = Some(Str::lit("\\"));
            match m550 {
                None => {
                    true
                }
                Some(_) => {
                    false
                }
            }
        }
        Some(v2) => {
            let m551 = Some(Str::lit("\\"));
            match m551 {
                None => {
                    false
                }
                Some(v3) => {
                    let a552 = v2;
                    let a553 = v3;
                    equal(a552, a553)
                }
            }
        }
    }
}

pub fn f55(v0: Option<Str>) -> R<bool> {
    let m554 = v0;
    match m554 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            f62(v1)
        }
    }
}

pub fn f56(v0: Option<Str>) -> bool {
    let m555 = v0;
    match m555 {
        None => {
            false
        }
        Some(_) => {
            true
        }
    }
}

pub fn f57(v0: Option<Str>) -> bool {
    let m556 = v0;
    match m556 {
        None => {
            let m557 = Some(Str::lit("\\"));
            match m557 {
                None => {
                    false
                }
                Some(_) => {
                    true
                }
            }
        }
        Some(v2) => {
            let m558 = Some(Str::lit("\\"));
            match m558 {
                None => {
                    true
                }
                Some(v3) => {
                    let a561 = {
                        let a559 = v2;
                        let a560 = v3;
                        equal(a559, a560)
                    };
                    bool_not(a561)
                }
            }
        }
    }
}

pub fn f58(v0: Option<Str>) -> bool {
    let m562 = v0;
    match m562 {
        None => {
            let m563 = Some(Str::lit("'"));
            match m563 {
                None => {
                    true
                }
                Some(_) => {
                    false
                }
            }
        }
        Some(v2) => {
            let m564 = Some(Str::lit("'"));
            match m564 {
                None => {
                    false
                }
                Some(v3) => {
                    let a565 = v2;
                    let a566 = v3;
                    equal(a565, a566)
                }
            }
        }
    }
}

pub fn f59(v0: i64) -> i64 {
    let m569 = {
        let a567 = v0;
        let a568 = 1i64;
        fixed_i64::checked_add(a567, a568)
    };
    match m569 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f60(v0: i64) -> i64 {
    let m572 = {
        let a570 = v0;
        let a571 = 1i64;
        fixed_i64::checked_sub(a570, a571)
    };
    match m572 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f61(v0: u64) -> u64 {
    let a573 = v0;
    let a574 = 128u64;
    if nat_lt(a573, a574) {
        1u64
    } else {
        let a575 = v0;
        let a576 = 224u64;
        if nat_lt(a575, a576) {
            2u64
        } else {
            let a577 = v0;
            let a578 = 240u64;
            if nat_lt(a577, a578) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f62(v0: Str) -> R<bool> {
    let a579 = f63(v0)?;
    let a580 = 128u64;
    Ok(nat_lt(a579, a580))
}

pub fn f63(v0: Str) -> R<u64> {
    f28({
        let a581 = v0;
        utf8_encode(a581)
    }, 0u64)
}

pub fn run(p0: Str) -> R<Option<Adt0>> {
    f0(p0)
}
