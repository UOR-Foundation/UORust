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
    C0(Str, Str),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(Str, i64, Str, Str, List<Str>, u64),
}

#[derive(Clone)]
pub enum Adt2 {
    C0(Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt3 {
    C0(List<Str>, Str),
}

#[derive(Clone)]
pub enum Adt4 {
    C0(List<bool>, bool),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(bool, bool, bool),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(i64, bool, Str, bool, u64, bool, bool),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(Str, Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(Str, Str, u64),
}

#[derive(Clone)]
pub enum Adt9 {
    C0(Str, u64),
}

#[derive(Clone)]
pub enum Adt10 {
    C0(Adt11, bool),
}

#[derive(Clone)]
pub enum Adt11 {
    C0(Adt12, Option<Str>),
}

#[derive(Clone)]
pub enum Adt12 {
    C0(Str, Option<Str>),
}

#[derive(Clone)]
pub enum Adt13 {
    C0(i64, bool, Str, bool, u64, bool),
}

#[derive(Clone)]
pub enum Adt14 {
    C0(i64, bool, Str, bool, bool),
}

#[derive(Clone)]
pub enum Adt15 {
    C0(bool, bool),
}

#[derive(Clone)]
pub enum Adt16 {
    C0(i64, bool, bool),
}

#[derive(Clone)]
pub enum Adt17 {
    C0(i64, bool),
}

pub fn f0(v0: Str) -> R<Option<Adt0>> {
    let v1: Str = f1(v0)?;
    let m6 = {
        let a4 = f2(v1.clone())?;
        let a5 = {
            let a2 = {
                let a1 = f2(v1)?;
                length_list(a1)
            };
            let a3 = 1u64;
            nat_sub(a2, a3)
        };
        index_list(a4, a5)
    };
    match m6 {
        None => {
            Ok(None::<Adt0>)
        }
        Some(v2) => {
            let m7 = f3(v2)?;
            match m7 {
                None => {
                    Ok(None::<Adt0>)
                }
                Some(v3) => {
                    let v4: Adt0 = v3;
                    let v5: Str = match v4.clone() {
                        Adt0::C0(h8, _) => {
                            h8
                        }
                    };
                    let v6: Str = match v4 {
                        Adt0::C0(_, h9) => {
                            h9
                        }
                    };
                    let m10 = f4(v6, Str::lit(">"));
                    match m10 {
                        None => {
                            Ok(None::<Adt0>)
                        }
                        Some(v7) => {
                            let v8: bool = {
                                let a11 = f5(v7.clone(), Str::lit(","))?;
                                if bool_not(a11) {
                                    f6(f7(v7.clone())?)?
                                } else {
                                    false
                                }
                            };
                            if v8 {
                                Ok(Some(Adt0::C0(f8(v5, Str::lit("::")), v7)))
                            } else {
                                Ok(None::<Adt0>)
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f1(v0: Str) -> R<Str> {
    f9(f10(v0)?)
}

pub fn f2(v0: Str) -> R<List<Str>> {
    let v1: List<Str> = List::<Str>::nil();
    let v2: Adt0 = Adt0::C0(Str::lit(""), Str::lit(""));
    let v3: Str = match v2.clone() {
        Adt0::C0(h12, _) => {
            h12
        }
    };
    let v4: Str = match v2 {
        Adt0::C0(_, h13) => {
            h13
        }
    };
    let v5: i64 = 0i64;
    let v6: Str = Str::lit(" ");
    let v7: u64 = 0u64;
    let v8: Adt1 = f11(f7(v0.clone())?, Adt1::C0(v3, v5, v4, v6, v1, v7));
    let v9: Str = match v8.clone() {
        Adt1::C0(h14, _, _, _, _, _) => {
            h14
        }
    };
    let _: i64 = match v8.clone() {
        Adt1::C0(_, h15, _, _, _, _) => {
            h15
        }
    };
    let v11: Str = match v8.clone() {
        Adt1::C0(_, _, h16, _, _, _) => {
            h16
        }
    };
    let _: Str = match v8.clone() {
        Adt1::C0(_, _, _, h17, _, _) => {
            h17
        }
    };
    let v13: List<Str> = match v8.clone() {
        Adt1::C0(_, _, _, _, h18, _) => {
            h18
        }
    };
    let v14: u64 = match v8 {
        Adt1::C0(_, _, _, _, _, h19) => {
            h19
        }
    };
    let v16: Str = {
        let a20 = v14;
        let a21 = 1u64;
        if nat_eq(a20, a21) {
            let v15: Str = {
                let a22 = List::cons(v9, List::cons(Str::lit(":"), List::<Str>::nil()));
                let a23 = Str::lit("");
                join(a22, a23)
            };
            v15
        } else {
            v9
        }
    };
    let v22: Adt2 = {
        let a24 = v14;
        let a25 = 2u64;
        if nat_eq(a24, a25) {
            let v17: List<Str> = {
                let a26 = v13;
                let a27 = List::cons(v16, List::<Str>::nil());
                append_list(a26, a27)
            };
            let v18: Str = Str::lit("");
            Adt2::C0(v18, v17)
        } else {
            let v21: Str = {
                let a28 = 3u64;
                let a29 = v14;
                if nat_le(a28, a29) {
                    let v19: Str = {
                        let a30 = List::cons(v16, List::cons(Str::lit("::"), List::<Str>::nil()));
                        let a31 = Str::lit("");
                        join(a30, a31)
                    };
                    let v20: Str = {
                        let a32 = List::cons(v19, List::cons(v11, List::<Str>::nil()));
                        let a33 = Str::lit("");
                        join(a32, a33)
                    };
                    v20
                } else {
                    v16
                }
            };
            Adt2::C0(v21, v13)
        }
    };
    let v23: Str = match v22.clone() {
        Adt2::C0(h34, _) => {
            h34
        }
    };
    let v24: List<Str> = match v22 {
        Adt2::C0(_, h35) => {
            h35
        }
    };
    let v25: List<Str> = {
        let a36 = v24;
        let a37 = List::cons(v23, List::<Str>::nil());
        append_list(a36, a37)
    };
    let v26: List<Str> = List::<Str>::nil();
    let v27: Str = v0;
    let v28: Adt3 = f12(v25, Adt3::C0(v26, v27));
    let v29: List<Str> = match v28.clone() {
        Adt3::C0(h38, _) => {
            h38
        }
    };
    let _: Str = match v28 {
        Adt3::C0(_, h39) => {
            h39
        }
    };
    Ok(v29)
}

pub fn f3(v0: Str) -> R<Option<Adt0>> {
    let m40 = f13(v0.clone(), Str::lit("<"))?;
    match m40 {
        None => {
            Ok(None::<Adt0>)
        }
        Some(v1) => {
            Ok(Some(Adt0::C0(f14(v0.clone(), 0u64, v1), f14(v0.clone(), {
                let a41 = v1;
                let a42 = f15(Str::lit("<"));
                nat_add(a41, a42)?
            }, f15(v0)))))
        }
    }
}

pub fn f4(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a43 = v0.clone();
        utf8_encode(a43)
    };
    let v3: u64 = {
        let a44 = v2.clone();
        length_bytes(a44)
    };
    let v4: u64 = f15(v1.clone());
    if f16(v0, v1) {
        Some(f17(v2, 0u64, {
            let a45 = v3;
            let a46 = v4;
            nat_sub(a45, a46)
        }))
    } else {
        None::<Str>
    }
}

pub fn f5(v0: Str, v1: Str) -> R<bool> {
    let v2: List<Str> = f7(v0)?;
    let v3: bool = false;
    let v4: List<bool> = List::<bool>::nil();
    let v5: Adt4 = f18(f19(v2.clone()), Adt4::C0(v4, v3));
    let v6: List<bool> = match v5.clone() {
        Adt4::C0(h47, _) => {
            h47
        }
    };
    let _: bool = match v5 {
        Adt4::C0(_, h48) => {
            h48
        }
    };
    let v8: List<bool> = f20(v6);
    let v9: List<Option<Str>> = {
        let a49 = f21(f22(v2.clone(), 1u64));
        let a50 = List::cons(None::<Str>, List::<Option<Str>>::nil());
        append_list(a49, a50)
    };
    let v10: List<Option<Str>> = {
        let a51 = f23(f24(v2.clone(), 2u64));
        let a52 = List::cons(None::<Str>, List::cons(None::<Str>, List::<Option<Str>>::nil()));
        append_list(a51, a52)
    };
    let v11: List<bool> = {
        let a55 = f25(v8, 3u64);
        let a56 = {
            let a53 = List::cons(false, List::<bool>::nil());
            let a54 = List::cons(false, List::cons(false, List::<bool>::nil()));
            append_list(a53, a54)
        };
        append_list(a55, a56)
    };
    let v12: i64 = 0i64;
    let v13: Adt5 = Adt5::C0(false, false, false);
    let v14: bool = match v13.clone() {
        Adt5::C0(h57, _, _) => {
            h57
        }
    };
    let v15: bool = match v13.clone() {
        Adt5::C0(_, h58, _) => {
            h58
        }
    };
    let v16: bool = match v13 {
        Adt5::C0(_, _, h59) => {
            h59
        }
    };
    let v17: Str = Str::lit(" ");
    let v18: u64 = 0u64;
    let v19: bool = false;
    let v20: Adt6 = f26(f27(f28(f29(v2, v9), v10), v11), Adt6::C0(v12, v15, v17, v14, v18, v16, v19), v1)?;
    let _: i64 = match v20.clone() {
        Adt6::C0(h60, _, _, _, _, _, _) => {
            h60
        }
    };
    let _: bool = match v20.clone() {
        Adt6::C0(_, h61, _, _, _, _, _) => {
            h61
        }
    };
    let _: Str = match v20.clone() {
        Adt6::C0(_, _, h62, _, _, _, _) => {
            h62
        }
    };
    let _: bool = match v20.clone() {
        Adt6::C0(_, _, _, h63, _, _, _) => {
            h63
        }
    };
    let _: u64 = match v20.clone() {
        Adt6::C0(_, _, _, _, h64, _, _) => {
            h64
        }
    };
    let v26: bool = match v20.clone() {
        Adt6::C0(_, _, _, _, _, h65, _) => {
            h65
        }
    };
    let _: bool = match v20 {
        Adt6::C0(_, _, _, _, _, _, h66) => {
            h66
        }
    };
    Ok(v26)
}

pub fn f6(p70: List<Str>) -> R<bool> {
    let m69 = p70;
    {
        let mut m69 = m69;
        loop {
            let step = {
                let v0 = m69;
                let m67 = v0;
                match m67.uncons() {
                    None => {
                        Err::<List<Str>, R<bool>>(Ok(false))
                    }
                    Some((v1, v2)) => {
                        let a68 = f30(v1)?;
                        if bool_not(a68) {
                            Err::<List<Str>, R<bool>>(Ok(true))
                        } else {
                            Ok::<List<Str>, R<bool>>(v2)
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

pub fn f7(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a71 = v0;
        utf8_encode(a71)
    };
    f31({
        let a72 = v1.clone();
        length_bytes(a72)
    }, v1, 0u64)
}

pub fn f8(v0: Str, v1: Str) -> Str {
    let v2: Bytes = {
        let a73 = v0.clone();
        utf8_encode(a73)
    };
    let v3: Bytes = {
        let a74 = v1;
        utf8_encode(a74)
    };
    let a76 = {
        let a75 = v3.clone();
        length_bytes(a75)
    };
    let a77 = 0u64;
    if nat_eq(a76, a77) {
        v0
    } else {
        f17(v2.clone(), 0u64, f32({
            let a78 = v2.clone();
            length_bytes(a78)
        }, v2.clone(), v3, {
            let a79 = v2;
            length_bytes(a79)
        }))
    }
}

pub fn f9(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a80 = v0;
        utf8_encode(a80)
    };
    let v2: u64 = {
        let a81 = v1.clone();
        length_bytes(a81)
    };
    Ok(f17(v1.clone(), 0u64, f33(v2, v1, v2)?))
}

pub fn f10(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a82 = v0;
        utf8_encode(a82)
    };
    let v2: u64 = {
        let a83 = v1.clone();
        length_bytes(a83)
    };
    Ok(f17(v1.clone(), f34(v2, v1, 0u64)?, v2))
}

pub fn f11(p171: List<Str>, p172: Adt1) -> Adt1 {
    let m170 = (p171, p172);
    {
        let mut m170 = m170;
        loop {
            let step = {
                let (v0, v1) = m170;
                let m84 = v0;
                match m84.uncons() {
                    None => {
                        Err::<(List<Str>, Adt1), Adt1>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: Str = match v1.clone() {
                            Adt1::C0(h85, _, _, _, _, _) => {
                                h85
                            }
                        };
                        let v5: i64 = match v1.clone() {
                            Adt1::C0(_, h86, _, _, _, _) => {
                                h86
                            }
                        };
                        let v6: Str = match v1.clone() {
                            Adt1::C0(_, _, h87, _, _, _) => {
                                h87
                            }
                        };
                        let v7: Str = match v1.clone() {
                            Adt1::C0(_, _, _, h88, _, _) => {
                                h88
                            }
                        };
                        let v8: List<Str> = match v1.clone() {
                            Adt1::C0(_, _, _, _, h89, _) => {
                                h89
                            }
                        };
                        let v9: u64 = match v1 {
                            Adt1::C0(_, _, _, _, _, h90) => {
                                h90
                            }
                        };
                        let v10: u64 = v9;
                        let v11: u64 = {
                            let a91 = v10;
                            let a92 = 1u64;
                            if nat_eq(a91, a92) {
                                let a93 = v2.clone();
                                let a94 = Str::lit(":");
                                if equal(a93, a94) {
                                    2u64
                                } else {
                                    0u64
                                }
                            } else {
                                let a95 = v10;
                                let a96 = 2u64;
                                if nat_eq(a95, a96) {
                                    let a97 = v2.clone();
                                    let a98 = Str::lit("<");
                                    if equal(a97, a98) {
                                        3u64
                                    } else {
                                        0u64
                                    }
                                } else {
                                    let a99 = v10;
                                    let a100 = 3u64;
                                    if if nat_eq(a99, a100) {
                                        let a101 = v2.clone();
                                        let a102 = Str::lit("i");
                                        equal(a101, a102)
                                    } else {
                                        false
                                    } {
                                        4u64
                                    } else {
                                        let a103 = v10;
                                        let a104 = 4u64;
                                        if if nat_eq(a103, a104) {
                                            let a105 = v2.clone();
                                            let a106 = Str::lit("m");
                                            equal(a105, a106)
                                        } else {
                                            false
                                        } {
                                            5u64
                                        } else {
                                            let a107 = v10;
                                            let a108 = 5u64;
                                            if if nat_eq(a107, a108) {
                                                let a109 = v2.clone();
                                                let a110 = Str::lit("p");
                                                equal(a109, a110)
                                            } else {
                                                false
                                            } {
                                                6u64
                                            } else {
                                                let a111 = v10;
                                                let a112 = 6u64;
                                                if if nat_eq(a111, a112) {
                                                    let a113 = v2.clone();
                                                    let a114 = Str::lit("l");
                                                    equal(a113, a114)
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
                            let a115 = v10;
                            let a116 = 1u64;
                            if if nat_eq(a115, a116) {
                                let a117 = v11;
                                let a118 = 0u64;
                                nat_eq(a117, a118)
                            } else {
                                false
                            } {
                                let v12: Str = {
                                    let a119 = List::cons(v4, List::cons(Str::lit(":"), List::<Str>::nil()));
                                    let a120 = Str::lit("");
                                    join(a119, a120)
                                };
                                v12
                            } else {
                                v4
                            }
                        };
                        let v23: Adt7 = {
                            let a121 = v10;
                            let a122 = 2u64;
                            if if if nat_eq(a121, a122) {
                                let a123 = v11;
                                let a124 = 0u64;
                                nat_eq(a123, a124)
                            } else {
                                false
                            } {
                                true
                            } else {
                                let a125 = v10;
                                let a126 = 7u64;
                                if nat_eq(a125, a126) {
                                    let a127 = v2.clone();
                                    let a128 = Str::lit(" ");
                                    equal(a127, a128)
                                } else {
                                    false
                                }
                            } {
                                let v14: List<Str> = {
                                    let a129 = v8;
                                    let a130 = List::cons(v13, List::<Str>::nil());
                                    append_list(a129, a130)
                                };
                                let v15: Str = v6;
                                let v16: Str = Str::lit("");
                                Adt7::C0(v15, v16, v14)
                            } else {
                                let v20: Adt0 = {
                                    let a131 = 3u64;
                                    let a132 = v10;
                                    if if nat_le(a131, a132) {
                                        let a133 = v11;
                                        let a134 = 0u64;
                                        nat_eq(a133, a134)
                                    } else {
                                        false
                                    } {
                                        let v17: Str = {
                                            let a135 = List::cons(v13, List::cons(Str::lit("::"), List::<Str>::nil()));
                                            let a136 = Str::lit("");
                                            join(a135, a136)
                                        };
                                        let v18: Str = {
                                            let a137 = List::cons(v17, List::cons(v6, List::<Str>::nil()));
                                            let a138 = Str::lit("");
                                            join(a137, a138)
                                        };
                                        let v19: Str = Str::lit("");
                                        Adt0::C0(v18, v19)
                                    } else {
                                        Adt0::C0(v13, v6)
                                    }
                                };
                                let v21: Str = match v20.clone() {
                                    Adt0::C0(h139, _) => {
                                        h139
                                    }
                                };
                                let v22: Str = match v20 {
                                    Adt0::C0(_, h140) => {
                                        h140
                                    }
                                };
                                Adt7::C0(v21, v22, v8)
                            }
                        };
                        let v24: Str = match v23.clone() {
                            Adt7::C0(h141, _, _) => {
                                h141
                            }
                        };
                        let v25: Str = match v23.clone() {
                            Adt7::C0(_, h142, _) => {
                                h142
                            }
                        };
                        let v26: List<Str> = match v23 {
                            Adt7::C0(_, _, h143) => {
                                h143
                            }
                        };
                        let v36: Adt8 = {
                            let a144 = 3u64;
                            let a145 = v11;
                            if nat_le(a144, a145) {
                                let v27: Str = {
                                    let a146 = List::cons(v25, List::cons(v2.clone(), List::<Str>::nil()));
                                    let a147 = Str::lit("");
                                    join(a146, a147)
                                };
                                Adt8::C0(v24, v27, v11)
                            } else {
                                let v33: Adt9 = {
                                    let a148 = v11;
                                    let a149 = 0u64;
                                    if nat_eq(a148, a149) {
                                        let v30: Adt9 = {
                                            let a150 = v2.clone();
                                            let a151 = Str::lit(":");
                                            if if equal(a150, a151) {
                                                let a152 = v5;
                                                let a153 = 0i64;
                                                equal(a152, a153)
                                            } else {
                                                false
                                            } {
                                                let v28: u64 = 1u64;
                                                Adt9::C0(v24, v28)
                                            } else {
                                                let v29: Str = {
                                                    let a154 = List::cons(v24, List::cons(v2.clone(), List::<Str>::nil()));
                                                    let a155 = Str::lit("");
                                                    join(a154, a155)
                                                };
                                                Adt9::C0(v29, v11)
                                            }
                                        };
                                        let v31: Str = match v30.clone() {
                                            Adt9::C0(h156, _) => {
                                                h156
                                            }
                                        };
                                        let v32: u64 = match v30 {
                                            Adt9::C0(_, h157) => {
                                                h157
                                            }
                                        };
                                        Adt9::C0(v31, v32)
                                    } else {
                                        Adt9::C0(v24, v11)
                                    }
                                };
                                let v34: Str = match v33.clone() {
                                    Adt9::C0(h158, _) => {
                                        h158
                                    }
                                };
                                let v35: u64 = match v33 {
                                    Adt9::C0(_, h159) => {
                                        h159
                                    }
                                };
                                Adt8::C0(v34, v25, v35)
                            }
                        };
                        let v37: Str = match v36.clone() {
                            Adt8::C0(h160, _, _) => {
                                h160
                            }
                        };
                        let v38: Str = match v36.clone() {
                            Adt8::C0(_, h161, _) => {
                                h161
                            }
                        };
                        let v39: u64 = match v36 {
                            Adt8::C0(_, _, h162) => {
                                h162
                            }
                        };
                        let v43: i64 = {
                            let a163 = v2.clone();
                            let a164 = Str::lit("<");
                            if equal(a163, a164) {
                                let v40: i64 = f35(v5);
                                v40
                            } else {
                                let v42: i64 = {
                                    let a165 = v2.clone();
                                    let a166 = Str::lit(">");
                                    if if equal(a165, a166) {
                                        let a169 = {
                                            let a167 = v7;
                                            let a168 = Str::lit("-");
                                            equal(a167, a168)
                                        };
                                        bool_not(a169)
                                    } else {
                                        false
                                    } {
                                        let v41: i64 = f36(v5);
                                        v41
                                    } else {
                                        v5
                                    }
                                };
                                v42
                            }
                        };
                        let v44: Str = v2;
                        Ok::<(List<Str>, Adt1), Adt1>((v3, Adt1::C0(v37, v43, v38, v44, v26, v39)))
                    }
                }
            };
            match step {
                Ok(next) => { m170 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f12(p179: List<Str>, p180: Adt3) -> Adt3 {
    let m178 = (p179, p180);
    {
        let mut m178 = m178;
        loop {
            let step = {
                let (v0, v1) = m178;
                let m173 = v0;
                match m173.uncons() {
                    None => {
                        Err::<(List<Str>, Adt3), Adt3>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = match v1.clone() {
                            Adt3::C0(h174, _) => {
                                h174
                            }
                        };
                        let v5: Str = match v1 {
                            Adt3::C0(_, h175) => {
                                h175
                            }
                        };
                        let v6: Str = f37(v5.clone(), v2);
                        let v7: List<Str> = {
                            let a176 = v4;
                            let a177 = List::cons(f38(v5, v6.clone()), List::<Str>::nil());
                            append_list(a176, a177)
                        };
                        let v8: Str = f39(v6);
                        Ok::<(List<Str>, Adt3), Adt3>((v3, Adt3::C0(v7, v8)))
                    }
                }
            };
            match step {
                Ok(next) => { m178 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f13(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a181 = v0;
        utf8_encode(a181)
    };
    f40({
        let a183 = {
            let a182 = v2.clone();
            length_bytes(a182)
        };
        let a184 = 1u64;
        nat_add(a183, a184)?
    }, v2, {
        let a185 = v1;
        utf8_encode(a185)
    }, 0u64)
}

pub fn f14(v0: Str, v1: u64, v2: u64) -> Str {
    f17({
        let a186 = v0;
        utf8_encode(a186)
    }, v1, v2)
}

pub fn f15(v0: Str) -> u64 {
    let a188 = {
        let a187 = v0;
        utf8_encode(a187)
    };
    length_bytes(a188)
}

pub fn f16(v0: Str, v1: Str) -> bool {
    let v2: Bytes = {
        let a189 = v0;
        utf8_encode(a189)
    };
    let v3: Bytes = {
        let a190 = v1;
        utf8_encode(a190)
    };
    let v4: u64 = {
        let a191 = v2.clone();
        length_bytes(a191)
    };
    let v5: u64 = {
        let a192 = v3.clone();
        length_bytes(a192)
    };
    let a193 = v5;
    let a194 = v4;
    if nat_le(a193, a194) {
        f41(v2, {
            let a195 = v4;
            let a196 = v5;
            nat_sub(a195, a196)
        }, v3)
    } else {
        false
    }
}

pub fn f17(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m202 = {
        let a199 = v0;
        let a200 = v1;
        let a201 = {
            let a197 = v2;
            let a198 = v1;
            nat_sub(a197, a198)
        };
        slice_bytes(a199, a200, a201)
    };
    match m202 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m204 = {
                let a203 = v3;
                utf8_decode(a203)
            };
            match m204 {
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

pub fn f18(p213: List<Str>, p214: Adt4) -> Adt4 {
    let m212 = (p213, p214);
    {
        let mut m212 = m212;
        loop {
            let step = {
                let (v0, v1) = m212;
                let m205 = v0;
                match m205.uncons() {
                    None => {
                        Err::<(List<Str>, Adt4), Adt4>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<bool> = match v1.clone() {
                            Adt4::C0(h206, _) => {
                                h206
                            }
                        };
                        let v5: bool = match v1 {
                            Adt4::C0(_, h207) => {
                                h207
                            }
                        };
                        let v6: bool = if v5 {
                            true
                        } else {
                            let a208 = v2;
                            let a209 = Str::lit("'");
                            equal(a208, a209)
                        };
                        let v7: List<bool> = {
                            let a210 = v4;
                            let a211 = List::cons(v6, List::<bool>::nil());
                            append_list(a210, a211)
                        };
                        Ok::<(List<Str>, Adt4), Adt4>((v3, Adt4::C0(v7, v6)))
                    }
                }
            };
            match step {
                Ok(next) => { m212 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f19(v0: List<Str>) -> List<Str> {
    let m215 = v0;
    match m215.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            let a216 = f19(v2);
            let a217 = List::cons(v1, List::<Str>::nil());
            append_list(a216, a217)
        }
    }
}

pub fn f20(v0: List<bool>) -> List<bool> {
    let m218 = v0;
    match m218.uncons() {
        None => {
            List::<bool>::nil()
        }
        Some((v1, v2)) => {
            let a219 = f20(v2);
            let a220 = List::cons(v1, List::<bool>::nil());
            append_list(a219, a220)
        }
    }
}

pub fn f21(v0: List<Str>) -> List<Option<Str>> {
    let m221 = v0;
    match m221.uncons() {
        None => {
            List::<Option<Str>>::nil()
        }
        Some((v1, v2)) => {
            List::cons(Some(v1), f21(v2))
        }
    }
}

pub fn f22(v0: List<Str>, v1: u64) -> List<Str> {
    let m222 = v0;
    match m222.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            let a223 = v1;
            let a224 = 0u64;
            if nat_eq(a223, a224) {
                List::cons(v2, f22(v3, v1))
            } else {
                f22(v3, {
                    let a225 = v1;
                    let a226 = 1u64;
                    nat_sub(a225, a226)
                })
            }
        }
    }
}

pub fn f23(v0: List<Str>) -> List<Option<Str>> {
    let m227 = v0;
    match m227.uncons() {
        None => {
            List::<Option<Str>>::nil()
        }
        Some((v1, v2)) => {
            List::cons(Some(v1), f23(v2))
        }
    }
}

pub fn f24(v0: List<Str>, v1: u64) -> List<Str> {
    let m228 = v0;
    match m228.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            let a229 = v1;
            let a230 = 0u64;
            if nat_eq(a229, a230) {
                List::cons(v2, f24(v3, v1))
            } else {
                f24(v3, {
                    let a231 = v1;
                    let a232 = 1u64;
                    nat_sub(a231, a232)
                })
            }
        }
    }
}

pub fn f25(v0: List<bool>, v1: u64) -> List<bool> {
    let m233 = v0;
    match m233.uncons() {
        None => {
            List::<bool>::nil()
        }
        Some((v2, v3)) => {
            let a234 = v1;
            let a235 = 0u64;
            if nat_eq(a234, a235) {
                List::cons(v2, f25(v3, v1))
            } else {
                f25(v3, {
                    let a236 = v1;
                    let a237 = 1u64;
                    nat_sub(a236, a237)
                })
            }
        }
    }
}

pub fn f26(p338: List<Adt10>, p339: Adt6, v2: Str) -> R<Adt6> {
    let m337 = (p338, p339);
    {
        let mut m337 = m337;
        loop {
            let step = {
                let (v0, v1) = m337;
                let m238 = v0;
                match m238.uncons() {
                    None => {
                        Err::<(List<Adt10>, Adt6), R<Adt6>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        let v5: i64 = match v1.clone() {
                            Adt6::C0(h239, _, _, _, _, _, _) => {
                                h239
                            }
                        };
                        let v6: bool = match v1.clone() {
                            Adt6::C0(_, h240, _, _, _, _, _) => {
                                h240
                            }
                        };
                        let v7: Str = match v1.clone() {
                            Adt6::C0(_, _, h241, _, _, _, _) => {
                                h241
                            }
                        };
                        let v8: bool = match v1.clone() {
                            Adt6::C0(_, _, _, h242, _, _, _) => {
                                h242
                            }
                        };
                        let v9: u64 = match v1.clone() {
                            Adt6::C0(_, _, _, _, h243, _, _) => {
                                h243
                            }
                        };
                        let v10: bool = match v1.clone() {
                            Adt6::C0(_, _, _, _, _, h244, _) => {
                                h244
                            }
                        };
                        let v11: bool = match v1 {
                            Adt6::C0(_, _, _, _, _, _, h245) => {
                                h245
                            }
                        };
                        let v12: Adt11 = match v3.clone() {
                            Adt10::C0(h246, _) => {
                                h246
                            }
                        };
                        let v13: Adt12 = match v12.clone() {
                            Adt11::C0(h247, _) => {
                                h247
                            }
                        };
                        let v14: Str = match v13.clone() {
                            Adt12::C0(h248, _) => {
                                h248
                            }
                        };
                        let v15: Option<Str> = match v13 {
                            Adt12::C0(_, h249) => {
                                h249
                            }
                        };
                        let v16: Option<Str> = match v12 {
                            Adt11::C0(_, h250) => {
                                h250
                            }
                        };
                        let v17: bool = match v3 {
                            Adt10::C0(_, h251) => {
                                h251
                            }
                        };
                        let v18: Str = v14;
                        let v19: bool = {
                            let a252 = v18.clone();
                            let a253 = Str::lit("'");
                            if equal(a252, a253) {
                                let a254 = v8;
                                bool_not(a254)
                            } else {
                                false
                            }
                        };
                        let v86: Adt6 = {
                            let a255 = 0u64;
                            let a256 = v9;
                            if nat_lt(a255, a256) {
                                let v20: u64 = {
                                    let a257 = v9;
                                    let a258 = 2u64;
                                    if nat_eq(a257, a258) {
                                        1u64
                                    } else {
                                        0u64
                                    }
                                };
                                Adt6::C0(v5, v6, v7, v8, v20, v10, v11)
                            } else {
                                let v78: Adt6 = if v11 {
                                    let v21: bool = {
                                        let a261 = {
                                            let a259 = v18;
                                            let a260 = Str::lit("'");
                                            equal(a259, a260)
                                        };
                                        bool_not(a261)
                                    };
                                    Adt6::C0(v5, v6, v7, v8, v9, v10, v21)
                                } else {
                                    let v70: Adt6 = if if if if v19 {
                                        f42(v15.clone())
                                    } else {
                                        false
                                    } {
                                        f43(v16.clone())?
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
                                        Adt6::C0(v5, v6, v24, v8, v22, v10, v23)
                                    } else {
                                        let v63: Adt13 = if if if if v19 {
                                            f44(v15.clone())
                                        } else {
                                            false
                                        } {
                                            f45(v15)
                                        } else {
                                            false
                                        } {
                                            f46(v16)
                                        } else {
                                            false
                                        } {
                                            let v25: u64 = 2u64;
                                            let v26: Str = Str::lit("'");
                                            Adt13::C0(v5, v6, v26, v8, v25, v10)
                                        } else {
                                            let v57: Adt14 = if v8 {
                                                let v34: Adt15 = if v6 {
                                                    let v27: bool = false;
                                                    Adt15::C0(v27, v8)
                                                } else {
                                                    let v31: Adt15 = {
                                                        let a262 = v18.clone();
                                                        let a263 = Str::lit("\\");
                                                        if equal(a262, a263) {
                                                            let v28: bool = true;
                                                            Adt15::C0(v28, v8)
                                                        } else {
                                                            let v30: bool = {
                                                                let a264 = v18.clone();
                                                                let a265 = Str::lit("\"");
                                                                if equal(a264, a265) {
                                                                    let v29: bool = false;
                                                                    v29
                                                                } else {
                                                                    v8
                                                                }
                                                            };
                                                            Adt15::C0(v6, v30)
                                                        }
                                                    };
                                                    let v32: bool = match v31.clone() {
                                                        Adt15::C0(h266, _) => {
                                                            h266
                                                        }
                                                    };
                                                    let v33: bool = match v31 {
                                                        Adt15::C0(_, h267) => {
                                                            h267
                                                        }
                                                    };
                                                    Adt15::C0(v32, v33)
                                                };
                                                let v35: bool = match v34.clone() {
                                                    Adt15::C0(h268, _) => {
                                                        h268
                                                    }
                                                };
                                                let v36: bool = match v34 {
                                                    Adt15::C0(_, h269) => {
                                                        h269
                                                    }
                                                };
                                                let v37: Str = v18;
                                                Adt14::C0(v5, v35, v37, v36, v10)
                                            } else {
                                                let v52: Adt16 = {
                                                    let a270 = v18.clone();
                                                    let a271 = Str::lit("\"");
                                                    if equal(a270, a271) {
                                                        let v38: bool = true;
                                                        Adt16::C0(v5, v38, v10)
                                                    } else {
                                                        let v49: Adt17 = {
                                                            let a272 = v18.clone();
                                                            let a273 = Str::lit("(");
                                                            if if if if equal(a272, a273) {
                                                                true
                                                            } else {
                                                                let a274 = v18.clone();
                                                                let a275 = Str::lit("[");
                                                                equal(a274, a275)
                                                            } {
                                                                true
                                                            } else {
                                                                let a276 = v18.clone();
                                                                let a277 = Str::lit("{");
                                                                equal(a276, a277)
                                                            } {
                                                                true
                                                            } else {
                                                                let a278 = v18.clone();
                                                                let a279 = Str::lit("<");
                                                                equal(a278, a279)
                                                            } {
                                                                let v39: i64 = f47(v5);
                                                                Adt17::C0(v39, v10)
                                                            } else {
                                                                let v46: Adt17 = {
                                                                    let a280 = v18.clone();
                                                                    let a281 = Str::lit(">");
                                                                    if if equal(a280, a281) {
                                                                        let a282 = v7;
                                                                        let a283 = Str::lit("-");
                                                                        equal(a282, a283)
                                                                    } else {
                                                                        false
                                                                    } {
                                                                        Adt17::C0(v5, v10)
                                                                    } else {
                                                                        let v43: Adt17 = {
                                                                            let a284 = v18.clone();
                                                                            let a285 = Str::lit(")");
                                                                            if if if if equal(a284, a285) {
                                                                                true
                                                                            } else {
                                                                                let a286 = v18.clone();
                                                                                let a287 = Str::lit("]");
                                                                                equal(a286, a287)
                                                                            } {
                                                                                true
                                                                            } else {
                                                                                let a288 = v18.clone();
                                                                                let a289 = Str::lit("}");
                                                                                equal(a288, a289)
                                                                            } {
                                                                                true
                                                                            } else {
                                                                                let a290 = v18.clone();
                                                                                let a291 = Str::lit(">");
                                                                                equal(a290, a291)
                                                                            } {
                                                                                let v40: i64 = f48(v5);
                                                                                Adt17::C0(v40, v10)
                                                                            } else {
                                                                                let v42: bool = {
                                                                                    let a292 = v18.clone();
                                                                                    let a293 = v2.clone();
                                                                                    if if equal(a292, a293) {
                                                                                        let a294 = v5;
                                                                                        let a295 = 0i64;
                                                                                        equal(a294, a295)
                                                                                    } else {
                                                                                        false
                                                                                    } {
                                                                                        let v41: bool = true;
                                                                                        v41
                                                                                    } else {
                                                                                        v10
                                                                                    }
                                                                                };
                                                                                Adt17::C0(v5, v42)
                                                                            }
                                                                        };
                                                                        let v44: i64 = match v43.clone() {
                                                                            Adt17::C0(h296, _) => {
                                                                                h296
                                                                            }
                                                                        };
                                                                        let v45: bool = match v43 {
                                                                            Adt17::C0(_, h297) => {
                                                                                h297
                                                                            }
                                                                        };
                                                                        Adt17::C0(v44, v45)
                                                                    }
                                                                };
                                                                let v47: i64 = match v46.clone() {
                                                                    Adt17::C0(h298, _) => {
                                                                        h298
                                                                    }
                                                                };
                                                                let v48: bool = match v46 {
                                                                    Adt17::C0(_, h299) => {
                                                                        h299
                                                                    }
                                                                };
                                                                Adt17::C0(v47, v48)
                                                            }
                                                        };
                                                        let v50: i64 = match v49.clone() {
                                                            Adt17::C0(h300, _) => {
                                                                h300
                                                            }
                                                        };
                                                        let v51: bool = match v49 {
                                                            Adt17::C0(_, h301) => {
                                                                h301
                                                            }
                                                        };
                                                        Adt16::C0(v50, v8, v51)
                                                    }
                                                };
                                                let v53: i64 = match v52.clone() {
                                                    Adt16::C0(h302, _, _) => {
                                                        h302
                                                    }
                                                };
                                                let v54: bool = match v52.clone() {
                                                    Adt16::C0(_, h303, _) => {
                                                        h303
                                                    }
                                                };
                                                let v55: bool = match v52 {
                                                    Adt16::C0(_, _, h304) => {
                                                        h304
                                                    }
                                                };
                                                let v56: Str = v18;
                                                Adt14::C0(v53, v6, v56, v54, v55)
                                            };
                                            let v58: i64 = match v57.clone() {
                                                Adt14::C0(h305, _, _, _, _) => {
                                                    h305
                                                }
                                            };
                                            let v59: bool = match v57.clone() {
                                                Adt14::C0(_, h306, _, _, _) => {
                                                    h306
                                                }
                                            };
                                            let v60: Str = match v57.clone() {
                                                Adt14::C0(_, _, h307, _, _) => {
                                                    h307
                                                }
                                            };
                                            let v61: bool = match v57.clone() {
                                                Adt14::C0(_, _, _, h308, _) => {
                                                    h308
                                                }
                                            };
                                            let v62: bool = match v57 {
                                                Adt14::C0(_, _, _, _, h309) => {
                                                    h309
                                                }
                                            };
                                            Adt13::C0(v58, v59, v60, v61, v9, v62)
                                        };
                                        let v64: i64 = match v63.clone() {
                                            Adt13::C0(h310, _, _, _, _, _) => {
                                                h310
                                            }
                                        };
                                        let v65: bool = match v63.clone() {
                                            Adt13::C0(_, h311, _, _, _, _) => {
                                                h311
                                            }
                                        };
                                        let v66: Str = match v63.clone() {
                                            Adt13::C0(_, _, h312, _, _, _) => {
                                                h312
                                            }
                                        };
                                        let v67: bool = match v63.clone() {
                                            Adt13::C0(_, _, _, h313, _, _) => {
                                                h313
                                            }
                                        };
                                        let v68: u64 = match v63.clone() {
                                            Adt13::C0(_, _, _, _, h314, _) => {
                                                h314
                                            }
                                        };
                                        let v69: bool = match v63 {
                                            Adt13::C0(_, _, _, _, _, h315) => {
                                                h315
                                            }
                                        };
                                        Adt6::C0(v64, v65, v66, v67, v68, v69, v11)
                                    };
                                    let v71: i64 = match v70.clone() {
                                        Adt6::C0(h316, _, _, _, _, _, _) => {
                                            h316
                                        }
                                    };
                                    let v72: bool = match v70.clone() {
                                        Adt6::C0(_, h317, _, _, _, _, _) => {
                                            h317
                                        }
                                    };
                                    let v73: Str = match v70.clone() {
                                        Adt6::C0(_, _, h318, _, _, _, _) => {
                                            h318
                                        }
                                    };
                                    let v74: bool = match v70.clone() {
                                        Adt6::C0(_, _, _, h319, _, _, _) => {
                                            h319
                                        }
                                    };
                                    let v75: u64 = match v70.clone() {
                                        Adt6::C0(_, _, _, _, h320, _, _) => {
                                            h320
                                        }
                                    };
                                    let v76: bool = match v70.clone() {
                                        Adt6::C0(_, _, _, _, _, h321, _) => {
                                            h321
                                        }
                                    };
                                    let v77: bool = match v70 {
                                        Adt6::C0(_, _, _, _, _, _, h322) => {
                                            h322
                                        }
                                    };
                                    Adt6::C0(v71, v72, v73, v74, v75, v76, v77)
                                };
                                let v79: i64 = match v78.clone() {
                                    Adt6::C0(h323, _, _, _, _, _, _) => {
                                        h323
                                    }
                                };
                                let v80: bool = match v78.clone() {
                                    Adt6::C0(_, h324, _, _, _, _, _) => {
                                        h324
                                    }
                                };
                                let v81: Str = match v78.clone() {
                                    Adt6::C0(_, _, h325, _, _, _, _) => {
                                        h325
                                    }
                                };
                                let v82: bool = match v78.clone() {
                                    Adt6::C0(_, _, _, h326, _, _, _) => {
                                        h326
                                    }
                                };
                                let v83: u64 = match v78.clone() {
                                    Adt6::C0(_, _, _, _, h327, _, _) => {
                                        h327
                                    }
                                };
                                let v84: bool = match v78.clone() {
                                    Adt6::C0(_, _, _, _, _, h328, _) => {
                                        h328
                                    }
                                };
                                let v85: bool = match v78 {
                                    Adt6::C0(_, _, _, _, _, _, h329) => {
                                        h329
                                    }
                                };
                                Adt6::C0(v79, v80, v81, v82, v83, v84, v85)
                            }
                        };
                        let v87: i64 = match v86.clone() {
                            Adt6::C0(h330, _, _, _, _, _, _) => {
                                h330
                            }
                        };
                        let v88: bool = match v86.clone() {
                            Adt6::C0(_, h331, _, _, _, _, _) => {
                                h331
                            }
                        };
                        let v89: Str = match v86.clone() {
                            Adt6::C0(_, _, h332, _, _, _, _) => {
                                h332
                            }
                        };
                        let v90: bool = match v86.clone() {
                            Adt6::C0(_, _, _, h333, _, _, _) => {
                                h333
                            }
                        };
                        let v91: u64 = match v86.clone() {
                            Adt6::C0(_, _, _, _, h334, _, _) => {
                                h334
                            }
                        };
                        let v92: bool = match v86.clone() {
                            Adt6::C0(_, _, _, _, _, h335, _) => {
                                h335
                            }
                        };
                        let v93: bool = match v86 {
                            Adt6::C0(_, _, _, _, _, _, h336) => {
                                h336
                            }
                        };
                        Ok::<(List<Adt10>, Adt6), R<Adt6>>((v4, Adt6::C0(v87, v88, v89, v90, v91, v92, v93)))
                    }
                }
            };
            match step {
                Ok(next) => { m337 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f27(v0: List<Adt11>, v1: List<bool>) -> List<Adt10> {
    let m340 = v0;
    match m340.uncons() {
        None => {
            List::<Adt10>::nil()
        }
        Some((v2, v3)) => {
            let m341 = v1;
            match m341.uncons() {
                None => {
                    List::<Adt10>::nil()
                }
                Some((v4, v5)) => {
                    List::cons(Adt10::C0(v2, v4), f27(v3, v5))
                }
            }
        }
    }
}

pub fn f28(v0: List<Adt12>, v1: List<Option<Str>>) -> List<Adt11> {
    let m342 = v0;
    match m342.uncons() {
        None => {
            List::<Adt11>::nil()
        }
        Some((v2, v3)) => {
            let m343 = v1;
            match m343.uncons() {
                None => {
                    List::<Adt11>::nil()
                }
                Some((v4, v5)) => {
                    List::cons(Adt11::C0(v2, v4), f28(v3, v5))
                }
            }
        }
    }
}

pub fn f29(v0: List<Str>, v1: List<Option<Str>>) -> List<Adt12> {
    let m344 = v0;
    match m344.uncons() {
        None => {
            List::<Adt12>::nil()
        }
        Some((v2, v3)) => {
            let m345 = v1;
            match m345.uncons() {
                None => {
                    List::<Adt12>::nil()
                }
                Some((v4, v5)) => {
                    List::cons(Adt12::C0(v2, v4), f29(v3, v5))
                }
            }
        }
    }
}

pub fn f30(v0: Str) -> R<bool> {
    let a349 = {
        let a347 = f49({
            let a346 = v0;
            utf8_encode(a346)
        }, 0u64)?;
        let a348 = 0u64;
        nat_eq(a347, a348)
    };
    Ok(bool_not(a349))
}

pub fn f31(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m350 = v0;
    if m350 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m350 - 1;
        let a352 = {
            let a351 = v1.clone();
            length_bytes(a351)
        };
        let a353 = v2;
        if nat_le(a352, a353) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f50(f51(v1.clone(), v2)?);
            Ok(List::cons(f17(v1.clone(), v2, {
                let a354 = v2;
                let a355 = v4;
                nat_add(a354, a355)?
            }), f31(v3, v1, {
                let a356 = v2;
                let a357 = v4;
                nat_add(a356, a357)?
            })?))
        }
    }
}

pub fn f32(p369: u64, v1: Bytes, v2: Bytes, p370: u64) -> u64 {
    let m368 = (p369, p370);
    {
        let mut m368 = m368;
        loop {
            let step = {
                let (v0, v3) = m368;
                let m358 = v0;
                if m358 == 0 {
                    Err::<(u64, u64), u64>(v3)
                } else {
                    let v4 = m358 - 1;
                    let a360 = {
                        let a359 = v2.clone();
                        length_bytes(a359)
                    };
                    let a361 = v3;
                    if if nat_le(a360, a361) {
                        f41(v1.clone(), {
                            let a363 = v3;
                            let a364 = {
                                let a362 = v2.clone();
                                length_bytes(a362)
                            };
                            nat_sub(a363, a364)
                        }, v2.clone())
                    } else {
                        false
                    } {
                        Ok::<(u64, u64), u64>((v4, {
                            let a366 = v3;
                            let a367 = {
                                let a365 = v2.clone();
                                length_bytes(a365)
                            };
                            nat_sub(a366, a367)
                        }))
                    } else {
                        Err::<(u64, u64), u64>(v3)
                    }
                }
            };
            match step {
                Ok(next) => { m368 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f33(p377: u64, v1: Bytes, p378: u64) -> R<u64> {
    let m376 = (p377, p378);
    {
        let mut m376 = m376;
        loop {
            let step = {
                let (v0, v2) = m376;
                let m371 = v0;
                if m371 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m371 - 1;
                    let v4: u64 = f52(v1.clone(), v2)?;
                    let a372 = v4;
                    let a373 = 0u64;
                    if nat_eq(a372, a373) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a374 = v2;
                            let a375 = v4;
                            nat_sub(a374, a375)
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m376 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f34(p385: u64, v1: Bytes, p386: u64) -> R<u64> {
    let m384 = (p385, p386);
    {
        let mut m384 = m384;
        loop {
            let step = {
                let (v0, v2) = m384;
                let m379 = v0;
                if m379 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m379 - 1;
                    let v4: u64 = f49(v1.clone(), v2)?;
                    let a380 = v4;
                    let a381 = 0u64;
                    if nat_eq(a380, a381) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a382 = v2;
                            let a383 = v4;
                            nat_add(a382, a383)?
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m384 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f35(v0: i64) -> i64 {
    let m389 = {
        let a387 = v0;
        let a388 = 1i64;
        fixed_i64::checked_add(a387, a388)
    };
    match m389 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f36(v0: i64) -> i64 {
    let m392 = {
        let a390 = v0;
        let a391 = 1i64;
        fixed_i64::checked_sub(a390, a391)
    };
    match m392 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f37(v0: Str, v1: Str) -> Str {
    let m393 = f53(v0, v1);
    match m393 {
        None => {
            Str::lit("")
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f38(v0: Str, v1: Str) -> Str {
    let m394 = f4(v0, v1);
    match m394 {
        None => {
            Str::lit("")
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f39(v0: Str) -> Str {
    let m395 = f53(v0.clone(), Str::lit("::"));
    match m395 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f40(p406: u64, v1: Bytes, v2: Bytes, p407: u64) -> R<Option<u64>> {
    let m405 = (p406, p407);
    {
        let mut m405 = m405;
        loop {
            let step = {
                let (v0, v3) = m405;
                let m396 = v0;
                if m396 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m396 - 1;
                    let a401 = {
                        let a397 = v1.clone();
                        length_bytes(a397)
                    };
                    let a402 = {
                        let a399 = v3;
                        let a400 = {
                            let a398 = v2.clone();
                            length_bytes(a398)
                        };
                        nat_add(a399, a400)?
                    };
                    if nat_lt(a401, a402) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f41(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a403 = v3;
                                let a404 = 1u64;
                                nat_add(a403, a404)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m405 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f41(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m412 = {
        let a409 = v0;
        let a410 = v1;
        let a411 = {
            let a408 = v2.clone();
            length_bytes(a408)
        };
        slice_bytes(a409, a410, a411)
    };
    match m412 {
        None => {
            false
        }
        Some(v3) => {
            let a413 = v3;
            let a414 = v2;
            equal(a413, a414)
        }
    }
}

pub fn f42(v0: Option<Str>) -> bool {
    let m415 = v0;
    match m415 {
        None => {
            let m416 = Some(Str::lit("\\"));
            match m416 {
                None => {
                    true
                }
                Some(_) => {
                    false
                }
            }
        }
        Some(v2) => {
            let m417 = Some(Str::lit("\\"));
            match m417 {
                None => {
                    false
                }
                Some(v3) => {
                    let a418 = v2;
                    let a419 = v3;
                    equal(a418, a419)
                }
            }
        }
    }
}

pub fn f43(v0: Option<Str>) -> R<bool> {
    let m420 = v0;
    match m420 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            f54(v1)
        }
    }
}

pub fn f44(v0: Option<Str>) -> bool {
    let m421 = v0;
    match m421 {
        None => {
            false
        }
        Some(_) => {
            true
        }
    }
}

pub fn f45(v0: Option<Str>) -> bool {
    let m422 = v0;
    match m422 {
        None => {
            let m423 = Some(Str::lit("\\"));
            match m423 {
                None => {
                    false
                }
                Some(_) => {
                    true
                }
            }
        }
        Some(v2) => {
            let m424 = Some(Str::lit("\\"));
            match m424 {
                None => {
                    true
                }
                Some(v3) => {
                    let a427 = {
                        let a425 = v2;
                        let a426 = v3;
                        equal(a425, a426)
                    };
                    bool_not(a427)
                }
            }
        }
    }
}

pub fn f46(v0: Option<Str>) -> bool {
    let m428 = v0;
    match m428 {
        None => {
            let m429 = Some(Str::lit("'"));
            match m429 {
                None => {
                    true
                }
                Some(_) => {
                    false
                }
            }
        }
        Some(v2) => {
            let m430 = Some(Str::lit("'"));
            match m430 {
                None => {
                    false
                }
                Some(v3) => {
                    let a431 = v2;
                    let a432 = v3;
                    equal(a431, a432)
                }
            }
        }
    }
}

pub fn f47(v0: i64) -> i64 {
    let m435 = {
        let a433 = v0;
        let a434 = 1i64;
        fixed_i64::checked_add(a433, a434)
    };
    match m435 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f48(v0: i64) -> i64 {
    let m438 = {
        let a436 = v0;
        let a437 = 1i64;
        fixed_i64::checked_sub(a436, a437)
    };
    match m438 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f49(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f51(v0.clone(), v1)?;
    let v3: u64 = f51(v0.clone(), {
        let a439 = v1;
        let a440 = 1u64;
        nat_add(a439, a440)?
    })?;
    let v4: u64 = f51(v0, {
        let a441 = v1;
        let a442 = 2u64;
        nat_add(a441, a442)?
    })?;
    if f55(v2) {
        Ok(1u64)
    } else {
        let a443 = v2;
        let a444 = 194u64;
        if nat_eq(a443, a444) {
            let a445 = v3;
            let a446 = 133u64;
            if if nat_eq(a445, a446) {
                true
            } else {
                let a447 = v3;
                let a448 = 160u64;
                nat_eq(a447, a448)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            let a449 = v2;
            let a450 = 225u64;
            if nat_eq(a449, a450) {
                let a451 = v3;
                let a452 = 154u64;
                if if nat_eq(a451, a452) {
                    let a453 = v4;
                    let a454 = 128u64;
                    nat_eq(a453, a454)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                let a455 = v2;
                let a456 = 226u64;
                if nat_eq(a455, a456) {
                    let a457 = v3;
                    let a458 = 128u64;
                    if nat_eq(a457, a458) {
                        let a459 = 128u64;
                        let a460 = v4;
                        if if if nat_le(a459, a460) {
                            let a461 = v4;
                            let a462 = 138u64;
                            nat_le(a461, a462)
                        } else {
                            false
                        } {
                            true
                        } else {
                            let a463 = v4;
                            let a464 = 168u64;
                            if nat_eq(a463, a464) {
                                true
                            } else {
                                let a465 = v4;
                                let a466 = 169u64;
                                if nat_eq(a465, a466) {
                                    true
                                } else {
                                    let a467 = v4;
                                    let a468 = 175u64;
                                    nat_eq(a467, a468)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        let a469 = v3;
                        let a470 = 129u64;
                        if if nat_eq(a469, a470) {
                            let a471 = v4;
                            let a472 = 159u64;
                            nat_eq(a471, a472)
                        } else {
                            false
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    }
                } else {
                    let a473 = v2;
                    let a474 = 227u64;
                    if if nat_eq(a473, a474) {
                        let a475 = v3;
                        let a476 = 128u64;
                        if nat_eq(a475, a476) {
                            let a477 = v4;
                            let a478 = 128u64;
                            nat_eq(a477, a478)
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

pub fn f50(v0: u64) -> u64 {
    let a479 = v0;
    let a480 = 128u64;
    if nat_lt(a479, a480) {
        1u64
    } else {
        let a481 = v0;
        let a482 = 224u64;
        if nat_lt(a481, a482) {
            2u64
        } else {
            let a483 = v0;
            let a484 = 240u64;
            if nat_lt(a483, a484) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f51(v0: Bytes, v1: u64) -> R<u64> {
    let m487 = {
        let a485 = v0;
        let a486 = v1;
        index_bytes(a485, a486)
    };
    match m487 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a532 = {
                let a508 = {
                    let a496 = {
                        let a490 = {
                            let a488 = v3;
                            let a489 = 128u8;
                            fixed_u8::bit_and(a488, a489)
                        };
                        let a491 = 128u8;
                        if equal(a490, a491) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a497 = {
                        let a494 = {
                            let a492 = v3;
                            let a493 = 64u8;
                            fixed_u8::bit_and(a492, a493)
                        };
                        let a495 = 64u8;
                        if equal(a494, a495) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a496, a497)?
                };
                let a509 = {
                    let a506 = {
                        let a500 = {
                            let a498 = v3;
                            let a499 = 32u8;
                            fixed_u8::bit_and(a498, a499)
                        };
                        let a501 = 32u8;
                        if equal(a500, a501) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a507 = {
                        let a504 = {
                            let a502 = v3;
                            let a503 = 16u8;
                            fixed_u8::bit_and(a502, a503)
                        };
                        let a505 = 16u8;
                        if equal(a504, a505) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a506, a507)?
                };
                nat_add(a508, a509)?
            };
            let a533 = {
                let a530 = {
                    let a518 = {
                        let a512 = {
                            let a510 = v3;
                            let a511 = 8u8;
                            fixed_u8::bit_and(a510, a511)
                        };
                        let a513 = 8u8;
                        if equal(a512, a513) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a519 = {
                        let a516 = {
                            let a514 = v3;
                            let a515 = 4u8;
                            fixed_u8::bit_and(a514, a515)
                        };
                        let a517 = 4u8;
                        if equal(a516, a517) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a518, a519)?
                };
                let a531 = {
                    let a528 = {
                        let a522 = {
                            let a520 = v3;
                            let a521 = 2u8;
                            fixed_u8::bit_and(a520, a521)
                        };
                        let a523 = 2u8;
                        if equal(a522, a523) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a529 = {
                        let a526 = {
                            let a524 = v3;
                            let a525 = 1u8;
                            fixed_u8::bit_and(a524, a525)
                        };
                        let a527 = 1u8;
                        if equal(a526, a527) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a528, a529)?
                };
                nat_add(a530, a531)?
            };
            nat_add(a532, a533)
        }
    }
}

pub fn f52(v0: Bytes, v1: u64) -> R<u64> {
    let a534 = v1;
    let a535 = 0u64;
    if nat_eq(a534, a535) {
        Ok(0u64)
    } else {
        if f55(f51(v0.clone(), {
            let a536 = v1;
            let a537 = 1u64;
            nat_sub(a536, a537)
        })?) {
            Ok(1u64)
        } else {
            let a538 = 2u64;
            let a539 = v1;
            if if nat_le(a538, a539) {
                let a542 = f49(v0.clone(), {
                    let a540 = v1;
                    let a541 = 2u64;
                    nat_sub(a540, a541)
                })?;
                let a543 = 2u64;
                nat_eq(a542, a543)
            } else {
                false
            } {
                Ok(2u64)
            } else {
                let a544 = 3u64;
                let a545 = v1;
                if if nat_le(a544, a545) {
                    let a548 = f49(v0, {
                        let a546 = v1;
                        let a547 = 3u64;
                        nat_sub(a546, a547)
                    })?;
                    let a549 = 3u64;
                    nat_eq(a548, a549)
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

pub fn f53(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a550 = v0;
        utf8_encode(a550)
    };
    let v3: Bytes = {
        let a551 = v1;
        utf8_encode(a551)
    };
    if f41(v2.clone(), 0u64, v3.clone()) {
        Some(f17(v2.clone(), {
            let a552 = v3;
            length_bytes(a552)
        }, {
            let a553 = v2;
            length_bytes(a553)
        }))
    } else {
        None::<Str>
    }
}

pub fn f54(v0: Str) -> R<bool> {
    let a554 = f56(v0)?;
    let a555 = 128u64;
    Ok(nat_lt(a554, a555))
}

pub fn f55(v0: u64) -> bool {
    let a556 = v0;
    let a557 = 32u64;
    if nat_eq(a556, a557) {
        true
    } else {
        let a558 = 9u64;
        let a559 = v0;
        if nat_le(a558, a559) {
            let a560 = v0;
            let a561 = 13u64;
            nat_le(a560, a561)
        } else {
            false
        }
    }
}

pub fn f56(v0: Str) -> R<u64> {
    f51({
        let a562 = v0;
        utf8_encode(a562)
    }, 0u64)
}

pub fn run(p0: Str) -> R<Option<Adt0>> {
    f0(p0)
}
