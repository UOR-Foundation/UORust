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
    C0(Str, Str, Str, u64),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(Str, Str),
}

pub fn f0(v0: Adt0) -> R<Option<List<Str>>> {
    let a4 = {
        let a2 = match v0.clone() {
            Adt0::C0(h1, _, _, _) => {
                h1
            }
        };
        let a3 = Str::lit("LLV7005");
        equal(a2, a3)
    };
    if bool_not(a4) {
        Ok(None::<List<Str>>)
    } else {
        let m5 = f1(v0)?;
        match m5 {
            None => {
                Ok(None::<List<Str>>)
            }
            Some(v1) => {
                let v2: Adt1 = v1;
                let _: Str = match v2.clone() {
                    Adt1::C0(h6, _) => {
                        h6
                    }
                };
                let v4: Str = match v2 {
                    Adt1::C0(_, h7) => {
                        h7
                    }
                };
                let m8 = f2(v4)?;
                match m8 {
                    None => {
                        Ok(None::<List<Str>>)
                    }
                    Some(v5) => {
                        let v6: Adt1 = v5;
                        let v7: Str = match v6.clone() {
                            Adt1::C0(h9, _) => {
                                h9
                            }
                        };
                        let _: Str = match v6 {
                            Adt1::C0(_, h10) => {
                                h10
                            }
                        };
                        Ok(Some(f3(f4(f5(f6(v7, Str::lit(","))?)?))))
                    }
                }
            }
        }
    }
}

pub fn f1(v0: Adt0) -> R<Option<Adt1>> {
    let m12 = f7(match v0.clone() {
        Adt0::C0(_, h11, _, _) => {
            h11
        }
    }, Str::lit("observed ["))?;
    match m12 {
        None => {
            Ok(None::<Adt1>)
        }
        Some(v1) => {
            Ok(Some(Adt1::C0(f8(match v0.clone() {
                Adt0::C0(_, h13, _, _) => {
                    h13
                }
            }, 0u64, v1), f8(match v0.clone() {
                Adt0::C0(_, h14, _, _) => {
                    h14
                }
            }, {
                let a15 = v1;
                let a16 = f9(Str::lit("observed ["));
                nat_add(a15, a16)?
            }, f9(match v0 {
                Adt0::C0(_, h17, _, _) => {
                    h17
                }
            })))))
        }
    }
}

pub fn f2(v0: Str) -> R<Option<Adt1>> {
    let m18 = f10(v0.clone(), Str::lit("]"))?;
    match m18 {
        None => {
            Ok(None::<Adt1>)
        }
        Some(v1) => {
            Ok(Some(Adt1::C0(f8(v0.clone(), 0u64, v1), f8(v0.clone(), {
                let a19 = v1;
                let a20 = f9(Str::lit("]"));
                nat_add(a19, a20)?
            }, f9(v0)))))
        }
    }
}

pub fn f3(v0: List<Str>) -> List<Str> {
    let m21 = v0;
    match m21.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            List::cons(v1, f3(v2))
        }
    }
}

pub fn f4(v0: List<Str>) -> List<Str> {
    let m22 = v0;
    match m22.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            let a25 = {
                let a23 = v1.clone();
                let a24 = Str::lit("");
                equal(a23, a24)
            };
            if bool_not(a25) {
                List::cons(v1, f4(v2))
            } else {
                f4(v2)
            }
        }
    }
}

pub fn f5(v0: List<Str>) -> R<List<Str>> {
    let m26 = v0;
    match m26.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f11(v1)?, f5(v2)?))
        }
    }
}

pub fn f6(v0: Str, v1: Str) -> R<List<Str>> {
    let v2: Bytes = {
        let a27 = v0.clone();
        utf8_encode(a27)
    };
    let v3: Bytes = {
        let a28 = v1;
        utf8_encode(a28)
    };
    let a30 = {
        let a29 = v3.clone();
        length_bytes(a29)
    };
    let a31 = 0u64;
    if nat_eq(a30, a31) {
        Ok(List::cons(Str::lit(""), {
            let a32 = f12(v0)?;
            let a33 = List::cons(Str::lit(""), List::<Str>::nil());
            append_list(a32, a33)
        }))
    } else {
        f13({
            let a35 = {
                let a34 = v2.clone();
                length_bytes(a34)
            };
            let a36 = 1u64;
            nat_add(a35, a36)?
        }, v2, v3, 0u64, 0u64)
    }
}

pub fn f7(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a37 = v0;
        utf8_encode(a37)
    };
    let v3: Bytes = {
        let a38 = v1;
        utf8_encode(a38)
    };
    let v4: u64 = {
        let a39 = v2.clone();
        length_bytes(a39)
    };
    let v5: u64 = {
        let a40 = v3.clone();
        length_bytes(a40)
    };
    let a41 = v5;
    let a42 = v4;
    if nat_le(a41, a42) {
        Ok(f14({
            let a43 = v4;
            let a44 = 1u64;
            nat_add(a43, a44)?
        }, v2, v3, {
            let a45 = v4;
            let a46 = v5;
            nat_sub(a45, a46)
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f8(v0: Str, v1: u64, v2: u64) -> Str {
    f15({
        let a47 = v0;
        utf8_encode(a47)
    }, v1, v2)
}

pub fn f9(v0: Str) -> u64 {
    let a49 = {
        let a48 = v0;
        utf8_encode(a48)
    };
    length_bytes(a49)
}

pub fn f10(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a50 = v0;
        utf8_encode(a50)
    };
    f16({
        let a52 = {
            let a51 = v2.clone();
            length_bytes(a51)
        };
        let a53 = 1u64;
        nat_add(a52, a53)?
    }, v2, {
        let a54 = v1;
        utf8_encode(a54)
    }, 0u64)
}

pub fn f11(v0: Str) -> R<Str> {
    f17(f18(v0)?)
}

pub fn f12(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a55 = v0;
        utf8_encode(a55)
    };
    f19({
        let a56 = v1.clone();
        length_bytes(a56)
    }, v1, 0u64)
}

pub fn f13(v0: u64, v1: Bytes, v2: Bytes, v3: u64, v4: u64) -> R<List<Str>> {
    let m57 = v0;
    if m57 == 0 {
        Ok(List::cons(f15(v1.clone(), v3, {
            let a58 = v1;
            length_bytes(a58)
        }), List::<Str>::nil()))
    } else {
        let v5 = m57 - 1;
        let a63 = {
            let a59 = v1.clone();
            length_bytes(a59)
        };
        let a64 = {
            let a61 = v4;
            let a62 = {
                let a60 = v2.clone();
                length_bytes(a60)
            };
            nat_add(a61, a62)?
        };
        if nat_lt(a63, a64) {
            Ok(List::cons(f15(v1.clone(), v3, {
                let a65 = v1;
                length_bytes(a65)
            }), List::<Str>::nil()))
        } else {
            if f20(v1.clone(), v4, v2.clone()) {
                Ok(List::cons(f15(v1.clone(), v3, v4), f13(v5, v1, v2.clone(), {
                    let a67 = v4;
                    let a68 = {
                        let a66 = v2.clone();
                        length_bytes(a66)
                    };
                    nat_add(a67, a68)?
                }, {
                    let a70 = v4;
                    let a71 = {
                        let a69 = v2;
                        length_bytes(a69)
                    };
                    nat_add(a70, a71)?
                })?))
            } else {
                f13(v5, v1, v2, v3, {
                    let a72 = v4;
                    let a73 = 1u64;
                    nat_add(a72, a73)?
                })
            }
        }
    }
}

pub fn f14(p80: u64, v1: Bytes, v2: Bytes, p81: u64) -> Option<u64> {
    let m79 = (p80, p81);
    {
        let mut m79 = m79;
        loop {
            let step = {
                let (v0, v3) = m79;
                let m74 = v0;
                if m74 == 0 {
                    Err::<(u64, u64), Option<u64>>(None::<u64>)
                } else {
                    let v4 = m74 - 1;
                    if f20(v1.clone(), v3, v2.clone()) {
                        Err::<(u64, u64), Option<u64>>(Some(v3))
                    } else {
                        let a75 = v3;
                        let a76 = 0u64;
                        if nat_eq(a75, a76) {
                            Err::<(u64, u64), Option<u64>>(None::<u64>)
                        } else {
                            Ok::<(u64, u64), Option<u64>>((v4, {
                                let a77 = v3;
                                let a78 = 1u64;
                                nat_sub(a77, a78)
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m79 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f15(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m87 = {
        let a84 = v0;
        let a85 = v1;
        let a86 = {
            let a82 = v2;
            let a83 = v1;
            nat_sub(a82, a83)
        };
        slice_bytes(a84, a85, a86)
    };
    match m87 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m89 = {
                let a88 = v3;
                utf8_decode(a88)
            };
            match m89 {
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

pub fn f16(p100: u64, v1: Bytes, v2: Bytes, p101: u64) -> R<Option<u64>> {
    let m99 = (p100, p101);
    {
        let mut m99 = m99;
        loop {
            let step = {
                let (v0, v3) = m99;
                let m90 = v0;
                if m90 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m90 - 1;
                    let a95 = {
                        let a91 = v1.clone();
                        length_bytes(a91)
                    };
                    let a96 = {
                        let a93 = v3;
                        let a94 = {
                            let a92 = v2.clone();
                            length_bytes(a92)
                        };
                        nat_add(a93, a94)?
                    };
                    if nat_lt(a95, a96) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f20(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a97 = v3;
                                let a98 = 1u64;
                                nat_add(a97, a98)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m99 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f17(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a102 = v0;
        utf8_encode(a102)
    };
    let v2: u64 = {
        let a103 = v1.clone();
        length_bytes(a103)
    };
    Ok(f15(v1.clone(), 0u64, f21(v2, v1, v2)?))
}

pub fn f18(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a104 = v0;
        utf8_encode(a104)
    };
    let v2: u64 = {
        let a105 = v1.clone();
        length_bytes(a105)
    };
    Ok(f15(v1.clone(), f22(v2, v1, 0u64)?, v2))
}

pub fn f19(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m106 = v0;
    if m106 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m106 - 1;
        let a108 = {
            let a107 = v1.clone();
            length_bytes(a107)
        };
        let a109 = v2;
        if nat_le(a108, a109) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f23(f24(v1.clone(), v2)?);
            Ok(List::cons(f15(v1.clone(), v2, {
                let a110 = v2;
                let a111 = v4;
                nat_add(a110, a111)?
            }), f19(v3, v1, {
                let a112 = v2;
                let a113 = v4;
                nat_add(a112, a113)?
            })?))
        }
    }
}

pub fn f20(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m118 = {
        let a115 = v0;
        let a116 = v1;
        let a117 = {
            let a114 = v2.clone();
            length_bytes(a114)
        };
        slice_bytes(a115, a116, a117)
    };
    match m118 {
        None => {
            false
        }
        Some(v3) => {
            let a119 = v3;
            let a120 = v2;
            equal(a119, a120)
        }
    }
}

pub fn f21(p127: u64, v1: Bytes, p128: u64) -> R<u64> {
    let m126 = (p127, p128);
    {
        let mut m126 = m126;
        loop {
            let step = {
                let (v0, v2) = m126;
                let m121 = v0;
                if m121 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m121 - 1;
                    let v4: u64 = f25(v1.clone(), v2)?;
                    let a122 = v4;
                    let a123 = 0u64;
                    if nat_eq(a122, a123) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a124 = v2;
                            let a125 = v4;
                            nat_sub(a124, a125)
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m126 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f22(p135: u64, v1: Bytes, p136: u64) -> R<u64> {
    let m134 = (p135, p136);
    {
        let mut m134 = m134;
        loop {
            let step = {
                let (v0, v2) = m134;
                let m129 = v0;
                if m129 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m129 - 1;
                    let v4: u64 = f26(v1.clone(), v2)?;
                    let a130 = v4;
                    let a131 = 0u64;
                    if nat_eq(a130, a131) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a132 = v2;
                            let a133 = v4;
                            nat_add(a132, a133)?
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m134 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f23(v0: u64) -> u64 {
    let a137 = v0;
    let a138 = 128u64;
    if nat_lt(a137, a138) {
        1u64
    } else {
        let a139 = v0;
        let a140 = 224u64;
        if nat_lt(a139, a140) {
            2u64
        } else {
            let a141 = v0;
            let a142 = 240u64;
            if nat_lt(a141, a142) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f24(v0: Bytes, v1: u64) -> R<u64> {
    let m145 = {
        let a143 = v0;
        let a144 = v1;
        index_bytes(a143, a144)
    };
    match m145 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a190 = {
                let a166 = {
                    let a154 = {
                        let a148 = {
                            let a146 = v3;
                            let a147 = 128u8;
                            fixed_u8::bit_and(a146, a147)
                        };
                        let a149 = 128u8;
                        if equal(a148, a149) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a155 = {
                        let a152 = {
                            let a150 = v3;
                            let a151 = 64u8;
                            fixed_u8::bit_and(a150, a151)
                        };
                        let a153 = 64u8;
                        if equal(a152, a153) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a154, a155)?
                };
                let a167 = {
                    let a164 = {
                        let a158 = {
                            let a156 = v3;
                            let a157 = 32u8;
                            fixed_u8::bit_and(a156, a157)
                        };
                        let a159 = 32u8;
                        if equal(a158, a159) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a165 = {
                        let a162 = {
                            let a160 = v3;
                            let a161 = 16u8;
                            fixed_u8::bit_and(a160, a161)
                        };
                        let a163 = 16u8;
                        if equal(a162, a163) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a164, a165)?
                };
                nat_add(a166, a167)?
            };
            let a191 = {
                let a188 = {
                    let a176 = {
                        let a170 = {
                            let a168 = v3;
                            let a169 = 8u8;
                            fixed_u8::bit_and(a168, a169)
                        };
                        let a171 = 8u8;
                        if equal(a170, a171) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a177 = {
                        let a174 = {
                            let a172 = v3;
                            let a173 = 4u8;
                            fixed_u8::bit_and(a172, a173)
                        };
                        let a175 = 4u8;
                        if equal(a174, a175) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a176, a177)?
                };
                let a189 = {
                    let a186 = {
                        let a180 = {
                            let a178 = v3;
                            let a179 = 2u8;
                            fixed_u8::bit_and(a178, a179)
                        };
                        let a181 = 2u8;
                        if equal(a180, a181) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a187 = {
                        let a184 = {
                            let a182 = v3;
                            let a183 = 1u8;
                            fixed_u8::bit_and(a182, a183)
                        };
                        let a185 = 1u8;
                        if equal(a184, a185) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a186, a187)?
                };
                nat_add(a188, a189)?
            };
            nat_add(a190, a191)
        }
    }
}

pub fn f25(v0: Bytes, v1: u64) -> R<u64> {
    let a192 = v1;
    let a193 = 0u64;
    if nat_eq(a192, a193) {
        Ok(0u64)
    } else {
        if f27(f24(v0.clone(), {
            let a194 = v1;
            let a195 = 1u64;
            nat_sub(a194, a195)
        })?) {
            Ok(1u64)
        } else {
            let a196 = 2u64;
            let a197 = v1;
            if if nat_le(a196, a197) {
                let a200 = f26(v0.clone(), {
                    let a198 = v1;
                    let a199 = 2u64;
                    nat_sub(a198, a199)
                })?;
                let a201 = 2u64;
                nat_eq(a200, a201)
            } else {
                false
            } {
                Ok(2u64)
            } else {
                let a202 = 3u64;
                let a203 = v1;
                if if nat_le(a202, a203) {
                    let a206 = f26(v0, {
                        let a204 = v1;
                        let a205 = 3u64;
                        nat_sub(a204, a205)
                    })?;
                    let a207 = 3u64;
                    nat_eq(a206, a207)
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

pub fn f26(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f24(v0.clone(), v1)?;
    let v3: u64 = f24(v0.clone(), {
        let a208 = v1;
        let a209 = 1u64;
        nat_add(a208, a209)?
    })?;
    let v4: u64 = f24(v0, {
        let a210 = v1;
        let a211 = 2u64;
        nat_add(a210, a211)?
    })?;
    if f27(v2) {
        Ok(1u64)
    } else {
        let a212 = v2;
        let a213 = 194u64;
        if nat_eq(a212, a213) {
            let a214 = v3;
            let a215 = 133u64;
            if if nat_eq(a214, a215) {
                true
            } else {
                let a216 = v3;
                let a217 = 160u64;
                nat_eq(a216, a217)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            let a218 = v2;
            let a219 = 225u64;
            if nat_eq(a218, a219) {
                let a220 = v3;
                let a221 = 154u64;
                if if nat_eq(a220, a221) {
                    let a222 = v4;
                    let a223 = 128u64;
                    nat_eq(a222, a223)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                let a224 = v2;
                let a225 = 226u64;
                if nat_eq(a224, a225) {
                    let a226 = v3;
                    let a227 = 128u64;
                    if nat_eq(a226, a227) {
                        let a228 = 128u64;
                        let a229 = v4;
                        if if if nat_le(a228, a229) {
                            let a230 = v4;
                            let a231 = 138u64;
                            nat_le(a230, a231)
                        } else {
                            false
                        } {
                            true
                        } else {
                            let a232 = v4;
                            let a233 = 168u64;
                            if nat_eq(a232, a233) {
                                true
                            } else {
                                let a234 = v4;
                                let a235 = 169u64;
                                if nat_eq(a234, a235) {
                                    true
                                } else {
                                    let a236 = v4;
                                    let a237 = 175u64;
                                    nat_eq(a236, a237)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        let a238 = v3;
                        let a239 = 129u64;
                        if if nat_eq(a238, a239) {
                            let a240 = v4;
                            let a241 = 159u64;
                            nat_eq(a240, a241)
                        } else {
                            false
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    }
                } else {
                    let a242 = v2;
                    let a243 = 227u64;
                    if if nat_eq(a242, a243) {
                        let a244 = v3;
                        let a245 = 128u64;
                        if nat_eq(a244, a245) {
                            let a246 = v4;
                            let a247 = 128u64;
                            nat_eq(a246, a247)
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

pub fn f27(v0: u64) -> bool {
    let a248 = v0;
    let a249 = 32u64;
    if nat_eq(a248, a249) {
        true
    } else {
        let a250 = 9u64;
        let a251 = v0;
        if nat_le(a250, a251) {
            let a252 = v0;
            let a253 = 13u64;
            nat_le(a252, a253)
        } else {
            false
        }
    }
}

pub fn run(p0: Adt0) -> R<Option<List<Str>>> {
    f0(p0)
}
