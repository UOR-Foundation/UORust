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

pub fn f0(v0: Adt0, v1: Str, v2: Str) -> Str {
    let m1 = v0;
    match m1 {
        Adt0::C0 => {
            let a6 = {
                let a4 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a5 = {
                    let a2 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a3 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a2, a3)
                };
                append_list(a4, a5)
            };
            let a7 = Str::lit("");
            join(a6, a7)
        }
        Adt0::C1 => {
            let a12 = {
                let a10 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a11 = {
                    let a8 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a9 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a8, a9)
                };
                append_list(a10, a11)
            };
            let a13 = Str::lit("");
            join(a12, a13)
        }
        Adt0::C2(_) => {
            let a18 = {
                let a16 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a17 = {
                    let a14 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a15 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a14, a15)
                };
                append_list(a16, a17)
            };
            let a19 = Str::lit("");
            join(a18, a19)
        }
        Adt0::C3(_) => {
            let a24 = {
                let a22 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a23 = {
                    let a20 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a21 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a20, a21)
                };
                append_list(a22, a23)
            };
            let a25 = Str::lit("");
            join(a24, a25)
        }
        Adt0::C4(_) => {
            let a30 = {
                let a28 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a29 = {
                    let a26 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a27 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a26, a27)
                };
                append_list(a28, a29)
            };
            let a31 = Str::lit("");
            join(a30, a31)
        }
        Adt0::C5(_) => {
            let a36 = {
                let a34 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a35 = {
                    let a32 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a33 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a32, a33)
                };
                append_list(a34, a35)
            };
            let a37 = Str::lit("");
            join(a36, a37)
        }
        Adt0::C6 => {
            let a42 = {
                let a40 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a41 = {
                    let a38 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a39 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a38, a39)
                };
                append_list(a40, a41)
            };
            let a43 = Str::lit("");
            join(a42, a43)
        }
        Adt0::C7 => {
            let a48 = {
                let a46 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a47 = {
                    let a44 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a45 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a44, a45)
                };
                append_list(a46, a47)
            };
            let a49 = Str::lit("");
            join(a48, a49)
        }
        Adt0::C8(_) => {
            let a54 = {
                let a52 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a53 = {
                    let a50 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a51 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a50, a51)
                };
                append_list(a52, a53)
            };
            let a55 = Str::lit("");
            join(a54, a55)
        }
        Adt0::C9 => {
            let a60 = {
                let a58 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a59 = {
                    let a56 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a57 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a56, a57)
                };
                append_list(a58, a59)
            };
            let a61 = Str::lit("");
            join(a60, a61)
        }
        Adt0::C10 => {
            let a66 = {
                let a64 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a65 = {
                    let a62 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a63 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a62, a63)
                };
                append_list(a64, a65)
            };
            let a67 = Str::lit("");
            join(a66, a67)
        }
        Adt0::C11 => {
            let a72 = {
                let a70 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a71 = {
                    let a68 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a69 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a68, a69)
                };
                append_list(a70, a71)
            };
            let a73 = Str::lit("");
            join(a72, a73)
        }
        Adt0::C12 => {
            let a78 = {
                let a76 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a77 = {
                    let a74 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a75 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a74, a75)
                };
                append_list(a76, a77)
            };
            let a79 = Str::lit("");
            join(a78, a79)
        }
        Adt0::C13 => {
            let a84 = {
                let a82 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a83 = {
                    let a80 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a81 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a80, a81)
                };
                append_list(a82, a83)
            };
            let a85 = Str::lit("");
            join(a84, a85)
        }
        Adt0::C14(v8) => {
            let a90 = {
                let a88 = List::cons(Str::lit("("), List::cons(f1(v8), List::cons(Str::lit(" "), List::<Str>::nil())));
                let a89 = {
                    let a86 = List::cons(v1, List::cons(Str::lit(" "), List::<Str>::nil()));
                    let a87 = List::cons(v2, List::cons(Str::lit(")"), List::<Str>::nil()));
                    append_list(a86, a87)
                };
                append_list(a88, a89)
            };
            let a91 = Str::lit("");
            join(a90, a91)
        }
        Adt0::C15(_) => {
            let a96 = {
                let a94 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a95 = {
                    let a92 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a93 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a92, a93)
                };
                append_list(a94, a95)
            };
            let a97 = Str::lit("");
            join(a96, a97)
        }
        Adt0::C16(_, _) => {
            let a102 = {
                let a100 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a101 = {
                    let a98 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a99 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a98, a99)
                };
                append_list(a100, a101)
            };
            let a103 = Str::lit("");
            join(a102, a103)
        }
        Adt0::C17(_) => {
            let a108 = {
                let a106 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a107 = {
                    let a104 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a105 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a104, a105)
                };
                append_list(a106, a107)
            };
            let a109 = Str::lit("");
            join(a108, a109)
        }
        Adt0::C18(_) => {
            let a114 = {
                let a112 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a113 = {
                    let a110 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a111 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a110, a111)
                };
                append_list(a112, a113)
            };
            let a115 = Str::lit("");
            join(a114, a115)
        }
        Adt0::C19(_) => {
            let a120 = {
                let a118 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a119 = {
                    let a116 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a117 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a116, a117)
                };
                append_list(a118, a119)
            };
            let a121 = Str::lit("");
            join(a120, a121)
        }
        Adt0::C20(_, _, _) => {
            let a126 = {
                let a124 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a125 = {
                    let a122 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a123 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a122, a123)
                };
                append_list(a124, a125)
            };
            let a127 = Str::lit("");
            join(a126, a127)
        }
        Adt0::C21(_, _) => {
            let a132 = {
                let a130 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a131 = {
                    let a128 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a129 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a128, a129)
                };
                append_list(a130, a131)
            };
            let a133 = Str::lit("");
            join(a132, a133)
        }
        Adt0::C22(_, _) => {
            let a138 = {
                let a136 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a137 = {
                    let a134 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a135 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a134, a135)
                };
                append_list(a136, a137)
            };
            let a139 = Str::lit("");
            join(a138, a139)
        }
        Adt0::C23(_) => {
            let a144 = {
                let a142 = List::cons(Str::lit("(if "), List::cons(v1, List::cons(Str::lit(" then "), List::<Str>::nil())));
                let a143 = {
                    let a140 = List::cons(v2.clone(), List::cons(Str::lit(" else (not "), List::<Str>::nil()));
                    let a141 = List::cons(v2, List::cons(Str::lit("))"), List::<Str>::nil()));
                    append_list(a140, a141)
                };
                append_list(a142, a143)
            };
            let a145 = Str::lit("");
            join(a144, a145)
        }
    }
}

pub fn f1(v0: Str) -> Str {
    let a146 = List::cons(Str::lit("equal"), List::cons(v0, List::<Str>::nil()));
    let a147 = Str::lit("");
    join(a146, a147)
}

pub fn run(p0: Adt0, p1: Str, p2: Str) -> Str {
    f0(p0, p1, p2)
}
