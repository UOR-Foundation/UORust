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
    C0(Str, Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(Str, Str, u64),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(Str, u64),
}

pub fn f0(v0: Str) -> R<List<Str>> {
    let v1: List<Str> = List::<Str>::nil();
    let v2: Adt0 = Adt0::C0(Str::lit(""), Str::lit(""));
    let v3: Str = match v2.clone() {
        Adt0::C0(h1, _) => {
            h1
        }
    };
    let v4: Str = match v2 {
        Adt0::C0(_, h2) => {
            h2
        }
    };
    let v5: i64 = 0i64;
    let v6: Str = Str::lit(" ");
    let v7: u64 = 0u64;
    let v8: Adt1 = f1(f2(v0.clone())?, Adt1::C0(v3, v5, v4, v6, v1, v7));
    let v9: Str = match v8.clone() {
        Adt1::C0(h3, _, _, _, _, _) => {
            h3
        }
    };
    let _: i64 = match v8.clone() {
        Adt1::C0(_, h4, _, _, _, _) => {
            h4
        }
    };
    let v11: Str = match v8.clone() {
        Adt1::C0(_, _, h5, _, _, _) => {
            h5
        }
    };
    let _: Str = match v8.clone() {
        Adt1::C0(_, _, _, h6, _, _) => {
            h6
        }
    };
    let v13: List<Str> = match v8.clone() {
        Adt1::C0(_, _, _, _, h7, _) => {
            h7
        }
    };
    let v14: u64 = match v8 {
        Adt1::C0(_, _, _, _, _, h8) => {
            h8
        }
    };
    let v16: Str = {
        let a9 = v14;
        let a10 = 1u64;
        if nat_eq(a9, a10) {
            let v15: Str = {
                let a11 = List::cons(v9, List::cons(Str::lit(":"), List::<Str>::nil()));
                let a12 = Str::lit("");
                join(a11, a12)
            };
            v15
        } else {
            v9
        }
    };
    let v22: Adt2 = {
        let a13 = v14;
        let a14 = 2u64;
        if nat_eq(a13, a14) {
            let v17: List<Str> = {
                let a15 = v13;
                let a16 = List::cons(v16, List::<Str>::nil());
                append_list(a15, a16)
            };
            let v18: Str = Str::lit("");
            Adt2::C0(v18, v17)
        } else {
            let v21: Str = {
                let a17 = 3u64;
                let a18 = v14;
                if nat_le(a17, a18) {
                    let v19: Str = {
                        let a19 = List::cons(v16, List::cons(Str::lit("::"), List::<Str>::nil()));
                        let a20 = Str::lit("");
                        join(a19, a20)
                    };
                    let v20: Str = {
                        let a21 = List::cons(v19, List::cons(v11, List::<Str>::nil()));
                        let a22 = Str::lit("");
                        join(a21, a22)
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
        Adt2::C0(h23, _) => {
            h23
        }
    };
    let v24: List<Str> = match v22 {
        Adt2::C0(_, h24) => {
            h24
        }
    };
    let v25: List<Str> = {
        let a25 = v24;
        let a26 = List::cons(v23, List::<Str>::nil());
        append_list(a25, a26)
    };
    let v26: List<Str> = List::<Str>::nil();
    let v27: Str = v0;
    let v28: Adt3 = f3(v25, Adt3::C0(v26, v27));
    let v29: List<Str> = match v28.clone() {
        Adt3::C0(h27, _) => {
            h27
        }
    };
    let _: Str = match v28 {
        Adt3::C0(_, h28) => {
            h28
        }
    };
    Ok(v29)
}

pub fn f1(p116: List<Str>, p117: Adt1) -> Adt1 {
    let m115 = (p116, p117);
    {
        let mut m115 = m115;
        loop {
            let step = {
                let (v0, v1) = m115;
                let m29 = v0;
                match m29.uncons() {
                    None => {
                        Err::<(List<Str>, Adt1), Adt1>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: Str = match v1.clone() {
                            Adt1::C0(h30, _, _, _, _, _) => {
                                h30
                            }
                        };
                        let v5: i64 = match v1.clone() {
                            Adt1::C0(_, h31, _, _, _, _) => {
                                h31
                            }
                        };
                        let v6: Str = match v1.clone() {
                            Adt1::C0(_, _, h32, _, _, _) => {
                                h32
                            }
                        };
                        let v7: Str = match v1.clone() {
                            Adt1::C0(_, _, _, h33, _, _) => {
                                h33
                            }
                        };
                        let v8: List<Str> = match v1.clone() {
                            Adt1::C0(_, _, _, _, h34, _) => {
                                h34
                            }
                        };
                        let v9: u64 = match v1 {
                            Adt1::C0(_, _, _, _, _, h35) => {
                                h35
                            }
                        };
                        let v10: u64 = v9;
                        let v11: u64 = {
                            let a36 = v10;
                            let a37 = 1u64;
                            if nat_eq(a36, a37) {
                                let a38 = v2.clone();
                                let a39 = Str::lit(":");
                                if equal(a38, a39) {
                                    2u64
                                } else {
                                    0u64
                                }
                            } else {
                                let a40 = v10;
                                let a41 = 2u64;
                                if nat_eq(a40, a41) {
                                    let a42 = v2.clone();
                                    let a43 = Str::lit("<");
                                    if equal(a42, a43) {
                                        3u64
                                    } else {
                                        0u64
                                    }
                                } else {
                                    let a44 = v10;
                                    let a45 = 3u64;
                                    if if nat_eq(a44, a45) {
                                        let a46 = v2.clone();
                                        let a47 = Str::lit("i");
                                        equal(a46, a47)
                                    } else {
                                        false
                                    } {
                                        4u64
                                    } else {
                                        let a48 = v10;
                                        let a49 = 4u64;
                                        if if nat_eq(a48, a49) {
                                            let a50 = v2.clone();
                                            let a51 = Str::lit("m");
                                            equal(a50, a51)
                                        } else {
                                            false
                                        } {
                                            5u64
                                        } else {
                                            let a52 = v10;
                                            let a53 = 5u64;
                                            if if nat_eq(a52, a53) {
                                                let a54 = v2.clone();
                                                let a55 = Str::lit("p");
                                                equal(a54, a55)
                                            } else {
                                                false
                                            } {
                                                6u64
                                            } else {
                                                let a56 = v10;
                                                let a57 = 6u64;
                                                if if nat_eq(a56, a57) {
                                                    let a58 = v2.clone();
                                                    let a59 = Str::lit("l");
                                                    equal(a58, a59)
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
                            let a60 = v10;
                            let a61 = 1u64;
                            if if nat_eq(a60, a61) {
                                let a62 = v11;
                                let a63 = 0u64;
                                nat_eq(a62, a63)
                            } else {
                                false
                            } {
                                let v12: Str = {
                                    let a64 = List::cons(v4, List::cons(Str::lit(":"), List::<Str>::nil()));
                                    let a65 = Str::lit("");
                                    join(a64, a65)
                                };
                                v12
                            } else {
                                v4
                            }
                        };
                        let v23: Adt4 = {
                            let a66 = v10;
                            let a67 = 2u64;
                            if if if nat_eq(a66, a67) {
                                let a68 = v11;
                                let a69 = 0u64;
                                nat_eq(a68, a69)
                            } else {
                                false
                            } {
                                true
                            } else {
                                let a70 = v10;
                                let a71 = 7u64;
                                if nat_eq(a70, a71) {
                                    let a72 = v2.clone();
                                    let a73 = Str::lit(" ");
                                    equal(a72, a73)
                                } else {
                                    false
                                }
                            } {
                                let v14: List<Str> = {
                                    let a74 = v8;
                                    let a75 = List::cons(v13, List::<Str>::nil());
                                    append_list(a74, a75)
                                };
                                let v15: Str = v6;
                                let v16: Str = Str::lit("");
                                Adt4::C0(v15, v16, v14)
                            } else {
                                let v20: Adt0 = {
                                    let a76 = 3u64;
                                    let a77 = v10;
                                    if if nat_le(a76, a77) {
                                        let a78 = v11;
                                        let a79 = 0u64;
                                        nat_eq(a78, a79)
                                    } else {
                                        false
                                    } {
                                        let v17: Str = {
                                            let a80 = List::cons(v13, List::cons(Str::lit("::"), List::<Str>::nil()));
                                            let a81 = Str::lit("");
                                            join(a80, a81)
                                        };
                                        let v18: Str = {
                                            let a82 = List::cons(v17, List::cons(v6, List::<Str>::nil()));
                                            let a83 = Str::lit("");
                                            join(a82, a83)
                                        };
                                        let v19: Str = Str::lit("");
                                        Adt0::C0(v18, v19)
                                    } else {
                                        Adt0::C0(v13, v6)
                                    }
                                };
                                let v21: Str = match v20.clone() {
                                    Adt0::C0(h84, _) => {
                                        h84
                                    }
                                };
                                let v22: Str = match v20 {
                                    Adt0::C0(_, h85) => {
                                        h85
                                    }
                                };
                                Adt4::C0(v21, v22, v8)
                            }
                        };
                        let v24: Str = match v23.clone() {
                            Adt4::C0(h86, _, _) => {
                                h86
                            }
                        };
                        let v25: Str = match v23.clone() {
                            Adt4::C0(_, h87, _) => {
                                h87
                            }
                        };
                        let v26: List<Str> = match v23 {
                            Adt4::C0(_, _, h88) => {
                                h88
                            }
                        };
                        let v36: Adt5 = {
                            let a89 = 3u64;
                            let a90 = v11;
                            if nat_le(a89, a90) {
                                let v27: Str = {
                                    let a91 = List::cons(v25, List::cons(v2.clone(), List::<Str>::nil()));
                                    let a92 = Str::lit("");
                                    join(a91, a92)
                                };
                                Adt5::C0(v24, v27, v11)
                            } else {
                                let v33: Adt6 = {
                                    let a93 = v11;
                                    let a94 = 0u64;
                                    if nat_eq(a93, a94) {
                                        let v30: Adt6 = {
                                            let a95 = v2.clone();
                                            let a96 = Str::lit(":");
                                            if if equal(a95, a96) {
                                                let a97 = v5;
                                                let a98 = 0i64;
                                                equal(a97, a98)
                                            } else {
                                                false
                                            } {
                                                let v28: u64 = 1u64;
                                                Adt6::C0(v24, v28)
                                            } else {
                                                let v29: Str = {
                                                    let a99 = List::cons(v24, List::cons(v2.clone(), List::<Str>::nil()));
                                                    let a100 = Str::lit("");
                                                    join(a99, a100)
                                                };
                                                Adt6::C0(v29, v11)
                                            }
                                        };
                                        let v31: Str = match v30.clone() {
                                            Adt6::C0(h101, _) => {
                                                h101
                                            }
                                        };
                                        let v32: u64 = match v30 {
                                            Adt6::C0(_, h102) => {
                                                h102
                                            }
                                        };
                                        Adt6::C0(v31, v32)
                                    } else {
                                        Adt6::C0(v24, v11)
                                    }
                                };
                                let v34: Str = match v33.clone() {
                                    Adt6::C0(h103, _) => {
                                        h103
                                    }
                                };
                                let v35: u64 = match v33 {
                                    Adt6::C0(_, h104) => {
                                        h104
                                    }
                                };
                                Adt5::C0(v34, v25, v35)
                            }
                        };
                        let v37: Str = match v36.clone() {
                            Adt5::C0(h105, _, _) => {
                                h105
                            }
                        };
                        let v38: Str = match v36.clone() {
                            Adt5::C0(_, h106, _) => {
                                h106
                            }
                        };
                        let v39: u64 = match v36 {
                            Adt5::C0(_, _, h107) => {
                                h107
                            }
                        };
                        let v43: i64 = {
                            let a108 = v2.clone();
                            let a109 = Str::lit("<");
                            if equal(a108, a109) {
                                let v40: i64 = f4(v5);
                                v40
                            } else {
                                let v42: i64 = {
                                    let a110 = v2.clone();
                                    let a111 = Str::lit(">");
                                    if if equal(a110, a111) {
                                        let a114 = {
                                            let a112 = v7;
                                            let a113 = Str::lit("-");
                                            equal(a112, a113)
                                        };
                                        bool_not(a114)
                                    } else {
                                        false
                                    } {
                                        let v41: i64 = f5(v5);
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
                Ok(next) => { m115 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f2(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a118 = v0;
        utf8_encode(a118)
    };
    f6({
        let a119 = v1.clone();
        length_bytes(a119)
    }, v1, 0u64)
}

pub fn f3(p126: List<Str>, p127: Adt3) -> Adt3 {
    let m125 = (p126, p127);
    {
        let mut m125 = m125;
        loop {
            let step = {
                let (v0, v1) = m125;
                let m120 = v0;
                match m120.uncons() {
                    None => {
                        Err::<(List<Str>, Adt3), Adt3>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = match v1.clone() {
                            Adt3::C0(h121, _) => {
                                h121
                            }
                        };
                        let v5: Str = match v1 {
                            Adt3::C0(_, h122) => {
                                h122
                            }
                        };
                        let v6: Str = f7(v5.clone(), v2);
                        let v7: List<Str> = {
                            let a123 = v4;
                            let a124 = List::cons(f8(v5, v6.clone()), List::<Str>::nil());
                            append_list(a123, a124)
                        };
                        let v8: Str = f9(v6);
                        Ok::<(List<Str>, Adt3), Adt3>((v3, Adt3::C0(v7, v8)))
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

pub fn f4(v0: i64) -> i64 {
    let m130 = {
        let a128 = v0;
        let a129 = 1i64;
        fixed_i64::checked_add(a128, a129)
    };
    match m130 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f5(v0: i64) -> i64 {
    let m133 = {
        let a131 = v0;
        let a132 = 1i64;
        fixed_i64::checked_sub(a131, a132)
    };
    match m133 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f6(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m134 = v0;
    if m134 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m134 - 1;
        let a136 = {
            let a135 = v1.clone();
            length_bytes(a135)
        };
        let a137 = v2;
        if nat_le(a136, a137) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f10(f11(v1.clone(), v2)?);
            Ok(List::cons(f12(v1.clone(), v2, {
                let a138 = v2;
                let a139 = v4;
                nat_add(a138, a139)?
            }), f6(v3, v1, {
                let a140 = v2;
                let a141 = v4;
                nat_add(a140, a141)?
            })?))
        }
    }
}

pub fn f7(v0: Str, v1: Str) -> Str {
    let m142 = f13(v0, v1);
    match m142 {
        None => {
            Str::lit("")
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f8(v0: Str, v1: Str) -> Str {
    let m143 = f14(v0, v1);
    match m143 {
        None => {
            Str::lit("")
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f9(v0: Str) -> Str {
    let m144 = f13(v0.clone(), Str::lit("::"));
    match m144 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f10(v0: u64) -> u64 {
    let a145 = v0;
    let a146 = 128u64;
    if nat_lt(a145, a146) {
        1u64
    } else {
        let a147 = v0;
        let a148 = 224u64;
        if nat_lt(a147, a148) {
            2u64
        } else {
            let a149 = v0;
            let a150 = 240u64;
            if nat_lt(a149, a150) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f11(v0: Bytes, v1: u64) -> R<u64> {
    let m153 = {
        let a151 = v0;
        let a152 = v1;
        index_bytes(a151, a152)
    };
    match m153 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a198 = {
                let a174 = {
                    let a162 = {
                        let a156 = {
                            let a154 = v3;
                            let a155 = 128u8;
                            fixed_u8::bit_and(a154, a155)
                        };
                        let a157 = 128u8;
                        if equal(a156, a157) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a163 = {
                        let a160 = {
                            let a158 = v3;
                            let a159 = 64u8;
                            fixed_u8::bit_and(a158, a159)
                        };
                        let a161 = 64u8;
                        if equal(a160, a161) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a162, a163)?
                };
                let a175 = {
                    let a172 = {
                        let a166 = {
                            let a164 = v3;
                            let a165 = 32u8;
                            fixed_u8::bit_and(a164, a165)
                        };
                        let a167 = 32u8;
                        if equal(a166, a167) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a173 = {
                        let a170 = {
                            let a168 = v3;
                            let a169 = 16u8;
                            fixed_u8::bit_and(a168, a169)
                        };
                        let a171 = 16u8;
                        if equal(a170, a171) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a172, a173)?
                };
                nat_add(a174, a175)?
            };
            let a199 = {
                let a196 = {
                    let a184 = {
                        let a178 = {
                            let a176 = v3;
                            let a177 = 8u8;
                            fixed_u8::bit_and(a176, a177)
                        };
                        let a179 = 8u8;
                        if equal(a178, a179) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a185 = {
                        let a182 = {
                            let a180 = v3;
                            let a181 = 4u8;
                            fixed_u8::bit_and(a180, a181)
                        };
                        let a183 = 4u8;
                        if equal(a182, a183) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a184, a185)?
                };
                let a197 = {
                    let a194 = {
                        let a188 = {
                            let a186 = v3;
                            let a187 = 2u8;
                            fixed_u8::bit_and(a186, a187)
                        };
                        let a189 = 2u8;
                        if equal(a188, a189) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a195 = {
                        let a192 = {
                            let a190 = v3;
                            let a191 = 1u8;
                            fixed_u8::bit_and(a190, a191)
                        };
                        let a193 = 1u8;
                        if equal(a192, a193) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a194, a195)?
                };
                nat_add(a196, a197)?
            };
            nat_add(a198, a199)
        }
    }
}

pub fn f12(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m205 = {
        let a202 = v0;
        let a203 = v1;
        let a204 = {
            let a200 = v2;
            let a201 = v1;
            nat_sub(a200, a201)
        };
        slice_bytes(a202, a203, a204)
    };
    match m205 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m207 = {
                let a206 = v3;
                utf8_decode(a206)
            };
            match m207 {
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

pub fn f13(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a208 = v0;
        utf8_encode(a208)
    };
    let v3: Bytes = {
        let a209 = v1;
        utf8_encode(a209)
    };
    if f15(v2.clone(), 0u64, v3.clone()) {
        Some(f12(v2.clone(), {
            let a210 = v3;
            length_bytes(a210)
        }, {
            let a211 = v2;
            length_bytes(a211)
        }))
    } else {
        None::<Str>
    }
}

pub fn f14(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a212 = v0.clone();
        utf8_encode(a212)
    };
    let v3: u64 = {
        let a213 = v2.clone();
        length_bytes(a213)
    };
    let v4: u64 = f16(v1.clone());
    if f17(v0, v1) {
        Some(f12(v2, 0u64, {
            let a214 = v3;
            let a215 = v4;
            nat_sub(a214, a215)
        }))
    } else {
        None::<Str>
    }
}

pub fn f15(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m220 = {
        let a217 = v0;
        let a218 = v1;
        let a219 = {
            let a216 = v2.clone();
            length_bytes(a216)
        };
        slice_bytes(a217, a218, a219)
    };
    match m220 {
        None => {
            false
        }
        Some(v3) => {
            let a221 = v3;
            let a222 = v2;
            equal(a221, a222)
        }
    }
}

pub fn f16(v0: Str) -> u64 {
    let a224 = {
        let a223 = v0;
        utf8_encode(a223)
    };
    length_bytes(a224)
}

pub fn f17(v0: Str, v1: Str) -> bool {
    let v2: Bytes = {
        let a225 = v0;
        utf8_encode(a225)
    };
    let v3: Bytes = {
        let a226 = v1;
        utf8_encode(a226)
    };
    let v4: u64 = {
        let a227 = v2.clone();
        length_bytes(a227)
    };
    let v5: u64 = {
        let a228 = v3.clone();
        length_bytes(a228)
    };
    let a229 = v5;
    let a230 = v4;
    if nat_le(a229, a230) {
        f15(v2, {
            let a231 = v4;
            let a232 = v5;
            nat_sub(a231, a232)
        }, v3)
    } else {
        false
    }
}

pub fn run(p0: Str) -> R<List<Str>> {
    f0(p0)
}
