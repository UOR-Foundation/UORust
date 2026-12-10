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

pub fn f0(v0: Adt0, v1: Str) -> R<Str> {
    let a3 = {
        let a1 = List::cons(Str::lit("(ctor Option.some ["), List::cons(f1(v0)?, List::<Str>::nil()));
        let a2 = List::cons(Str::lit("] "), List::cons(v1, List::cons(Str::lit(")"), List::<Str>::nil())));
        append_list(a1, a2)
    };
    let a4 = Str::lit("");
    Ok(join(a3, a4))
}

pub fn f1(v0: Adt0) -> R<Str> {
    let m5 = v0;
    match m5 {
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
            let a6 = List::cons(f2(), List::cons(Str::lit("::ParseIntError"), List::<Str>::nil()));
            let a7 = Str::lit("");
            Ok(join(a6, a7))
        }
        Adt0::C13 => {
            let a8 = List::cons(f2(), List::cons(Str::lit("::FilePath"), List::<Str>::nil()));
            let a9 = Str::lit("");
            Ok(join(a8, a9))
        }
        Adt0::C14(v6) => {
            Ok(v6)
        }
        Adt0::C15(r54) => {
            let v7 = (*r54).clone();
            let a12 = {
                let a10 = List::cons(Str::lit("(Option "), List::<Str>::nil());
                let a11 = List::cons(f1(v7)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a10, a11)
            };
            let a13 = Str::lit("");
            Ok(join(a12, a13))
        }
        Adt0::C16(r55, r56) => {
            let v8 = (*r55).clone();
            let v9 = (*r56).clone();
            let a16 = {
                let a14 = List::cons(Str::lit("(Result "), List::cons(f1(v8)?, List::<Str>::nil()));
                let a15 = List::cons(Str::lit(" "), List::cons(f1(v9)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a14, a15)
            };
            let a17 = Str::lit("");
            Ok(join(a16, a17))
        }
        Adt0::C17(r57) => {
            let v10 = (*r57).clone();
            let a20 = {
                let a18 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a19 = List::cons(f1(v10)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a18, a19)
            };
            let a21 = Str::lit("");
            Ok(join(a20, a21))
        }
        Adt0::C18(v11) => {
            let a24 = List::cons(Str::lit("Tuple"), List::cons({
                let a22 = f3(v11)?;
                let a23 = Str::lit("");
                join(a22, a23)
            }, List::<Str>::nil()));
            let a25 = Str::lit("");
            Ok(join(a24, a25))
        }
        Adt0::C19(v12) => {
            Ok(f4(f5(v12)?))
        }
        Adt0::C20(r58, r59, _) => {
            let v13 = (*r58).clone();
            let v14 = (*r59).clone();
            let a29 = {
                let a27 = {
                    let a26 = f6(v13.clone());
                    length_list(a26)
                };
                let a28 = 0u64;
                nat_eq(a27, a28)
            };
            if if bool_not(a29) {
                true
            } else {
                let a33 = {
                    let a31 = {
                        let a30 = f6(v14.clone());
                        length_list(a30)
                    };
                    let a32 = 0u64;
                    nat_eq(a31, a32)
                };
                bool_not(a33)
            } {
                let a36 = {
                    let a34 = List::cons(Str::lit("(List ("), List::cons(f1(v13)?, List::<Str>::nil()));
                    let a35 = List::cons(Str::lit(" * "), List::cons(f1(v14)?, List::cons(Str::lit("))"), List::<Str>::nil())));
                    append_list(a34, a35)
                };
                let a37 = Str::lit("");
                Ok(join(a36, a37))
            } else {
                let a40 = {
                    let a38 = List::cons(Str::lit("(List Tuple"), List::cons(f7(v13)?, List::<Str>::nil()));
                    let a39 = List::cons(f7(v14)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                    append_list(a38, a39)
                };
                let a41 = Str::lit("");
                Ok(join(a40, a41))
            }
        }
        Adt0::C21(r60, _) => {
            let v16 = (*r60).clone();
            let a44 = {
                let a42 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a43 = List::cons(f1(v16)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a42, a43)
            };
            let a45 = Str::lit("");
            Ok(join(a44, a45))
        }
        Adt0::C22(v18, r61) => {
            let v19 = (*r61).clone();
            let a50 = {
                let a48 = List::cons(Str::lit("(Fn ("), List::cons({
                    let a46 = f8(v18)?;
                    let a47 = Str::lit(" ");
                    join(a46, a47)
                }, List::<Str>::nil()));
                let a49 = List::cons(Str::lit(") "), List::cons(f1(v19)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a48, a49)
            };
            let a51 = Str::lit("");
            Ok(join(a50, a51))
        }
        Adt0::C23(v20) => {
            let a52 = List::cons(Str::lit("'"), List::cons(v20, List::<Str>::nil()));
            let a53 = Str::lit("");
            Ok(join(a52, a53))
        }
    }
}

pub fn f2() -> Str {
    Str::lit("Prelude")
}

pub fn f3(v0: List<Adt0>) -> R<List<Str>> {
    let m62 = v0;
    match m62.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f3(v2)?))
        }
    }
}

pub fn f4(v0: List<Str>) -> Str {
    let m63 = v0;
    match m63.uncons() {
        None => {
            Str::lit("Unit")
        }
        Some((v1, v2)) => {
            let m64 = v2.clone();
            match m64.uncons() {
                None => {
                    v1
                }
                Some((_, _)) => {
                    let a67 = {
                        let a65 = List::cons(Str::lit("("), List::cons(v1, List::<Str>::nil()));
                        let a66 = List::cons(Str::lit(" * "), List::cons(f4(v2), List::cons(Str::lit(")"), List::<Str>::nil())));
                        append_list(a65, a66)
                    };
                    let a68 = Str::lit("");
                    join(a67, a68)
                }
            }
        }
    }
}

pub fn f5(v0: List<Adt0>) -> R<List<Str>> {
    let m69 = v0;
    match m69.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f1(v1)?, f5(v2)?))
        }
    }
}

pub fn f6(v0: Adt0) -> List<Str> {
    let m70 = v0;
    match m70 {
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
        Adt0::C15(r71) => {
            let v7 = (*r71).clone();
            f6(v7)
        }
        Adt0::C16(r72, r73) => {
            let v8 = (*r72).clone();
            let v9 = (*r73).clone();
            let v10: List<Str> = f6(v8);
            let v11: List<Str> = f9(f6(v9), v10);
            v11
        }
        Adt0::C17(r74) => {
            let v12 = (*r74).clone();
            f6(v12)
        }
        Adt0::C18(v13) => {
            let v14: List<Str> = List::<Str>::nil();
            let v15: List<Str> = f10(v13, v14);
            v15
        }
        Adt0::C19(v16) => {
            let v17: List<Str> = List::<Str>::nil();
            let v18: List<Str> = f11(v16, v17);
            v18
        }
        Adt0::C20(r75, r76, _) => {
            let v19 = (*r75).clone();
            let v20 = (*r76).clone();
            let v22: List<Str> = f6(v19);
            let v23: List<Str> = f12(f6(v20), v22);
            v23
        }
        Adt0::C21(r77, _) => {
            let v24 = (*r77).clone();
            f6(v24)
        }
        Adt0::C22(v26, r78) => {
            let v27 = (*r78).clone();
            let v28: List<Str> = f6(v27);
            let v29: List<Str> = f13(v26, v28);
            v29
        }
        Adt0::C23(v30) => {
            f14(List::cons(v30, List::<Str>::nil()), List::<Str>::nil())
        }
    }
}

pub fn f7(v0: Adt0) -> R<Str> {
    let m79 = v0;
    match m79 {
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
            Ok(f15())
        }
        Adt0::C6 => {
            Ok(f15())
        }
        Adt0::C7 => {
            let a82 = {
                let a80 = List::cons(Str::lit("Pair"), List::<Str>::nil());
                let a81 = List::cons(f15(), List::cons(f15(), List::<Str>::nil()));
                append_list(a80, a81)
            };
            let a83 = Str::lit("");
            Ok(join(a82, a83))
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
            if f16(v6.clone(), Str::lit("::"))? {
                let a84 = List::cons(Str::lit("__Qualified"), List::cons(f17(f18(v6)?), List::<Str>::nil()));
                let a85 = Str::lit("");
                Ok(join(a84, a85))
            } else {
                Ok(v6)
            }
        }
        Adt0::C15(r126) => {
            let v7 = (*r126).clone();
            let a86 = List::cons(Str::lit("Option"), List::cons(f7(v7)?, List::<Str>::nil()));
            let a87 = Str::lit("");
            Ok(join(a86, a87))
        }
        Adt0::C16(r127, r128) => {
            let v8 = (*r127).clone();
            let v9 = (*r128).clone();
            let a90 = {
                let a88 = List::cons(Str::lit("Result"), List::<Str>::nil());
                let a89 = List::cons(f7(v8)?, List::cons(f7(v9)?, List::<Str>::nil()));
                append_list(a88, a89)
            };
            let a91 = Str::lit("");
            Ok(join(a90, a91))
        }
        Adt0::C17(r129) => {
            let v10 = (*r129).clone();
            let a92 = List::cons(Str::lit("List"), List::cons(f7(v10)?, List::<Str>::nil()));
            let a93 = Str::lit("");
            Ok(join(a92, a93))
        }
        Adt0::C18(v11) => {
            let a96 = List::cons(Str::lit("Tuple"), List::cons({
                let a94 = f19(v11)?;
                let a95 = Str::lit("");
                join(a94, a95)
            }, List::<Str>::nil()));
            let a97 = Str::lit("");
            Ok(join(a96, a97))
        }
        Adt0::C19(v12) => {
            let a100 = List::cons(Str::lit("Pair"), List::cons({
                let a98 = f20(v12)?;
                let a99 = Str::lit("");
                join(a98, a99)
            }, List::<Str>::nil()));
            let a101 = Str::lit("");
            Ok(join(a100, a101))
        }
        Adt0::C20(r130, r131, _) => {
            let v13 = (*r130).clone();
            let v14 = (*r131).clone();
            let a105 = {
                let a103 = {
                    let a102 = f6(v13.clone());
                    length_list(a102)
                };
                let a104 = 0u64;
                nat_eq(a103, a104)
            };
            if if bool_not(a105) {
                true
            } else {
                let a109 = {
                    let a107 = {
                        let a106 = f6(v14.clone());
                        length_list(a106)
                    };
                    let a108 = 0u64;
                    nat_eq(a107, a108)
                };
                bool_not(a109)
            } {
                let a112 = {
                    let a110 = List::cons(Str::lit("ListPair"), List::<Str>::nil());
                    let a111 = List::cons(f7(v13)?, List::cons(f7(v14)?, List::<Str>::nil()));
                    append_list(a110, a111)
                };
                let a113 = Str::lit("");
                Ok(join(a112, a113))
            } else {
                let a116 = {
                    let a114 = List::cons(Str::lit("ListTuple"), List::<Str>::nil());
                    let a115 = List::cons(f7(v13)?, List::cons(f7(v14)?, List::<Str>::nil()));
                    append_list(a114, a115)
                };
                let a117 = Str::lit("");
                Ok(join(a116, a117))
            }
        }
        Adt0::C21(r132, _) => {
            let v16 = (*r132).clone();
            let a118 = List::cons(Str::lit("List"), List::cons(f7(v16)?, List::<Str>::nil()));
            let a119 = Str::lit("");
            Ok(join(a118, a119))
        }
        Adt0::C22(v18, r133) => {
            let v19 = (*r133).clone();
            let a124 = {
                let a122 = List::cons(Str::lit("Fn"), List::cons({
                    let a120 = f21(v18)?;
                    let a121 = Str::lit("");
                    join(a120, a121)
                }, List::<Str>::nil()));
                let a123 = List::cons(Str::lit("To"), List::cons(f7(v19)?, List::<Str>::nil()));
                append_list(a122, a123)
            };
            let a125 = Str::lit("");
            Ok(join(a124, a125))
        }
        Adt0::C23(v20) => {
            Ok(v20)
        }
    }
}

pub fn f8(v0: List<Adt0>) -> R<List<Str>> {
    let m134 = v0;
    match m134.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f1(v1)?, f8(v2)?))
        }
    }
}

pub fn f9(p137: List<Str>, p138: List<Str>) -> List<Str> {
    let m136 = (p137, p138);
    {
        let mut m136 = m136;
        loop {
            let step = {
                let (v0, v1) = m136;
                let m135 = v0;
                match m135.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f22(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m136 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f10(p141: List<Adt0>, p142: List<Str>) -> List<Str> {
    let m140 = (p141, p142);
    {
        let mut m140 = m140;
        loop {
            let step = {
                let (v0, v1) = m140;
                let m139 = v0;
                match m139.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f23(f6(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m140 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f11(p145: List<Adt0>, p146: List<Str>) -> List<Str> {
    let m144 = (p145, p146);
    {
        let mut m144 = m144;
        loop {
            let step = {
                let (v0, v1) = m144;
                let m143 = v0;
                match m143.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f24(f6(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m144 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f12(p149: List<Str>, p150: List<Str>) -> List<Str> {
    let m148 = (p149, p150);
    {
        let mut m148 = m148;
        loop {
            let step = {
                let (v0, v1) = m148;
                let m147 = v0;
                match m147.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f25(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m148 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f13(p153: List<Adt0>, p154: List<Str>) -> List<Str> {
    let m152 = (p153, p154);
    {
        let mut m152 = m152;
        loop {
            let step = {
                let (v0, v1) = m152;
                let m151 = v0;
                match m151.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f26(f6(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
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

pub fn f14(p157: List<Str>, p158: List<Str>) -> List<Str> {
    let m156 = (p157, p158);
    {
        let mut m156 = m156;
        loop {
            let step = {
                let (v0, v1) = m156;
                let m155 = v0;
                match m155.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f27(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m156 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f15() -> Str {
    Str::lit("LexLeanInt")
}

pub fn f16(v0: Str, v1: Str) -> R<bool> {
    let m159 = f28(v0, v1)?;
    match m159 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f17(v0: List<u64>) -> Str {
    let m161 = {
        let a160 = f29(v0);
        utf8_decode(a160)
    };
    match m161 {
        None => {
            Str::lit("")
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f18(v0: Str) -> R<List<u64>> {
    let v1: Bytes = {
        let a162 = v0;
        utf8_encode(a162)
    };
    f30({
        let a163 = v1.clone();
        length_bytes(a163)
    }, v1, 0u64)
}

pub fn f19(v0: List<Adt0>) -> R<List<Str>> {
    let m164 = v0;
    match m164.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f19(v2)?))
        }
    }
}

pub fn f20(v0: List<Adt0>) -> R<List<Str>> {
    let m165 = v0;
    match m165.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f20(v2)?))
        }
    }
}

pub fn f21(v0: List<Adt0>) -> R<List<Str>> {
    let m166 = v0;
    match m166.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f21(v2)?))
        }
    }
}

pub fn f22(v0: List<Str>, v1: Str) -> List<Str> {
    let m167 = v0;
    match m167.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a168 = v1.clone();
            let a169 = v2.clone();
            if equal(a168, a169) {
                List::cons(v2, v3)
            } else {
                let m172 = {
                    let a170 = v1.clone();
                    let a171 = v2.clone();
                    compare(a170, a171)
                };
                if match m172 {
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
                    List::cons(v2, f22(v3, v1))
                }
            }
        }
    }
}

pub fn f23(p175: List<Str>, p176: List<Str>) -> List<Str> {
    let m174 = (p175, p176);
    {
        let mut m174 = m174;
        loop {
            let step = {
                let (v0, v1) = m174;
                let m173 = v0;
                match m173.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f31(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m174 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f24(p179: List<Str>, p180: List<Str>) -> List<Str> {
    let m178 = (p179, p180);
    {
        let mut m178 = m178;
        loop {
            let step = {
                let (v0, v1) = m178;
                let m177 = v0;
                match m177.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f32(v1, v2)))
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

pub fn f25(v0: List<Str>, v1: Str) -> List<Str> {
    let m181 = v0;
    match m181.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a182 = v1.clone();
            let a183 = v2.clone();
            if equal(a182, a183) {
                List::cons(v2, v3)
            } else {
                let m186 = {
                    let a184 = v1.clone();
                    let a185 = v2.clone();
                    compare(a184, a185)
                };
                if match m186 {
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
                    List::cons(v2, f25(v3, v1))
                }
            }
        }
    }
}

pub fn f26(p189: List<Str>, p190: List<Str>) -> List<Str> {
    let m188 = (p189, p190);
    {
        let mut m188 = m188;
        loop {
            let step = {
                let (v0, v1) = m188;
                let m187 = v0;
                match m187.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f33(v1, v2)))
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

pub fn f27(v0: List<Str>, v1: Str) -> List<Str> {
    let m191 = v0;
    match m191.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a192 = v1.clone();
            let a193 = v2.clone();
            if equal(a192, a193) {
                List::cons(v2, v3)
            } else {
                let m196 = {
                    let a194 = v1.clone();
                    let a195 = v2.clone();
                    compare(a194, a195)
                };
                if match m196 {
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
                    List::cons(v2, f27(v3, v1))
                }
            }
        }
    }
}

pub fn f28(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a197 = v0;
        utf8_encode(a197)
    };
    f34({
        let a199 = {
            let a198 = v2.clone();
            length_bytes(a198)
        };
        let a200 = 1u64;
        nat_add(a199, a200)?
    }, v2, {
        let a201 = v1;
        utf8_encode(a201)
    }, 0u64)
}

pub fn f29(v0: List<u64>) -> Bytes {
    let m202 = v0;
    match m202.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, v2)) => {
            let a211 = {
                let a209 = f35({
                    let a203 = v1;
                    let a204 = 16u64;
                    let a205 = 0u64;
                    nat_quot(a203, a204, a205)
                });
                let a210 = f35({
                    let a206 = v1;
                    let a207 = 16u64;
                    let a208 = 0u64;
                    nat_rem(a206, a207, a208)
                });
                append_bytes(a209, a210)
            };
            let a212 = f29(v2);
            append_bytes(a211, a212)
        }
    }
}

pub fn f30(v0: u64, v1: Bytes, v2: u64) -> R<List<u64>> {
    let m213 = v0;
    if m213 == 0 {
        Ok(List::<u64>::nil())
    } else {
        let v3 = m213 - 1;
        let m216 = {
            let a214 = v1.clone();
            let a215 = v2;
            index_bytes(a214, a215)
        };
        match m216 {
            None => {
                Ok(List::<u64>::nil())
            }
            Some(v4) => {
                Ok(List::cons({
                    let v5: u8 = v4;
                    let a261 = {
                        let a237 = {
                            let a225 = {
                                let a219 = {
                                    let a217 = v5;
                                    let a218 = 128u8;
                                    fixed_u8::bit_and(a217, a218)
                                };
                                let a220 = 128u8;
                                if equal(a219, a220) {
                                    128u64
                                } else {
                                    0u64
                                }
                            };
                            let a226 = {
                                let a223 = {
                                    let a221 = v5;
                                    let a222 = 64u8;
                                    fixed_u8::bit_and(a221, a222)
                                };
                                let a224 = 64u8;
                                if equal(a223, a224) {
                                    64u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a225, a226)?
                        };
                        let a238 = {
                            let a235 = {
                                let a229 = {
                                    let a227 = v5;
                                    let a228 = 32u8;
                                    fixed_u8::bit_and(a227, a228)
                                };
                                let a230 = 32u8;
                                if equal(a229, a230) {
                                    32u64
                                } else {
                                    0u64
                                }
                            };
                            let a236 = {
                                let a233 = {
                                    let a231 = v5;
                                    let a232 = 16u8;
                                    fixed_u8::bit_and(a231, a232)
                                };
                                let a234 = 16u8;
                                if equal(a233, a234) {
                                    16u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a235, a236)?
                        };
                        nat_add(a237, a238)?
                    };
                    let a262 = {
                        let a259 = {
                            let a247 = {
                                let a241 = {
                                    let a239 = v5;
                                    let a240 = 8u8;
                                    fixed_u8::bit_and(a239, a240)
                                };
                                let a242 = 8u8;
                                if equal(a241, a242) {
                                    8u64
                                } else {
                                    0u64
                                }
                            };
                            let a248 = {
                                let a245 = {
                                    let a243 = v5;
                                    let a244 = 4u8;
                                    fixed_u8::bit_and(a243, a244)
                                };
                                let a246 = 4u8;
                                if equal(a245, a246) {
                                    4u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a247, a248)?
                        };
                        let a260 = {
                            let a257 = {
                                let a251 = {
                                    let a249 = v5;
                                    let a250 = 2u8;
                                    fixed_u8::bit_and(a249, a250)
                                };
                                let a252 = 2u8;
                                if equal(a251, a252) {
                                    2u64
                                } else {
                                    0u64
                                }
                            };
                            let a258 = {
                                let a255 = {
                                    let a253 = v5;
                                    let a254 = 1u8;
                                    fixed_u8::bit_and(a253, a254)
                                };
                                let a256 = 1u8;
                                if equal(a255, a256) {
                                    1u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a257, a258)?
                        };
                        nat_add(a259, a260)?
                    };
                    nat_add(a261, a262)?
                }, f30(v3, v1, {
                    let a263 = v2;
                    let a264 = 1u64;
                    nat_add(a263, a264)?
                })?))
            }
        }
    }
}

pub fn f31(v0: List<Str>, v1: Str) -> List<Str> {
    let m265 = v0;
    match m265.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a266 = v1.clone();
            let a267 = v2.clone();
            if equal(a266, a267) {
                List::cons(v2, v3)
            } else {
                let m270 = {
                    let a268 = v1.clone();
                    let a269 = v2.clone();
                    compare(a268, a269)
                };
                if match m270 {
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
                    List::cons(v2, f31(v3, v1))
                }
            }
        }
    }
}

pub fn f32(v0: List<Str>, v1: Str) -> List<Str> {
    let m271 = v0;
    match m271.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a272 = v1.clone();
            let a273 = v2.clone();
            if equal(a272, a273) {
                List::cons(v2, v3)
            } else {
                let m276 = {
                    let a274 = v1.clone();
                    let a275 = v2.clone();
                    compare(a274, a275)
                };
                if match m276 {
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
                    List::cons(v2, f32(v3, v1))
                }
            }
        }
    }
}

pub fn f33(v0: List<Str>, v1: Str) -> List<Str> {
    let m277 = v0;
    match m277.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a278 = v1.clone();
            let a279 = v2.clone();
            if equal(a278, a279) {
                List::cons(v2, v3)
            } else {
                let m282 = {
                    let a280 = v1.clone();
                    let a281 = v2.clone();
                    compare(a280, a281)
                };
                if match m282 {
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

pub fn f34(p293: u64, v1: Bytes, v2: Bytes, p294: u64) -> R<Option<u64>> {
    let m292 = (p293, p294);
    {
        let mut m292 = m292;
        loop {
            let step = {
                let (v0, v3) = m292;
                let m283 = v0;
                if m283 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m283 - 1;
                    let a288 = {
                        let a284 = v1.clone();
                        length_bytes(a284)
                    };
                    let a289 = {
                        let a286 = v3;
                        let a287 = {
                            let a285 = v2.clone();
                            length_bytes(a285)
                        };
                        nat_add(a286, a287)?
                    };
                    if nat_lt(a288, a289) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f36(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a290 = v3;
                                let a291 = 1u64;
                                nat_add(a290, a291)?
                            }))
                        }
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

pub fn f35(v0: u64) -> Bytes {
    let m298 = {
        let a295 = Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]);
        let a296 = v0;
        let a297 = 1u64;
        slice_bytes(a295, a296, a297)
    };
    match m298 {
        None => {
            Bytes::lit(&[])
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f36(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m303 = {
        let a300 = v0;
        let a301 = v1;
        let a302 = {
            let a299 = v2.clone();
            length_bytes(a299)
        };
        slice_bytes(a300, a301, a302)
    };
    match m303 {
        None => {
            false
        }
        Some(v3) => {
            let a304 = v3;
            let a305 = v2;
            equal(a304, a305)
        }
    }
}

pub fn run(p0: Adt0, p1: Str) -> R<Str> {
    f0(p0, p1)
}
