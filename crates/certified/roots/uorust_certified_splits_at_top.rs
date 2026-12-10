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
    C0(List<bool>, bool),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(bool, bool, bool),
}

#[derive(Clone)]
pub enum Adt2 {
    C0(i64, bool, Str, bool, u64, bool, bool),
}

#[derive(Clone)]
pub enum Adt3 {
    C0(Adt4, bool),
}

#[derive(Clone)]
pub enum Adt4 {
    C0(Adt5, Option<Str>),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(Str, Option<Str>),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(i64, bool, Str, bool, u64, bool),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(i64, bool, Str, bool, bool),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(bool, bool),
}

#[derive(Clone)]
pub enum Adt9 {
    C0(i64, bool, bool),
}

#[derive(Clone)]
pub enum Adt10 {
    C0(i64, bool),
}

pub fn f0(v0: Str, v1: Str) -> R<bool> {
    let v2: List<Str> = f1(v0)?;
    let v3: bool = false;
    let v4: List<bool> = List::<bool>::nil();
    let v5: Adt0 = f2(f3(v2.clone()), Adt0::C0(v4, v3));
    let v6: List<bool> = match v5.clone() {
        Adt0::C0(h1, _) => {
            h1
        }
    };
    let _: bool = match v5 {
        Adt0::C0(_, h2) => {
            h2
        }
    };
    let v8: List<bool> = f4(v6);
    let v9: List<Option<Str>> = {
        let a3 = f5(f6(v2.clone(), 1u64));
        let a4 = List::cons(None::<Str>, List::<Option<Str>>::nil());
        append_list(a3, a4)
    };
    let v10: List<Option<Str>> = {
        let a5 = f7(f8(v2.clone(), 2u64));
        let a6 = List::cons(None::<Str>, List::cons(None::<Str>, List::<Option<Str>>::nil()));
        append_list(a5, a6)
    };
    let v11: List<bool> = {
        let a9 = f9(v8, 3u64);
        let a10 = {
            let a7 = List::cons(false, List::<bool>::nil());
            let a8 = List::cons(false, List::cons(false, List::<bool>::nil()));
            append_list(a7, a8)
        };
        append_list(a9, a10)
    };
    let v12: i64 = 0i64;
    let v13: Adt1 = Adt1::C0(false, false, false);
    let v14: bool = match v13.clone() {
        Adt1::C0(h11, _, _) => {
            h11
        }
    };
    let v15: bool = match v13.clone() {
        Adt1::C0(_, h12, _) => {
            h12
        }
    };
    let v16: bool = match v13 {
        Adt1::C0(_, _, h13) => {
            h13
        }
    };
    let v17: Str = Str::lit(" ");
    let v18: u64 = 0u64;
    let v19: bool = false;
    let v20: Adt2 = f10(f11(f12(f13(v2, v9), v10), v11), Adt2::C0(v12, v15, v17, v14, v18, v16, v19), v1)?;
    let _: i64 = match v20.clone() {
        Adt2::C0(h14, _, _, _, _, _, _) => {
            h14
        }
    };
    let _: bool = match v20.clone() {
        Adt2::C0(_, h15, _, _, _, _, _) => {
            h15
        }
    };
    let _: Str = match v20.clone() {
        Adt2::C0(_, _, h16, _, _, _, _) => {
            h16
        }
    };
    let _: bool = match v20.clone() {
        Adt2::C0(_, _, _, h17, _, _, _) => {
            h17
        }
    };
    let _: u64 = match v20.clone() {
        Adt2::C0(_, _, _, _, h18, _, _) => {
            h18
        }
    };
    let v26: bool = match v20.clone() {
        Adt2::C0(_, _, _, _, _, h19, _) => {
            h19
        }
    };
    let _: bool = match v20 {
        Adt2::C0(_, _, _, _, _, _, h20) => {
            h20
        }
    };
    Ok(v26)
}

pub fn f1(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a21 = v0;
        utf8_encode(a21)
    };
    f14({
        let a22 = v1.clone();
        length_bytes(a22)
    }, v1, 0u64)
}

pub fn f2(p31: List<Str>, p32: Adt0) -> Adt0 {
    let m30 = (p31, p32);
    {
        let mut m30 = m30;
        loop {
            let step = {
                let (v0, v1) = m30;
                let m23 = v0;
                match m23.uncons() {
                    None => {
                        Err::<(List<Str>, Adt0), Adt0>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<bool> = match v1.clone() {
                            Adt0::C0(h24, _) => {
                                h24
                            }
                        };
                        let v5: bool = match v1 {
                            Adt0::C0(_, h25) => {
                                h25
                            }
                        };
                        let v6: bool = if v5 {
                            true
                        } else {
                            let a26 = v2;
                            let a27 = Str::lit("'");
                            equal(a26, a27)
                        };
                        let v7: List<bool> = {
                            let a28 = v4;
                            let a29 = List::cons(v6, List::<bool>::nil());
                            append_list(a28, a29)
                        };
                        Ok::<(List<Str>, Adt0), Adt0>((v3, Adt0::C0(v7, v6)))
                    }
                }
            };
            match step {
                Ok(next) => { m30 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f3(v0: List<Str>) -> List<Str> {
    let m33 = v0;
    match m33.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            let a34 = f3(v2);
            let a35 = List::cons(v1, List::<Str>::nil());
            append_list(a34, a35)
        }
    }
}

pub fn f4(v0: List<bool>) -> List<bool> {
    let m36 = v0;
    match m36.uncons() {
        None => {
            List::<bool>::nil()
        }
        Some((v1, v2)) => {
            let a37 = f4(v2);
            let a38 = List::cons(v1, List::<bool>::nil());
            append_list(a37, a38)
        }
    }
}

pub fn f5(v0: List<Str>) -> List<Option<Str>> {
    let m39 = v0;
    match m39.uncons() {
        None => {
            List::<Option<Str>>::nil()
        }
        Some((v1, v2)) => {
            List::cons(Some(v1), f5(v2))
        }
    }
}

pub fn f6(v0: List<Str>, v1: u64) -> List<Str> {
    let m40 = v0;
    match m40.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            let a41 = v1;
            let a42 = 0u64;
            if nat_eq(a41, a42) {
                List::cons(v2, f6(v3, v1))
            } else {
                f6(v3, {
                    let a43 = v1;
                    let a44 = 1u64;
                    nat_sub(a43, a44)
                })
            }
        }
    }
}

pub fn f7(v0: List<Str>) -> List<Option<Str>> {
    let m45 = v0;
    match m45.uncons() {
        None => {
            List::<Option<Str>>::nil()
        }
        Some((v1, v2)) => {
            List::cons(Some(v1), f7(v2))
        }
    }
}

pub fn f8(v0: List<Str>, v1: u64) -> List<Str> {
    let m46 = v0;
    match m46.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v2, v3)) => {
            let a47 = v1;
            let a48 = 0u64;
            if nat_eq(a47, a48) {
                List::cons(v2, f8(v3, v1))
            } else {
                f8(v3, {
                    let a49 = v1;
                    let a50 = 1u64;
                    nat_sub(a49, a50)
                })
            }
        }
    }
}

pub fn f9(v0: List<bool>, v1: u64) -> List<bool> {
    let m51 = v0;
    match m51.uncons() {
        None => {
            List::<bool>::nil()
        }
        Some((v2, v3)) => {
            let a52 = v1;
            let a53 = 0u64;
            if nat_eq(a52, a53) {
                List::cons(v2, f9(v3, v1))
            } else {
                f9(v3, {
                    let a54 = v1;
                    let a55 = 1u64;
                    nat_sub(a54, a55)
                })
            }
        }
    }
}

pub fn f10(p156: List<Adt3>, p157: Adt2, v2: Str) -> R<Adt2> {
    let m155 = (p156, p157);
    {
        let mut m155 = m155;
        loop {
            let step = {
                let (v0, v1) = m155;
                let m56 = v0;
                match m56.uncons() {
                    None => {
                        Err::<(List<Adt3>, Adt2), R<Adt2>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        let v5: i64 = match v1.clone() {
                            Adt2::C0(h57, _, _, _, _, _, _) => {
                                h57
                            }
                        };
                        let v6: bool = match v1.clone() {
                            Adt2::C0(_, h58, _, _, _, _, _) => {
                                h58
                            }
                        };
                        let v7: Str = match v1.clone() {
                            Adt2::C0(_, _, h59, _, _, _, _) => {
                                h59
                            }
                        };
                        let v8: bool = match v1.clone() {
                            Adt2::C0(_, _, _, h60, _, _, _) => {
                                h60
                            }
                        };
                        let v9: u64 = match v1.clone() {
                            Adt2::C0(_, _, _, _, h61, _, _) => {
                                h61
                            }
                        };
                        let v10: bool = match v1.clone() {
                            Adt2::C0(_, _, _, _, _, h62, _) => {
                                h62
                            }
                        };
                        let v11: bool = match v1 {
                            Adt2::C0(_, _, _, _, _, _, h63) => {
                                h63
                            }
                        };
                        let v12: Adt4 = match v3.clone() {
                            Adt3::C0(h64, _) => {
                                h64
                            }
                        };
                        let v13: Adt5 = match v12.clone() {
                            Adt4::C0(h65, _) => {
                                h65
                            }
                        };
                        let v14: Str = match v13.clone() {
                            Adt5::C0(h66, _) => {
                                h66
                            }
                        };
                        let v15: Option<Str> = match v13 {
                            Adt5::C0(_, h67) => {
                                h67
                            }
                        };
                        let v16: Option<Str> = match v12 {
                            Adt4::C0(_, h68) => {
                                h68
                            }
                        };
                        let v17: bool = match v3 {
                            Adt3::C0(_, h69) => {
                                h69
                            }
                        };
                        let v18: Str = v14;
                        let v19: bool = {
                            let a70 = v18.clone();
                            let a71 = Str::lit("'");
                            if equal(a70, a71) {
                                let a72 = v8;
                                bool_not(a72)
                            } else {
                                false
                            }
                        };
                        let v86: Adt2 = {
                            let a73 = 0u64;
                            let a74 = v9;
                            if nat_lt(a73, a74) {
                                let v20: u64 = {
                                    let a75 = v9;
                                    let a76 = 2u64;
                                    if nat_eq(a75, a76) {
                                        1u64
                                    } else {
                                        0u64
                                    }
                                };
                                Adt2::C0(v5, v6, v7, v8, v20, v10, v11)
                            } else {
                                let v78: Adt2 = if v11 {
                                    let v21: bool = {
                                        let a79 = {
                                            let a77 = v18;
                                            let a78 = Str::lit("'");
                                            equal(a77, a78)
                                        };
                                        bool_not(a79)
                                    };
                                    Adt2::C0(v5, v6, v7, v8, v9, v10, v21)
                                } else {
                                    let v70: Adt2 = if if if if v19 {
                                        f15(v15.clone())
                                    } else {
                                        false
                                    } {
                                        f16(v16.clone())?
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
                                        Adt2::C0(v5, v6, v24, v8, v22, v10, v23)
                                    } else {
                                        let v63: Adt6 = if if if if v19 {
                                            f17(v15.clone())
                                        } else {
                                            false
                                        } {
                                            f18(v15)
                                        } else {
                                            false
                                        } {
                                            f19(v16)
                                        } else {
                                            false
                                        } {
                                            let v25: u64 = 2u64;
                                            let v26: Str = Str::lit("'");
                                            Adt6::C0(v5, v6, v26, v8, v25, v10)
                                        } else {
                                            let v57: Adt7 = if v8 {
                                                let v34: Adt8 = if v6 {
                                                    let v27: bool = false;
                                                    Adt8::C0(v27, v8)
                                                } else {
                                                    let v31: Adt8 = {
                                                        let a80 = v18.clone();
                                                        let a81 = Str::lit("\\");
                                                        if equal(a80, a81) {
                                                            let v28: bool = true;
                                                            Adt8::C0(v28, v8)
                                                        } else {
                                                            let v30: bool = {
                                                                let a82 = v18.clone();
                                                                let a83 = Str::lit("\"");
                                                                if equal(a82, a83) {
                                                                    let v29: bool = false;
                                                                    v29
                                                                } else {
                                                                    v8
                                                                }
                                                            };
                                                            Adt8::C0(v6, v30)
                                                        }
                                                    };
                                                    let v32: bool = match v31.clone() {
                                                        Adt8::C0(h84, _) => {
                                                            h84
                                                        }
                                                    };
                                                    let v33: bool = match v31 {
                                                        Adt8::C0(_, h85) => {
                                                            h85
                                                        }
                                                    };
                                                    Adt8::C0(v32, v33)
                                                };
                                                let v35: bool = match v34.clone() {
                                                    Adt8::C0(h86, _) => {
                                                        h86
                                                    }
                                                };
                                                let v36: bool = match v34 {
                                                    Adt8::C0(_, h87) => {
                                                        h87
                                                    }
                                                };
                                                let v37: Str = v18;
                                                Adt7::C0(v5, v35, v37, v36, v10)
                                            } else {
                                                let v52: Adt9 = {
                                                    let a88 = v18.clone();
                                                    let a89 = Str::lit("\"");
                                                    if equal(a88, a89) {
                                                        let v38: bool = true;
                                                        Adt9::C0(v5, v38, v10)
                                                    } else {
                                                        let v49: Adt10 = {
                                                            let a90 = v18.clone();
                                                            let a91 = Str::lit("(");
                                                            if if if if equal(a90, a91) {
                                                                true
                                                            } else {
                                                                let a92 = v18.clone();
                                                                let a93 = Str::lit("[");
                                                                equal(a92, a93)
                                                            } {
                                                                true
                                                            } else {
                                                                let a94 = v18.clone();
                                                                let a95 = Str::lit("{");
                                                                equal(a94, a95)
                                                            } {
                                                                true
                                                            } else {
                                                                let a96 = v18.clone();
                                                                let a97 = Str::lit("<");
                                                                equal(a96, a97)
                                                            } {
                                                                let v39: i64 = f20(v5);
                                                                Adt10::C0(v39, v10)
                                                            } else {
                                                                let v46: Adt10 = {
                                                                    let a98 = v18.clone();
                                                                    let a99 = Str::lit(">");
                                                                    if if equal(a98, a99) {
                                                                        let a100 = v7;
                                                                        let a101 = Str::lit("-");
                                                                        equal(a100, a101)
                                                                    } else {
                                                                        false
                                                                    } {
                                                                        Adt10::C0(v5, v10)
                                                                    } else {
                                                                        let v43: Adt10 = {
                                                                            let a102 = v18.clone();
                                                                            let a103 = Str::lit(")");
                                                                            if if if if equal(a102, a103) {
                                                                                true
                                                                            } else {
                                                                                let a104 = v18.clone();
                                                                                let a105 = Str::lit("]");
                                                                                equal(a104, a105)
                                                                            } {
                                                                                true
                                                                            } else {
                                                                                let a106 = v18.clone();
                                                                                let a107 = Str::lit("}");
                                                                                equal(a106, a107)
                                                                            } {
                                                                                true
                                                                            } else {
                                                                                let a108 = v18.clone();
                                                                                let a109 = Str::lit(">");
                                                                                equal(a108, a109)
                                                                            } {
                                                                                let v40: i64 = f21(v5);
                                                                                Adt10::C0(v40, v10)
                                                                            } else {
                                                                                let v42: bool = {
                                                                                    let a110 = v18.clone();
                                                                                    let a111 = v2.clone();
                                                                                    if if equal(a110, a111) {
                                                                                        let a112 = v5;
                                                                                        let a113 = 0i64;
                                                                                        equal(a112, a113)
                                                                                    } else {
                                                                                        false
                                                                                    } {
                                                                                        let v41: bool = true;
                                                                                        v41
                                                                                    } else {
                                                                                        v10
                                                                                    }
                                                                                };
                                                                                Adt10::C0(v5, v42)
                                                                            }
                                                                        };
                                                                        let v44: i64 = match v43.clone() {
                                                                            Adt10::C0(h114, _) => {
                                                                                h114
                                                                            }
                                                                        };
                                                                        let v45: bool = match v43 {
                                                                            Adt10::C0(_, h115) => {
                                                                                h115
                                                                            }
                                                                        };
                                                                        Adt10::C0(v44, v45)
                                                                    }
                                                                };
                                                                let v47: i64 = match v46.clone() {
                                                                    Adt10::C0(h116, _) => {
                                                                        h116
                                                                    }
                                                                };
                                                                let v48: bool = match v46 {
                                                                    Adt10::C0(_, h117) => {
                                                                        h117
                                                                    }
                                                                };
                                                                Adt10::C0(v47, v48)
                                                            }
                                                        };
                                                        let v50: i64 = match v49.clone() {
                                                            Adt10::C0(h118, _) => {
                                                                h118
                                                            }
                                                        };
                                                        let v51: bool = match v49 {
                                                            Adt10::C0(_, h119) => {
                                                                h119
                                                            }
                                                        };
                                                        Adt9::C0(v50, v8, v51)
                                                    }
                                                };
                                                let v53: i64 = match v52.clone() {
                                                    Adt9::C0(h120, _, _) => {
                                                        h120
                                                    }
                                                };
                                                let v54: bool = match v52.clone() {
                                                    Adt9::C0(_, h121, _) => {
                                                        h121
                                                    }
                                                };
                                                let v55: bool = match v52 {
                                                    Adt9::C0(_, _, h122) => {
                                                        h122
                                                    }
                                                };
                                                let v56: Str = v18;
                                                Adt7::C0(v53, v6, v56, v54, v55)
                                            };
                                            let v58: i64 = match v57.clone() {
                                                Adt7::C0(h123, _, _, _, _) => {
                                                    h123
                                                }
                                            };
                                            let v59: bool = match v57.clone() {
                                                Adt7::C0(_, h124, _, _, _) => {
                                                    h124
                                                }
                                            };
                                            let v60: Str = match v57.clone() {
                                                Adt7::C0(_, _, h125, _, _) => {
                                                    h125
                                                }
                                            };
                                            let v61: bool = match v57.clone() {
                                                Adt7::C0(_, _, _, h126, _) => {
                                                    h126
                                                }
                                            };
                                            let v62: bool = match v57 {
                                                Adt7::C0(_, _, _, _, h127) => {
                                                    h127
                                                }
                                            };
                                            Adt6::C0(v58, v59, v60, v61, v9, v62)
                                        };
                                        let v64: i64 = match v63.clone() {
                                            Adt6::C0(h128, _, _, _, _, _) => {
                                                h128
                                            }
                                        };
                                        let v65: bool = match v63.clone() {
                                            Adt6::C0(_, h129, _, _, _, _) => {
                                                h129
                                            }
                                        };
                                        let v66: Str = match v63.clone() {
                                            Adt6::C0(_, _, h130, _, _, _) => {
                                                h130
                                            }
                                        };
                                        let v67: bool = match v63.clone() {
                                            Adt6::C0(_, _, _, h131, _, _) => {
                                                h131
                                            }
                                        };
                                        let v68: u64 = match v63.clone() {
                                            Adt6::C0(_, _, _, _, h132, _) => {
                                                h132
                                            }
                                        };
                                        let v69: bool = match v63 {
                                            Adt6::C0(_, _, _, _, _, h133) => {
                                                h133
                                            }
                                        };
                                        Adt2::C0(v64, v65, v66, v67, v68, v69, v11)
                                    };
                                    let v71: i64 = match v70.clone() {
                                        Adt2::C0(h134, _, _, _, _, _, _) => {
                                            h134
                                        }
                                    };
                                    let v72: bool = match v70.clone() {
                                        Adt2::C0(_, h135, _, _, _, _, _) => {
                                            h135
                                        }
                                    };
                                    let v73: Str = match v70.clone() {
                                        Adt2::C0(_, _, h136, _, _, _, _) => {
                                            h136
                                        }
                                    };
                                    let v74: bool = match v70.clone() {
                                        Adt2::C0(_, _, _, h137, _, _, _) => {
                                            h137
                                        }
                                    };
                                    let v75: u64 = match v70.clone() {
                                        Adt2::C0(_, _, _, _, h138, _, _) => {
                                            h138
                                        }
                                    };
                                    let v76: bool = match v70.clone() {
                                        Adt2::C0(_, _, _, _, _, h139, _) => {
                                            h139
                                        }
                                    };
                                    let v77: bool = match v70 {
                                        Adt2::C0(_, _, _, _, _, _, h140) => {
                                            h140
                                        }
                                    };
                                    Adt2::C0(v71, v72, v73, v74, v75, v76, v77)
                                };
                                let v79: i64 = match v78.clone() {
                                    Adt2::C0(h141, _, _, _, _, _, _) => {
                                        h141
                                    }
                                };
                                let v80: bool = match v78.clone() {
                                    Adt2::C0(_, h142, _, _, _, _, _) => {
                                        h142
                                    }
                                };
                                let v81: Str = match v78.clone() {
                                    Adt2::C0(_, _, h143, _, _, _, _) => {
                                        h143
                                    }
                                };
                                let v82: bool = match v78.clone() {
                                    Adt2::C0(_, _, _, h144, _, _, _) => {
                                        h144
                                    }
                                };
                                let v83: u64 = match v78.clone() {
                                    Adt2::C0(_, _, _, _, h145, _, _) => {
                                        h145
                                    }
                                };
                                let v84: bool = match v78.clone() {
                                    Adt2::C0(_, _, _, _, _, h146, _) => {
                                        h146
                                    }
                                };
                                let v85: bool = match v78 {
                                    Adt2::C0(_, _, _, _, _, _, h147) => {
                                        h147
                                    }
                                };
                                Adt2::C0(v79, v80, v81, v82, v83, v84, v85)
                            }
                        };
                        let v87: i64 = match v86.clone() {
                            Adt2::C0(h148, _, _, _, _, _, _) => {
                                h148
                            }
                        };
                        let v88: bool = match v86.clone() {
                            Adt2::C0(_, h149, _, _, _, _, _) => {
                                h149
                            }
                        };
                        let v89: Str = match v86.clone() {
                            Adt2::C0(_, _, h150, _, _, _, _) => {
                                h150
                            }
                        };
                        let v90: bool = match v86.clone() {
                            Adt2::C0(_, _, _, h151, _, _, _) => {
                                h151
                            }
                        };
                        let v91: u64 = match v86.clone() {
                            Adt2::C0(_, _, _, _, h152, _, _) => {
                                h152
                            }
                        };
                        let v92: bool = match v86.clone() {
                            Adt2::C0(_, _, _, _, _, h153, _) => {
                                h153
                            }
                        };
                        let v93: bool = match v86 {
                            Adt2::C0(_, _, _, _, _, _, h154) => {
                                h154
                            }
                        };
                        Ok::<(List<Adt3>, Adt2), R<Adt2>>((v4, Adt2::C0(v87, v88, v89, v90, v91, v92, v93)))
                    }
                }
            };
            match step {
                Ok(next) => { m155 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f11(v0: List<Adt4>, v1: List<bool>) -> List<Adt3> {
    let m158 = v0;
    match m158.uncons() {
        None => {
            List::<Adt3>::nil()
        }
        Some((v2, v3)) => {
            let m159 = v1;
            match m159.uncons() {
                None => {
                    List::<Adt3>::nil()
                }
                Some((v4, v5)) => {
                    List::cons(Adt3::C0(v2, v4), f11(v3, v5))
                }
            }
        }
    }
}

pub fn f12(v0: List<Adt5>, v1: List<Option<Str>>) -> List<Adt4> {
    let m160 = v0;
    match m160.uncons() {
        None => {
            List::<Adt4>::nil()
        }
        Some((v2, v3)) => {
            let m161 = v1;
            match m161.uncons() {
                None => {
                    List::<Adt4>::nil()
                }
                Some((v4, v5)) => {
                    List::cons(Adt4::C0(v2, v4), f12(v3, v5))
                }
            }
        }
    }
}

pub fn f13(v0: List<Str>, v1: List<Option<Str>>) -> List<Adt5> {
    let m162 = v0;
    match m162.uncons() {
        None => {
            List::<Adt5>::nil()
        }
        Some((v2, v3)) => {
            let m163 = v1;
            match m163.uncons() {
                None => {
                    List::<Adt5>::nil()
                }
                Some((v4, v5)) => {
                    List::cons(Adt5::C0(v2, v4), f13(v3, v5))
                }
            }
        }
    }
}

pub fn f14(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m164 = v0;
    if m164 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m164 - 1;
        let a166 = {
            let a165 = v1.clone();
            length_bytes(a165)
        };
        let a167 = v2;
        if nat_le(a166, a167) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f22(f23(v1.clone(), v2)?);
            Ok(List::cons(f24(v1.clone(), v2, {
                let a168 = v2;
                let a169 = v4;
                nat_add(a168, a169)?
            }), f14(v3, v1, {
                let a170 = v2;
                let a171 = v4;
                nat_add(a170, a171)?
            })?))
        }
    }
}

pub fn f15(v0: Option<Str>) -> bool {
    let m172 = v0;
    match m172 {
        None => {
            let m173 = Some(Str::lit("\\"));
            match m173 {
                None => {
                    true
                }
                Some(_) => {
                    false
                }
            }
        }
        Some(v2) => {
            let m174 = Some(Str::lit("\\"));
            match m174 {
                None => {
                    false
                }
                Some(v3) => {
                    let a175 = v2;
                    let a176 = v3;
                    equal(a175, a176)
                }
            }
        }
    }
}

pub fn f16(v0: Option<Str>) -> R<bool> {
    let m177 = v0;
    match m177 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            f25(v1)
        }
    }
}

pub fn f17(v0: Option<Str>) -> bool {
    let m178 = v0;
    match m178 {
        None => {
            false
        }
        Some(_) => {
            true
        }
    }
}

pub fn f18(v0: Option<Str>) -> bool {
    let m179 = v0;
    match m179 {
        None => {
            let m180 = Some(Str::lit("\\"));
            match m180 {
                None => {
                    false
                }
                Some(_) => {
                    true
                }
            }
        }
        Some(v2) => {
            let m181 = Some(Str::lit("\\"));
            match m181 {
                None => {
                    true
                }
                Some(v3) => {
                    let a184 = {
                        let a182 = v2;
                        let a183 = v3;
                        equal(a182, a183)
                    };
                    bool_not(a184)
                }
            }
        }
    }
}

pub fn f19(v0: Option<Str>) -> bool {
    let m185 = v0;
    match m185 {
        None => {
            let m186 = Some(Str::lit("'"));
            match m186 {
                None => {
                    true
                }
                Some(_) => {
                    false
                }
            }
        }
        Some(v2) => {
            let m187 = Some(Str::lit("'"));
            match m187 {
                None => {
                    false
                }
                Some(v3) => {
                    let a188 = v2;
                    let a189 = v3;
                    equal(a188, a189)
                }
            }
        }
    }
}

pub fn f20(v0: i64) -> i64 {
    let m192 = {
        let a190 = v0;
        let a191 = 1i64;
        fixed_i64::checked_add(a190, a191)
    };
    match m192 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f21(v0: i64) -> i64 {
    let m195 = {
        let a193 = v0;
        let a194 = 1i64;
        fixed_i64::checked_sub(a193, a194)
    };
    match m195 {
        None => {
            v0
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f22(v0: u64) -> u64 {
    let a196 = v0;
    let a197 = 128u64;
    if nat_lt(a196, a197) {
        1u64
    } else {
        let a198 = v0;
        let a199 = 224u64;
        if nat_lt(a198, a199) {
            2u64
        } else {
            let a200 = v0;
            let a201 = 240u64;
            if nat_lt(a200, a201) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f23(v0: Bytes, v1: u64) -> R<u64> {
    let m204 = {
        let a202 = v0;
        let a203 = v1;
        index_bytes(a202, a203)
    };
    match m204 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a249 = {
                let a225 = {
                    let a213 = {
                        let a207 = {
                            let a205 = v3;
                            let a206 = 128u8;
                            fixed_u8::bit_and(a205, a206)
                        };
                        let a208 = 128u8;
                        if equal(a207, a208) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a214 = {
                        let a211 = {
                            let a209 = v3;
                            let a210 = 64u8;
                            fixed_u8::bit_and(a209, a210)
                        };
                        let a212 = 64u8;
                        if equal(a211, a212) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a213, a214)?
                };
                let a226 = {
                    let a223 = {
                        let a217 = {
                            let a215 = v3;
                            let a216 = 32u8;
                            fixed_u8::bit_and(a215, a216)
                        };
                        let a218 = 32u8;
                        if equal(a217, a218) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a224 = {
                        let a221 = {
                            let a219 = v3;
                            let a220 = 16u8;
                            fixed_u8::bit_and(a219, a220)
                        };
                        let a222 = 16u8;
                        if equal(a221, a222) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a223, a224)?
                };
                nat_add(a225, a226)?
            };
            let a250 = {
                let a247 = {
                    let a235 = {
                        let a229 = {
                            let a227 = v3;
                            let a228 = 8u8;
                            fixed_u8::bit_and(a227, a228)
                        };
                        let a230 = 8u8;
                        if equal(a229, a230) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a236 = {
                        let a233 = {
                            let a231 = v3;
                            let a232 = 4u8;
                            fixed_u8::bit_and(a231, a232)
                        };
                        let a234 = 4u8;
                        if equal(a233, a234) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a235, a236)?
                };
                let a248 = {
                    let a245 = {
                        let a239 = {
                            let a237 = v3;
                            let a238 = 2u8;
                            fixed_u8::bit_and(a237, a238)
                        };
                        let a240 = 2u8;
                        if equal(a239, a240) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a246 = {
                        let a243 = {
                            let a241 = v3;
                            let a242 = 1u8;
                            fixed_u8::bit_and(a241, a242)
                        };
                        let a244 = 1u8;
                        if equal(a243, a244) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a245, a246)?
                };
                nat_add(a247, a248)?
            };
            nat_add(a249, a250)
        }
    }
}

pub fn f24(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m256 = {
        let a253 = v0;
        let a254 = v1;
        let a255 = {
            let a251 = v2;
            let a252 = v1;
            nat_sub(a251, a252)
        };
        slice_bytes(a253, a254, a255)
    };
    match m256 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m258 = {
                let a257 = v3;
                utf8_decode(a257)
            };
            match m258 {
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

pub fn f25(v0: Str) -> R<bool> {
    let a259 = f26(v0)?;
    let a260 = 128u64;
    Ok(nat_lt(a259, a260))
}

pub fn f26(v0: Str) -> R<u64> {
    f23({
        let a261 = v0;
        utf8_encode(a261)
    }, 0u64)
}

pub fn run(p0: Str, p1: Str) -> R<bool> {
    f0(p0, p1)
}
