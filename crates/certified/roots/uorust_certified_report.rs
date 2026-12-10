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
    C0(Str),
    C1(Str),
}

#[derive(Clone)]
pub enum Adt1 {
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
}

#[derive(Clone)]
pub enum Adt2 {
    C0,
    C1,
}

#[derive(Clone)]
pub enum Adt3 {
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
}

#[derive(Clone)]
pub enum Adt4 {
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
}

#[derive(Clone)]
pub enum Adt5 {
    C0,
    C1,
    C2,
    C3,
}

#[derive(Clone)]
pub enum Adt6 {
    C0,
    C1,
    C2,
}

#[derive(Clone)]
pub enum Adt7 {
    C0,
    C1,
    C2,
    C3,
    C4,
    C5,
    C6,
    C7,
}

#[derive(Clone)]
pub enum Adt8 {
    C0,
    C1,
    C2,
}

#[derive(Clone)]
pub enum Adt9 {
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
}

#[derive(Clone)]
pub enum Adt10 {
    C0,
    C1,
    C2,
    C3,
    C4,
    C5,
    C6,
}

#[derive(Clone)]
pub enum Adt11 {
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
}

#[derive(Clone)]
pub enum Adt12 {
    C0,
    C1,
    C2,
}

#[derive(Clone)]
pub enum Adt13 {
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
}

pub fn f0() -> R<Str> {
    let v0: List<(Str, Adt0)> = f1();
    let v1: u64 = {
        let a1 = f2(v0.clone());
        length_list(a1)
    };
    let v2: Str = {
        let a7 = {
            let a5 = List::cons(Str::lit("# MIR kinds at toolchain "), List::cons(f3(), List::cons(Str::lit(": "), List::<Str>::nil())));
            let a6 = {
                let a3 = List::cons(f4(v1)?, List::cons(Str::lit(" of "), List::<Str>::nil()));
                let a4 = List::cons(f4({
                    let a2 = v0.clone();
                    length_list(a2)
                })?, List::cons(Str::lit(" lowered; every other kind is a\u{a}# residue row that names it.\u{a}"), List::<Str>::nil()));
                append_list(a3, a4)
            };
            append_list(a5, a6)
        };
        let a8 = Str::lit("");
        join(a7, a8)
    };
    let v3: Str = f5(v0, v2, v1);
    Ok(v3)
}

pub fn f1() -> List<(Str, Adt0)> {
    let v0: List<(Str, Adt0)> = List::<(Str, Adt0)>::nil();
    let v1: List<(Str, Adt0)> = {
        let a9 = v0;
        let a10 = f6(f7());
        append_list(a9, a10)
    };
    let v2: List<(Str, Adt0)> = {
        let a11 = v1;
        let a12 = f8(f9());
        append_list(a11, a12)
    };
    let v3: List<(Str, Adt0)> = {
        let a13 = v2;
        let a14 = f10(f11());
        append_list(a13, a14)
    };
    let v4: List<(Str, Adt0)> = {
        let a15 = v3;
        let a16 = f12(f13());
        append_list(a15, a16)
    };
    let v5: List<(Str, Adt0)> = {
        let a17 = v4;
        let a18 = f14(f15());
        append_list(a17, a18)
    };
    let v6: List<(Str, Adt0)> = {
        let a19 = v5;
        let a20 = f16(f17());
        append_list(a19, a20)
    };
    let v7: List<(Str, Adt0)> = {
        let a21 = v6;
        let a22 = f18(f19());
        append_list(a21, a22)
    };
    let v8: List<(Str, Adt0)> = {
        let a23 = v7;
        let a24 = f20(f21());
        append_list(a23, a24)
    };
    let v9: List<(Str, Adt0)> = {
        let a25 = v8;
        let a26 = f22(f23());
        append_list(a25, a26)
    };
    let v10: List<(Str, Adt0)> = {
        let a27 = v9;
        let a28 = f24(f25());
        append_list(a27, a28)
    };
    let v11: List<(Str, Adt0)> = {
        let a29 = v10;
        let a30 = f26(f27());
        append_list(a29, a30)
    };
    let v12: List<(Str, Adt0)> = {
        let a31 = v11;
        let a32 = f28(f29());
        append_list(a31, a32)
    };
    let v13: List<(Str, Adt0)> = {
        let a33 = v12;
        let a34 = f30(f31());
        append_list(a33, a34)
    };
    v13
}

pub fn f2(v0: List<(Str, Adt0)>) -> List<(Str, Adt0)> {
    let m35 = v0;
    match m35.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            let _: Str = {
                let (h36, _) = v1.clone();
                h36
            };
            let v4: Adt0 = {
                let (_, h37) = v1.clone();
                h37
            };
            if f32(v4) {
                List::cons(v1, f2(v2))
            } else {
                f2(v2)
            }
        }
    }
}

pub fn f3() -> Str {
    Str::lit("1.97.1")
}

pub fn f4(v0: u64) -> R<Str> {
    Ok(f33({
        let a38 = v0;
        let a39 = 1u64;
        nat_add(a38, a39)?
    }, v0))
}

pub fn f5(p57: List<(Str, Adt0)>, p58: Str, v2: u64) -> Str {
    let m56 = (p57, p58);
    {
        let mut m56 = m56;
        loop {
            let step = {
                let (v0, v1) = m56;
                let m40 = v0;
                match m40.uncons() {
                    None => {
                        Err::<(List<(Str, Adt0)>, Str), Str>(v1)
                    }
                    Some((v3, v4)) => {
                        let v5: Str = {
                            let (h41, _) = v3;
                            h41
                        };
                        let v6: Adt0 = {
                            let (_, h42) = v3;
                            h42
                        };
                        let m43 = v6;
                        match m43 {
                            Adt0::C0(v7) => {
                                let v8: Str = {
                                    let a48 = List::cons(v1, List::cons({
                                        let a46 = {
                                            let a44 = List::cons(Str::lit("#   "), List::cons(v5, List::<Str>::nil()));
                                            let a45 = List::cons(Str::lit(": lowered: "), List::cons(v7, List::cons(Str::lit("\u{a}"), List::<Str>::nil())));
                                            append_list(a44, a45)
                                        };
                                        let a47 = Str::lit("");
                                        join(a46, a47)
                                    }, List::<Str>::nil()));
                                    let a49 = Str::lit("");
                                    join(a48, a49)
                                };
                                Ok::<(List<(Str, Adt0)>, Str), Str>((v4, v8))
                            }
                            Adt0::C1(v9) => {
                                let v10: Str = {
                                    let a54 = List::cons(v1, List::cons({
                                        let a52 = {
                                            let a50 = List::cons(Str::lit("#   "), List::cons(v5, List::<Str>::nil()));
                                            let a51 = List::cons(Str::lit(": residue: "), List::cons(v9, List::cons(Str::lit("\u{a}"), List::<Str>::nil())));
                                            append_list(a50, a51)
                                        };
                                        let a53 = Str::lit("");
                                        join(a52, a53)
                                    }, List::<Str>::nil()));
                                    let a55 = Str::lit("");
                                    join(a54, a55)
                                };
                                Ok::<(List<(Str, Adt0)>, Str), Str>((v4, v10))
                            }
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m56 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f6(v0: List<Adt1>) -> List<(Str, Adt0)> {
    let m59 = v0;
    match m59.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons((f34(v1.clone()), f35(v1)), f6(v2))
        }
    }
}

pub fn f7() -> List<Adt1> {
    let a64 = {
        let a60 = List::cons(Adt1::C0, List::cons(Adt1::C1, List::cons(Adt1::C2, List::<Adt1>::nil())));
        let a61 = List::cons(Adt1::C3, List::cons(Adt1::C4, List::cons(Adt1::C5, List::<Adt1>::nil())));
        append_list(a60, a61)
    };
    let a65 = {
        let a62 = List::cons(Adt1::C6, List::cons(Adt1::C7, List::cons(Adt1::C8, List::<Adt1>::nil())));
        let a63 = List::cons(Adt1::C9, List::cons(Adt1::C10, List::cons(Adt1::C11, List::<Adt1>::nil())));
        append_list(a62, a63)
    };
    append_list(a64, a65)
}

pub fn f8(v0: List<Adt2>) -> List<(Str, Adt0)> {
    let m66 = v0;
    match m66.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons((f36(v1.clone()), f37(v1)), f8(v2))
        }
    }
}

pub fn f9() -> List<Adt2> {
    List::cons(Adt2::C0, List::cons(Adt2::C1, List::<Adt2>::nil()))
}

pub fn f10(v0: List<Adt3>) -> List<(Str, Adt0)> {
    let m67 = v0;
    match m67.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons((f38(v1.clone()), f39(v1)), f10(v2))
        }
    }
}

pub fn f11() -> List<Adt3> {
    let a72 = {
        let a68 = List::cons(Adt3::C0, List::cons(Adt3::C1, List::cons(Adt3::C2, List::<Adt3>::nil())));
        let a69 = List::cons(Adt3::C3, List::cons(Adt3::C4, List::cons(Adt3::C5, List::cons(Adt3::C6, List::<Adt3>::nil()))));
        append_list(a68, a69)
    };
    let a73 = {
        let a70 = List::cons(Adt3::C7, List::cons(Adt3::C8, List::cons(Adt3::C9, List::cons(Adt3::C10, List::<Adt3>::nil()))));
        let a71 = List::cons(Adt3::C11, List::cons(Adt3::C12, List::cons(Adt3::C13, List::cons(Adt3::C14, List::<Adt3>::nil()))));
        append_list(a70, a71)
    };
    append_list(a72, a73)
}

pub fn f12(v0: List<Adt4>) -> List<(Str, Adt0)> {
    let m74 = v0;
    match m74.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons((f40(v1.clone()), f41(v1)), f12(v2))
        }
    }
}

pub fn f13() -> List<Adt4> {
    let a79 = {
        let a75 = List::cons(Adt4::C0, List::cons(Adt4::C1, List::cons(Adt4::C2, List::<Adt4>::nil())));
        let a76 = List::cons(Adt4::C3, List::cons(Adt4::C4, List::cons(Adt4::C5, List::<Adt4>::nil())));
        append_list(a75, a76)
    };
    let a80 = {
        let a77 = List::cons(Adt4::C6, List::cons(Adt4::C7, List::cons(Adt4::C8, List::<Adt4>::nil())));
        let a78 = List::cons(Adt4::C9, List::cons(Adt4::C10, List::cons(Adt4::C11, List::cons(Adt4::C12, List::<Adt4>::nil()))));
        append_list(a77, a78)
    };
    append_list(a79, a80)
}

pub fn f14(v0: List<Adt5>) -> List<(Str, Adt0)> {
    let m81 = v0;
    match m81.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons((f42(v1.clone()), f43(v1)), f14(v2))
        }
    }
}

pub fn f15() -> List<Adt5> {
    let a82 = List::cons(Adt5::C0, List::cons(Adt5::C1, List::<Adt5>::nil()));
    let a83 = List::cons(Adt5::C2, List::cons(Adt5::C3, List::<Adt5>::nil()));
    append_list(a82, a83)
}

pub fn f16(v0: List<Adt6>) -> List<(Str, Adt0)> {
    let m84 = v0;
    match m84.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons((f44(v1.clone()), f45(v1)), f16(v2))
        }
    }
}

pub fn f17() -> List<Adt6> {
    let a85 = List::cons(Adt6::C0, List::<Adt6>::nil());
    let a86 = List::cons(Adt6::C1, List::cons(Adt6::C2, List::<Adt6>::nil()));
    append_list(a85, a86)
}

pub fn f18(v0: List<Adt7>) -> List<(Str, Adt0)> {
    let m87 = v0;
    match m87.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons((f46(v1.clone()), f47(v1)), f18(v2))
        }
    }
}

pub fn f19() -> List<Adt7> {
    let a88 = List::cons(Adt7::C0, List::cons(Adt7::C1, List::cons(Adt7::C2, List::cons(Adt7::C3, List::<Adt7>::nil()))));
    let a89 = List::cons(Adt7::C4, List::cons(Adt7::C5, List::cons(Adt7::C6, List::cons(Adt7::C7, List::<Adt7>::nil()))));
    append_list(a88, a89)
}

pub fn f20(v0: List<Adt8>) -> List<(Str, Adt0)> {
    let m90 = v0;
    match m90.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons((f48(v1.clone()), f49(v1)), f20(v2))
        }
    }
}

pub fn f21() -> List<Adt8> {
    let a91 = List::cons(Adt8::C0, List::<Adt8>::nil());
    let a92 = List::cons(Adt8::C1, List::cons(Adt8::C2, List::<Adt8>::nil()));
    append_list(a91, a92)
}

pub fn f22(v0: List<Adt9>) -> List<(Str, Adt0)> {
    let m93 = v0;
    match m93.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons((f50(v1.clone()), f51(v1)), f22(v2))
        }
    }
}

pub fn f23() -> List<Adt9> {
    let a98 = {
        let a94 = List::cons(Adt9::C0, List::cons(Adt9::C1, List::<Adt9>::nil()));
        let a95 = List::cons(Adt9::C2, List::cons(Adt9::C3, List::cons(Adt9::C4, List::<Adt9>::nil())));
        append_list(a94, a95)
    };
    let a99 = {
        let a96 = List::cons(Adt9::C5, List::cons(Adt9::C6, List::cons(Adt9::C7, List::<Adt9>::nil())));
        let a97 = List::cons(Adt9::C8, List::cons(Adt9::C9, List::cons(Adt9::C10, List::<Adt9>::nil())));
        append_list(a96, a97)
    };
    append_list(a98, a99)
}

pub fn f24(v0: List<Adt10>) -> List<(Str, Adt0)> {
    let m100 = v0;
    match m100.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons((f52(v1.clone()), f53(v1)), f24(v2))
        }
    }
}

pub fn f25() -> List<Adt10> {
    let a103 = List::cons(Adt10::C0, List::cons(Adt10::C1, List::cons(Adt10::C2, List::<Adt10>::nil())));
    let a104 = {
        let a101 = List::cons(Adt10::C3, List::cons(Adt10::C4, List::<Adt10>::nil()));
        let a102 = List::cons(Adt10::C5, List::cons(Adt10::C6, List::<Adt10>::nil()));
        append_list(a101, a102)
    };
    append_list(a103, a104)
}

pub fn f26(v0: List<Adt11>) -> List<(Str, Adt0)> {
    let m105 = v0;
    match m105.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons((f54(v1.clone()), f55(v1)), f26(v2))
        }
    }
}

pub fn f27() -> List<Adt11> {
    let a118 = {
        let a110 = {
            let a106 = List::cons(Adt11::C0, List::cons(Adt11::C1, List::cons(Adt11::C2, List::<Adt11>::nil())));
            let a107 = List::cons(Adt11::C3, List::cons(Adt11::C4, List::cons(Adt11::C5, List::<Adt11>::nil())));
            append_list(a106, a107)
        };
        let a111 = {
            let a108 = List::cons(Adt11::C6, List::cons(Adt11::C7, List::cons(Adt11::C8, List::<Adt11>::nil())));
            let a109 = List::cons(Adt11::C9, List::cons(Adt11::C10, List::cons(Adt11::C11, List::cons(Adt11::C12, List::<Adt11>::nil()))));
            append_list(a108, a109)
        };
        append_list(a110, a111)
    };
    let a119 = {
        let a116 = {
            let a112 = List::cons(Adt11::C13, List::cons(Adt11::C14, List::cons(Adt11::C15, List::<Adt11>::nil())));
            let a113 = List::cons(Adt11::C16, List::cons(Adt11::C17, List::cons(Adt11::C18, List::<Adt11>::nil())));
            append_list(a112, a113)
        };
        let a117 = {
            let a114 = List::cons(Adt11::C19, List::cons(Adt11::C20, List::cons(Adt11::C21, List::<Adt11>::nil())));
            let a115 = List::cons(Adt11::C22, List::cons(Adt11::C23, List::cons(Adt11::C24, List::cons(Adt11::C25, List::<Adt11>::nil()))));
            append_list(a114, a115)
        };
        append_list(a116, a117)
    };
    append_list(a118, a119)
}

pub fn f28(v0: List<Adt12>) -> List<(Str, Adt0)> {
    let m120 = v0;
    match m120.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons((f56(v1.clone()), f57(v1)), f28(v2))
        }
    }
}

pub fn f29() -> List<Adt12> {
    let a121 = List::cons(Adt12::C0, List::<Adt12>::nil());
    let a122 = List::cons(Adt12::C1, List::cons(Adt12::C2, List::<Adt12>::nil()));
    append_list(a121, a122)
}

pub fn f30(v0: List<Adt13>) -> List<(Str, Adt0)> {
    let m123 = v0;
    match m123.uncons() {
        None => {
            List::<(Str, Adt0)>::nil()
        }
        Some((v1, v2)) => {
            List::cons((f58(v1.clone()), f59(v1)), f30(v2))
        }
    }
}

pub fn f31() -> List<Adt13> {
    let a128 = {
        let a124 = List::cons(Adt13::C0, List::cons(Adt13::C1, List::<Adt13>::nil()));
        let a125 = List::cons(Adt13::C2, List::cons(Adt13::C3, List::cons(Adt13::C4, List::<Adt13>::nil())));
        append_list(a124, a125)
    };
    let a129 = {
        let a126 = List::cons(Adt13::C5, List::cons(Adt13::C6, List::cons(Adt13::C7, List::<Adt13>::nil())));
        let a127 = List::cons(Adt13::C8, List::cons(Adt13::C9, List::cons(Adt13::C10, List::<Adt13>::nil())));
        append_list(a126, a127)
    };
    append_list(a128, a129)
}

pub fn f32(v0: Adt0) -> bool {
    let m130 = v0;
    match m130 {
        Adt0::C0(_) => {
            true
        }
        Adt0::C1(_) => {
            false
        }
    }
}

pub fn f33(v0: u64, v1: u64) -> Str {
    let m131 = v0;
    if m131 == 0 {
        Str::lit("")
    } else {
        let v2 = m131 - 1;
        let a132 = v1;
        let a133 = 10u64;
        if nat_lt(a132, a133) {
            f60(v1)
        } else {
            let a140 = List::cons(f33(v2, {
                let a134 = v1;
                let a135 = 10u64;
                let a136 = 0u64;
                nat_quot(a134, a135, a136)
            }), List::cons(f60({
                let a137 = v1;
                let a138 = 10u64;
                let a139 = 0u64;
                nat_rem(a137, a138, a139)
            }), List::<Str>::nil()));
            let a141 = Str::lit("");
            join(a140, a141)
        }
    }
}

pub fn f34(v0: Adt1) -> Str {
    let m142 = v0;
    match m142 {
        Adt1::C0 => {
            Str::lit("StatementKind::Assign")
        }
        Adt1::C1 => {
            Str::lit("StatementKind::FakeRead")
        }
        Adt1::C2 => {
            Str::lit("StatementKind::SetDiscriminant")
        }
        Adt1::C3 => {
            Str::lit("StatementKind::StorageLive")
        }
        Adt1::C4 => {
            Str::lit("StatementKind::StorageDead")
        }
        Adt1::C5 => {
            Str::lit("StatementKind::PlaceMention")
        }
        Adt1::C6 => {
            Str::lit("StatementKind::AscribeUserType")
        }
        Adt1::C7 => {
            Str::lit("StatementKind::Coverage")
        }
        Adt1::C8 => {
            Str::lit("StatementKind::Intrinsic")
        }
        Adt1::C9 => {
            Str::lit("StatementKind::ConstEvalCounter")
        }
        Adt1::C10 => {
            Str::lit("StatementKind::Nop")
        }
        Adt1::C11 => {
            Str::lit("StatementKind::BackwardIncompatibleDropHint")
        }
    }
}

pub fn f35(v0: Adt1) -> Adt0 {
    let m143 = v0;
    match m143 {
        Adt1::C0 => {
            Adt0::C0(Str::lit("the local holds the rvalue's value; a write through a projection is residue"))
        }
        Adt1::C1 => {
            f61()
        }
        Adt1::C2 => {
            Adt0::C1(Str::lit("a write of a discriminant into a place"))
        }
        Adt1::C3 => {
            f61()
        }
        Adt1::C4 => {
            f61()
        }
        Adt1::C5 => {
            f61()
        }
        Adt1::C6 => {
            f61()
        }
        Adt1::C7 => {
            f61()
        }
        Adt1::C8 => {
            Adt0::C0(Str::lit("assume has no effect on values; copy_nonoverlapping is residue"))
        }
        Adt1::C9 => {
            f61()
        }
        Adt1::C10 => {
            f61()
        }
        Adt1::C11 => {
            f61()
        }
    }
}

pub fn f36(v0: Adt2) -> Str {
    let m144 = v0;
    match m144 {
        Adt2::C0 => {
            Str::lit("NonDivergingIntrinsic::Assume")
        }
        Adt2::C1 => {
            Str::lit("NonDivergingIntrinsic::CopyNonOverlapping")
        }
    }
}

pub fn f37(v0: Adt2) -> Adt0 {
    let m145 = v0;
    match m145 {
        Adt2::C0 => {
            f61()
        }
        Adt2::C1 => {
            Adt0::C1(Str::lit("a copy between raw pointers"))
        }
    }
}

pub fn f38(v0: Adt3) -> Str {
    let m146 = v0;
    match m146 {
        Adt3::C0 => {
            Str::lit("TerminatorKind::Goto")
        }
        Adt3::C1 => {
            Str::lit("TerminatorKind::SwitchInt")
        }
        Adt3::C2 => {
            Str::lit("TerminatorKind::UnwindResume")
        }
        Adt3::C3 => {
            Str::lit("TerminatorKind::UnwindTerminate")
        }
        Adt3::C4 => {
            Str::lit("TerminatorKind::Return")
        }
        Adt3::C5 => {
            Str::lit("TerminatorKind::Unreachable")
        }
        Adt3::C6 => {
            Str::lit("TerminatorKind::Drop")
        }
        Adt3::C7 => {
            Str::lit("TerminatorKind::Call")
        }
        Adt3::C8 => {
            Str::lit("TerminatorKind::TailCall")
        }
        Adt3::C9 => {
            Str::lit("TerminatorKind::Assert")
        }
        Adt3::C10 => {
            Str::lit("TerminatorKind::Yield")
        }
        Adt3::C11 => {
            Str::lit("TerminatorKind::CoroutineDrop")
        }
        Adt3::C12 => {
            Str::lit("TerminatorKind::FalseEdge")
        }
        Adt3::C13 => {
            Str::lit("TerminatorKind::FalseUnwind")
        }
        Adt3::C14 => {
            Str::lit("TerminatorKind::InlineAsm")
        }
    }
}

pub fn f39(v0: Adt3) -> Adt0 {
    let m147 = v0;
    match m147 {
        Adt3::C0 => {
            Adt0::C0(Str::lit("control goes on; a back edge to a loop header calls the loop's helper"))
        }
        Adt3::C1 => {
            Adt0::C0(Str::lit("if on a bool, an if per value on a natural, a match on a discriminant"))
        }
        Adt3::C2 => {
            Adt0::C0(Str::lit("never reached: unwinding paths are excluded by the theorems of the panics"))
        }
        Adt3::C3 => {
            Adt0::C0(Str::lit("never reached: unwinding paths are excluded by the theorems of the panics"))
        }
        Adt3::C4 => {
            Adt0::C0(Str::lit("the value of the return place"))
        }
        Adt3::C5 => {
            Adt0::C0(Str::lit("a theorem that the path is unreachable"))
        }
        Adt3::C6 => {
            Adt0::C0(Str::lit("control goes on: a value has no destructor in the model"))
        }
        Adt3::C7 => {
            Adt0::C0(Str::lit("a lifted function; a std operation as std's own MIR at the call's types, or its model where std bottoms out below values (mir/std.toml); a call that does not return is a theorem that the path is unreachable"))
        }
        Adt3::C8 => {
            Adt0::C1(Str::lit("an explicit tail call"))
        }
        Adt3::C9 => {
            Adt0::C0(Str::lit("a theorem that the condition holds on the path"))
        }
        Adt3::C10 => {
            Adt0::C1(Str::lit("a coroutine"))
        }
        Adt3::C11 => {
            Adt0::C1(Str::lit("a coroutine"))
        }
        Adt3::C12 => {
            Adt0::C0(Str::lit("control goes on; a back edge to a loop header calls the loop's helper"))
        }
        Adt3::C13 => {
            Adt0::C0(Str::lit("control goes on; a back edge to a loop header calls the loop's helper"))
        }
        Adt3::C14 => {
            Adt0::C1(Str::lit("inline assembly"))
        }
    }
}

pub fn f40(v0: Adt4) -> Str {
    let m148 = v0;
    match m148 {
        Adt4::C0 => {
            Str::lit("Rvalue::Use")
        }
        Adt4::C1 => {
            Str::lit("Rvalue::Repeat")
        }
        Adt4::C2 => {
            Str::lit("Rvalue::Ref")
        }
        Adt4::C3 => {
            Str::lit("Rvalue::ThreadLocalRef")
        }
        Adt4::C4 => {
            Str::lit("Rvalue::RawPtr")
        }
        Adt4::C5 => {
            Str::lit("Rvalue::Cast")
        }
        Adt4::C6 => {
            Str::lit("Rvalue::BinaryOp")
        }
        Adt4::C7 => {
            Str::lit("Rvalue::UnaryOp")
        }
        Adt4::C8 => {
            Str::lit("Rvalue::Discriminant")
        }
        Adt4::C9 => {
            Str::lit("Rvalue::Aggregate")
        }
        Adt4::C10 => {
            Str::lit("Rvalue::CopyForDeref")
        }
        Adt4::C11 => {
            Str::lit("Rvalue::WrapUnsafeBinder")
        }
        Adt4::C12 => {
            Str::lit("Rvalue::Reborrow")
        }
    }
}

pub fn f41(v0: Adt4) -> Adt0 {
    let m149 = v0;
    match m149 {
        Adt4::C0 => {
            Adt0::C0(Str::lit("the operand's value"))
        }
        Adt4::C1 => {
            Adt0::C1(Str::lit("an array of repeated values"))
        }
        Adt4::C2 => {
            Adt0::C0(Str::lit("a shared borrow is the value it borrows; a mutable borrow of a local is passed to a call whose backward function gives the local its new value"))
        }
        Adt4::C3 => {
            Adt0::C1(Str::lit("a thread-local"))
        }
        Adt4::C4 => {
            Adt0::C1(f62())
        }
        Adt4::C5 => {
            Adt0::C0(Str::lit("a widening integer cast keeps the value; any other is residue"))
        }
        Adt4::C6 => {
            Adt0::C0(Str::lit("by operator, below"))
        }
        Adt4::C7 => {
            Adt0::C0(Str::lit("by operator, below"))
        }
        Adt4::C8 => {
            Adt0::C0(Str::lit("the switch on it matches the value"))
        }
        Adt4::C9 => {
            Adt0::C0(Str::lit("by aggregate kind, below"))
        }
        Adt4::C10 => {
            Adt0::C0(Str::lit("the operand's value"))
        }
        Adt4::C11 => {
            Adt0::C1(Str::lit("an unsafe binder"))
        }
        Adt4::C12 => {
            Adt0::C1(f62())
        }
    }
}

pub fn f42(v0: Adt5) -> Str {
    let m150 = v0;
    match m150 {
        Adt5::C0 => {
            Str::lit("Operand::Copy")
        }
        Adt5::C1 => {
            Str::lit("Operand::Move")
        }
        Adt5::C2 => {
            Str::lit("Operand::Constant")
        }
        Adt5::C3 => {
            Str::lit("Operand::RuntimeChecks")
        }
    }
}

pub fn f43(v0: Adt5) -> Adt0 {
    let m151 = v0;
    match m151 {
        Adt5::C0 => {
            Adt0::C0(Str::lit("the place's value"))
        }
        Adt5::C1 => {
            Adt0::C0(Str::lit("the place's value"))
        }
        Adt5::C2 => {
            Adt0::C0(Str::lit("a literal, or the constant's own body (a promoted constant or a constant item) lowered like any body"))
        }
        Adt5::C3 => {
            Adt0::C0(Str::lit("overflow checks are on; the other checks are residue"))
        }
    }
}

pub fn f44(v0: Adt6) -> Str {
    let m152 = v0;
    match m152 {
        Adt6::C0 => {
            Str::lit("RuntimeChecks::UbChecks")
        }
        Adt6::C1 => {
            Str::lit("RuntimeChecks::ContractChecks")
        }
        Adt6::C2 => {
            Str::lit("RuntimeChecks::OverflowChecks")
        }
    }
}

pub fn f45(v0: Adt6) -> Adt0 {
    let m153 = v0;
    match m153 {
        Adt6::C0 => {
            Adt0::C1(Str::lit("a check whose value is a build setting"))
        }
        Adt6::C1 => {
            Adt0::C1(Str::lit("a check whose value is a build setting"))
        }
        Adt6::C2 => {
            Adt0::C0(Str::lit("true: the dump's profile checks overflow"))
        }
    }
}

pub fn f46(v0: Adt7) -> Str {
    let m154 = v0;
    match m154 {
        Adt7::C0 => {
            Str::lit("ProjectionElem::Deref")
        }
        Adt7::C1 => {
            Str::lit("ProjectionElem::Field")
        }
        Adt7::C2 => {
            Str::lit("ProjectionElem::Index")
        }
        Adt7::C3 => {
            Str::lit("ProjectionElem::ConstantIndex")
        }
        Adt7::C4 => {
            Str::lit("ProjectionElem::Subslice")
        }
        Adt7::C5 => {
            Str::lit("ProjectionElem::Downcast")
        }
        Adt7::C6 => {
            Str::lit("ProjectionElem::OpaqueCast")
        }
        Adt7::C7 => {
            Str::lit("ProjectionElem::UnwrapUnsafeBinder")
        }
    }
}

pub fn f47(v0: Adt7) -> Adt0 {
    let m155 = v0;
    match m155 {
        Adt7::C0 => {
            Adt0::C0(Str::lit("a shared reference or a box is its value"))
        }
        Adt7::C1 => {
            Adt0::C0(Str::lit("a struct's or a tuple's field, or a variant's binder"))
        }
        Adt7::C2 => {
            Adt0::C0(Str::lit("the item, its bound a theorem of the assert before it"))
        }
        Adt7::C3 => {
            Adt0::C1(Str::lit("a slice pattern"))
        }
        Adt7::C4 => {
            Adt0::C1(Str::lit("a slice pattern"))
        }
        Adt7::C5 => {
            Adt0::C0(Str::lit("the binders of the match arm on the variant"))
        }
        Adt7::C6 => {
            Adt0::C1(Str::lit("a cast of a place's type"))
        }
        Adt7::C7 => {
            Adt0::C1(Str::lit("a cast of a place's type"))
        }
    }
}

pub fn f48(v0: Adt8) -> Str {
    let m156 = v0;
    match m156 {
        Adt8::C0 => {
            Str::lit("BorrowKind::Shared")
        }
        Adt8::C1 => {
            Str::lit("BorrowKind::Fake")
        }
        Adt8::C2 => {
            Str::lit("BorrowKind::Mut")
        }
    }
}

pub fn f49(v0: Adt8) -> Adt0 {
    let m157 = v0;
    match m157 {
        Adt8::C0 => {
            Adt0::C0(Str::lit("the value borrowed"))
        }
        Adt8::C1 => {
            Adt0::C0(Str::lit("the value borrowed"))
        }
        Adt8::C2 => {
            Adt0::C0(Str::lit("a local passed to a call with a backward function, which returns the local's new value"))
        }
    }
}

pub fn f50(v0: Adt9) -> Str {
    let m158 = v0;
    match m158 {
        Adt9::C0 => {
            Str::lit("CastKind::PointerExposeProvenance")
        }
        Adt9::C1 => {
            Str::lit("CastKind::PointerWithExposedProvenance")
        }
        Adt9::C2 => {
            Str::lit("CastKind::PointerCoercion")
        }
        Adt9::C3 => {
            Str::lit("CastKind::IntToInt")
        }
        Adt9::C4 => {
            Str::lit("CastKind::FloatToInt")
        }
        Adt9::C5 => {
            Str::lit("CastKind::FloatToFloat")
        }
        Adt9::C6 => {
            Str::lit("CastKind::IntToFloat")
        }
        Adt9::C7 => {
            Str::lit("CastKind::PtrToPtr")
        }
        Adt9::C8 => {
            Str::lit("CastKind::FnPtrToPtr")
        }
        Adt9::C9 => {
            Str::lit("CastKind::Transmute")
        }
        Adt9::C10 => {
            Str::lit("CastKind::Subtype")
        }
    }
}

pub fn f51(v0: Adt9) -> Adt0 {
    let m159 = v0;
    match m159 {
        Adt9::C0 => {
            Adt0::C1(Str::lit("a pointer or representation cast"))
        }
        Adt9::C1 => {
            Adt0::C1(Str::lit("a pointer or representation cast"))
        }
        Adt9::C2 => {
            Adt0::C1(Str::lit("a pointer or representation cast"))
        }
        Adt9::C3 => {
            Adt0::C0(Str::lit("widening keeps the value; narrowing is residue"))
        }
        Adt9::C4 => {
            Adt0::C1(f63())
        }
        Adt9::C5 => {
            Adt0::C1(f63())
        }
        Adt9::C6 => {
            Adt0::C1(f63())
        }
        Adt9::C7 => {
            Adt0::C1(Str::lit("a pointer or representation cast"))
        }
        Adt9::C8 => {
            Adt0::C1(Str::lit("a pointer or representation cast"))
        }
        Adt9::C9 => {
            Adt0::C1(Str::lit("a pointer or representation cast"))
        }
        Adt9::C10 => {
            Adt0::C1(Str::lit("a pointer or representation cast"))
        }
    }
}

pub fn f52(v0: Adt10) -> Str {
    let m160 = v0;
    match m160 {
        Adt10::C0 => {
            Str::lit("AggregateKind::Array")
        }
        Adt10::C1 => {
            Str::lit("AggregateKind::Tuple")
        }
        Adt10::C2 => {
            Str::lit("AggregateKind::Adt")
        }
        Adt10::C3 => {
            Str::lit("AggregateKind::Closure")
        }
        Adt10::C4 => {
            Str::lit("AggregateKind::Coroutine")
        }
        Adt10::C5 => {
            Str::lit("AggregateKind::CoroutineClosure")
        }
        Adt10::C6 => {
            Str::lit("AggregateKind::RawPtr")
        }
    }
}

pub fn f53(v0: Adt10) -> Adt0 {
    let m161 = v0;
    match m161 {
        Adt10::C0 => {
            Adt0::C0(Str::lit("the list of its items"))
        }
        Adt10::C1 => {
            Adt0::C0(Str::lit("the lift's tuple"))
        }
        Adt10::C2 => {
            Adt0::C0(Str::lit("a struct record, or a variant's constructor"))
        }
        Adt10::C3 => {
            Adt0::C0(Str::lit("the value of its captures, its body a definition"))
        }
        Adt10::C4 => {
            Adt0::C1(Str::lit("a coroutine value"))
        }
        Adt10::C5 => {
            Adt0::C1(Str::lit("a coroutine value"))
        }
        Adt10::C6 => {
            Adt0::C1(f62())
        }
    }
}

pub fn f54(v0: Adt11) -> Str {
    let m162 = v0;
    match m162 {
        Adt11::C0 => {
            Str::lit("BinOp::Add")
        }
        Adt11::C1 => {
            Str::lit("BinOp::AddUnchecked")
        }
        Adt11::C2 => {
            Str::lit("BinOp::AddWithOverflow")
        }
        Adt11::C3 => {
            Str::lit("BinOp::Sub")
        }
        Adt11::C4 => {
            Str::lit("BinOp::SubUnchecked")
        }
        Adt11::C5 => {
            Str::lit("BinOp::SubWithOverflow")
        }
        Adt11::C6 => {
            Str::lit("BinOp::Mul")
        }
        Adt11::C7 => {
            Str::lit("BinOp::MulUnchecked")
        }
        Adt11::C8 => {
            Str::lit("BinOp::MulWithOverflow")
        }
        Adt11::C9 => {
            Str::lit("BinOp::Div")
        }
        Adt11::C10 => {
            Str::lit("BinOp::Rem")
        }
        Adt11::C11 => {
            Str::lit("BinOp::BitXor")
        }
        Adt11::C12 => {
            Str::lit("BinOp::BitAnd")
        }
        Adt11::C13 => {
            Str::lit("BinOp::BitOr")
        }
        Adt11::C14 => {
            Str::lit("BinOp::Shl")
        }
        Adt11::C15 => {
            Str::lit("BinOp::ShlUnchecked")
        }
        Adt11::C16 => {
            Str::lit("BinOp::Shr")
        }
        Adt11::C17 => {
            Str::lit("BinOp::ShrUnchecked")
        }
        Adt11::C18 => {
            Str::lit("BinOp::Eq")
        }
        Adt11::C19 => {
            Str::lit("BinOp::Lt")
        }
        Adt11::C20 => {
            Str::lit("BinOp::Le")
        }
        Adt11::C21 => {
            Str::lit("BinOp::Ne")
        }
        Adt11::C22 => {
            Str::lit("BinOp::Ge")
        }
        Adt11::C23 => {
            Str::lit("BinOp::Gt")
        }
        Adt11::C24 => {
            Str::lit("BinOp::Cmp")
        }
        Adt11::C25 => {
            Str::lit("BinOp::Offset")
        }
    }
}

pub fn f55(v0: Adt11) -> Adt0 {
    let m163 = v0;
    match m163 {
        Adt11::C0 => {
            Adt0::C0(Str::lit("the exact value, with a theorem that it stays in range"))
        }
        Adt11::C1 => {
            Adt0::C0(Str::lit("the exact value, with a theorem that it stays in range"))
        }
        Adt11::C2 => {
            Adt0::C0(Str::lit("the exact value, and its overflow at the type's width on every declared target"))
        }
        Adt11::C3 => {
            Adt0::C0(Str::lit("the exact value, with a theorem that it stays in range"))
        }
        Adt11::C4 => {
            Adt0::C0(Str::lit("the exact value, with a theorem that it stays in range"))
        }
        Adt11::C5 => {
            Adt0::C0(Str::lit("the exact value, and its overflow at the type's width on every declared target"))
        }
        Adt11::C6 => {
            Adt0::C0(Str::lit("the exact value, with a theorem that it stays in range"))
        }
        Adt11::C7 => {
            Adt0::C0(Str::lit("the exact value, with a theorem that it stays in range"))
        }
        Adt11::C8 => {
            Adt0::C0(Str::lit("the exact value, and its overflow at the type's width on every declared target"))
        }
        Adt11::C9 => {
            Adt0::C0(Str::lit("on naturals, the divisor's zero excluded by its assert"))
        }
        Adt11::C10 => {
            Adt0::C0(Str::lit("on naturals, the divisor's zero excluded by its assert"))
        }
        Adt11::C11 => {
            Adt0::C0(Str::lit("on bools; on integers residue"))
        }
        Adt11::C12 => {
            Adt0::C0(Str::lit("on bools; on integers residue"))
        }
        Adt11::C13 => {
            Adt0::C0(Str::lit("on bools; on integers residue"))
        }
        Adt11::C14 => {
            Adt0::C1(Str::lit("a shift"))
        }
        Adt11::C15 => {
            Adt0::C1(Str::lit("a shift"))
        }
        Adt11::C16 => {
            Adt0::C1(Str::lit("a shift"))
        }
        Adt11::C17 => {
            Adt0::C1(Str::lit("a shift"))
        }
        Adt11::C18 => {
            Adt0::C0(Str::lit("on naturals, bools and strings"))
        }
        Adt11::C19 => {
            Adt0::C0(Str::lit("on naturals, bools and strings"))
        }
        Adt11::C20 => {
            Adt0::C0(Str::lit("on naturals, bools and strings"))
        }
        Adt11::C21 => {
            Adt0::C0(Str::lit("on naturals, bools and strings"))
        }
        Adt11::C22 => {
            Adt0::C0(Str::lit("on naturals, bools and strings"))
        }
        Adt11::C23 => {
            Adt0::C0(Str::lit("on naturals, bools and strings"))
        }
        Adt11::C24 => {
            Adt0::C1(Str::lit("a three-way comparison"))
        }
        Adt11::C25 => {
            Adt0::C1(Str::lit("pointer arithmetic"))
        }
    }
}

pub fn f56(v0: Adt12) -> Str {
    let m164 = v0;
    match m164 {
        Adt12::C0 => {
            Str::lit("UnOp::Not")
        }
        Adt12::C1 => {
            Str::lit("UnOp::Neg")
        }
        Adt12::C2 => {
            Str::lit("UnOp::PtrMetadata")
        }
    }
}

pub fn f57(v0: Adt12) -> Adt0 {
    let m165 = v0;
    match m165 {
        Adt12::C0 => {
            Adt0::C0(Str::lit("on bools; on integers residue"))
        }
        Adt12::C1 => {
            Adt0::C1(Str::lit("negation, of a signed integer the lift does not model"))
        }
        Adt12::C2 => {
            Adt0::C0(Str::lit("a slice's length, at most isize::MAX at the narrowest width"))
        }
    }
}

pub fn f58(v0: Adt13) -> Str {
    let m166 = v0;
    match m166 {
        Adt13::C0 => {
            Str::lit("AssertKind::BoundsCheck")
        }
        Adt13::C1 => {
            Str::lit("AssertKind::Overflow")
        }
        Adt13::C2 => {
            Str::lit("AssertKind::OverflowNeg")
        }
        Adt13::C3 => {
            Str::lit("AssertKind::DivisionByZero")
        }
        Adt13::C4 => {
            Str::lit("AssertKind::RemainderByZero")
        }
        Adt13::C5 => {
            Str::lit("AssertKind::ResumedAfterReturn")
        }
        Adt13::C6 => {
            Str::lit("AssertKind::ResumedAfterPanic")
        }
        Adt13::C7 => {
            Str::lit("AssertKind::ResumedAfterDrop")
        }
        Adt13::C8 => {
            Str::lit("AssertKind::MisalignedPointerDereference")
        }
        Adt13::C9 => {
            Str::lit("AssertKind::NullPointerDereference")
        }
        Adt13::C10 => {
            Str::lit("AssertKind::InvalidEnumConstruction")
        }
    }
}

pub fn f59(v0: Adt13) -> Adt0 {
    let m167 = v0;
    match m167 {
        Adt13::C0 => {
            Adt0::C0(Str::lit("a theorem that the check passes"))
        }
        Adt13::C1 => {
            Adt0::C0(Str::lit("a theorem that the check passes"))
        }
        Adt13::C2 => {
            Adt0::C0(Str::lit("a theorem that the check passes"))
        }
        Adt13::C3 => {
            Adt0::C0(Str::lit("a theorem that the check passes"))
        }
        Adt13::C4 => {
            Adt0::C0(Str::lit("a theorem that the check passes"))
        }
        Adt13::C5 => {
            Adt0::C0(Str::lit("a theorem that the check passes"))
        }
        Adt13::C6 => {
            Adt0::C0(Str::lit("a theorem that the check passes"))
        }
        Adt13::C7 => {
            Adt0::C0(Str::lit("a theorem that the check passes"))
        }
        Adt13::C8 => {
            Adt0::C0(Str::lit("a theorem that the check passes"))
        }
        Adt13::C9 => {
            Adt0::C0(Str::lit("a theorem that the check passes"))
        }
        Adt13::C10 => {
            Adt0::C0(Str::lit("a theorem that the check passes"))
        }
    }
}

pub fn f60(v0: u64) -> Str {
    let a168 = v0;
    let a169 = 0u64;
    if nat_eq(a168, a169) {
        Str::lit("0")
    } else {
        let a170 = v0;
        let a171 = 1u64;
        if nat_eq(a170, a171) {
            Str::lit("1")
        } else {
            let a172 = v0;
            let a173 = 2u64;
            if nat_eq(a172, a173) {
                Str::lit("2")
            } else {
                let a174 = v0;
                let a175 = 3u64;
                if nat_eq(a174, a175) {
                    Str::lit("3")
                } else {
                    let a176 = v0;
                    let a177 = 4u64;
                    if nat_eq(a176, a177) {
                        Str::lit("4")
                    } else {
                        let a178 = v0;
                        let a179 = 5u64;
                        if nat_eq(a178, a179) {
                            Str::lit("5")
                        } else {
                            let a180 = v0;
                            let a181 = 6u64;
                            if nat_eq(a180, a181) {
                                Str::lit("6")
                            } else {
                                let a182 = v0;
                                let a183 = 7u64;
                                if nat_eq(a182, a183) {
                                    Str::lit("7")
                                } else {
                                    let a184 = v0;
                                    let a185 = 8u64;
                                    if nat_eq(a184, a185) {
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

pub fn f61() -> Adt0 {
    Adt0::C0(Str::lit("no effect on values"))
}

pub fn f62() -> Str {
    Str::lit("a mutable or raw borrow, which a value model does not hold")
}

pub fn f63() -> Str {
    Str::lit("floating point, which the lift's types do not model")
}

pub fn run() -> R<Str> {
    f0()
}
