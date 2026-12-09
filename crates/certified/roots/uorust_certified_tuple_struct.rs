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
    C0(List<Adt1>, Str),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(Str, Adt2),
}

#[derive(Clone)]
pub enum Adt2 {
    C0,
    C1(List<Adt3>),
    C2,
}

#[derive(Clone)]
pub enum Adt3 {
    C0(Adt4),
    C1(Str),
}

#[derive(Clone)]
pub enum Adt4 {
    C0(Str, std::rc::Rc<Adt5>),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(bool, std::rc::Rc<Adt4>),
    C1(std::rc::Rc<Adt4>),
    C2(std::rc::Rc<Adt4>, Str),
    C3(List<Adt4>, std::rc::Rc<Adt4>),
    C4(std::rc::Rc<Adt4>),
    C5(List<Adt4>),
    C6(bool, Adt0),
    C7,
}

#[derive(Clone)]
pub enum Adt6 {
    C0(bool, Adt7, List<Adt22>, List<Adt26>, List<Str>),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(List<Adt8>, List<Adt9>, List<Adt12>, List<Adt12>, List<Adt13>, List<List<Str>>, List<Adt8>, List<Adt8>, bool, List<Adt14>, List<Adt15>, List<Adt16>, List<Adt18>, List<Str>, List<Adt12>, bool, List<Adt12>, bool, List<Adt19>, List<Adt19>, List<Adt19>, List<Adt20>),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt9 {
    C0(Str, List<(Str, Adt10)>),
}

#[derive(Clone)]
pub enum Adt10 {
    C0,
    C1,
    C2(Option<u64>),
    C3(u64),
    C4(Adt11),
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
    C15(std::rc::Rc<Adt10>),
    C16(std::rc::Rc<Adt10>, std::rc::Rc<Adt10>),
    C17(std::rc::Rc<Adt10>),
    C18(List<Adt10>),
    C19(List<Adt10>),
    C20(std::rc::Rc<Adt10>, std::rc::Rc<Adt10>, bool),
    C21(std::rc::Rc<Adt10>, bool),
    C22(List<Adt10>, std::rc::Rc<Adt10>),
    C23(Str),
}

#[derive(Clone)]
pub enum Adt11 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Adt12 {
    C0(Str, Str),
}

#[derive(Clone)]
pub enum Adt13 {
    C0(Str, List<(Str, List<(Option<Str>, Adt10)>)>),
}

#[derive(Clone)]
pub enum Adt14 {
    C0(Str, Adt11),
}

#[derive(Clone)]
pub enum Adt15 {
    C0(Str, Adt12),
}

#[derive(Clone)]
pub enum Adt16 {
    C0(Str, List<Adt17>),
}

#[derive(Clone)]
pub enum Adt17 {
    C0(u64, Str),
}

#[derive(Clone)]
pub enum Adt18 {
    C0(Str, List<i64>),
}

#[derive(Clone)]
pub enum Adt19 {
    C0(Str, Adt10),
}

#[derive(Clone)]
pub enum Adt20 {
    C0(Adt21, Str),
}

#[derive(Clone)]
pub enum Adt21 {
    C0(Str, Str, Str),
}

#[derive(Clone)]
pub enum Adt22 {
    C0(Str, Adt23),
}

#[derive(Clone)]
pub enum Adt23 {
    C0(Str, List<Adt10>, Adt10, Option<Adt24>),
}

#[derive(Clone)]
pub enum Adt24 {
    C0(List<Str>, List<Adt19>, List<Adt25>),
}

#[derive(Clone)]
pub enum Adt25 {
    C0(Str, Str, Str, Str, Adt10),
}

#[derive(Clone)]
pub enum Adt26 {
    C0(u64, List<Str>),
}

#[derive(Clone)]
pub enum Adt27 {
    C0(Str, List<Str>, Adt10, List<Str>, List<Adt28>, List<Adt30>, Str, List<Adt32>, List<Adt12>, bool, Option<List<Str>>, List<Str>, List<Adt12>, List<Adt33>, List<Adt34>, Option<Str>, List<Adt12>, List<Adt33>, List<Adt33>, Option<Adt10>, Option<Str>, List<Adt25>),
}

#[derive(Clone)]
pub enum Adt28 {
    C0(Str, Adt29),
}

#[derive(Clone)]
pub enum Adt29 {
    C0(Adt23, List<u64>),
}

#[derive(Clone)]
pub enum Adt30 {
    C0(Str, Adt31),
}

#[derive(Clone)]
pub enum Adt31 {
    C0(List<Str>, Adt4),
}

#[derive(Clone)]
pub enum Adt32 {
    C0(Str, (Str, Adt10)),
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
    C11(Adt0),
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
    C0(std::rc::Rc<Adt35>, Adt4),
}

#[derive(Clone)]
pub enum Adt38 {
    C0(Adt0, List<Adt35>),
}

#[derive(Clone)]
pub enum Adt39 {
    C0(Adt0, List<Adt40>, bool),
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
    C20(Adt0),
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
    C0(Adt0, Option<Adt54>, std::rc::Rc<Option<Adt55>>),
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
    C0(std::rc::Rc<Adt44>, Adt4),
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
    C0(std::rc::Rc<Adt44>, Str, Option<List<Adt3>>, List<Adt44>),
}

#[derive(Clone)]
pub enum Adt69 {
    C0(bool, std::rc::Rc<Adt44>),
}

#[derive(Clone)]
pub enum Adt70 {
    C0(bool, Adt0, List<Adt71>, std::rc::Rc<Option<Adt44>>),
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
    C0,
    C1,
    C2,
    C3,
}

#[derive(Clone)]
pub enum Adt78 {
    C0(Str, bool, bool),
}

#[derive(Clone)]
pub enum Adt79 {
    C0(Str, bool),
}

pub fn f0(v0: Adt0, v1: u64, v2: Adt6, v3: Adt27) -> R<Option<(Str, List<(Str, Adt10)>)>> {
    let m1 = f1(v0);
    match m1 {
        None => {
            Ok(None::<(Str, List<(Str, Adt10)>)>)
        }
        Some(v4) => {
            let v5: Option<Str> = f2(v3)?;
            let v6: Str = f3(v2.clone(), v5, v4)?;
            let m5 = f4({
                let m4 = match v2 {
                    Adt6::C0(_, h3, _, _, _) => {
                        h3
                    }
                };
                match m4 {
                    Adt7::C0(_, h2, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                        h2
                    }
                }
            }, v6.clone());
            match m5 {
                None => {
                    Ok(None::<(Str, List<(Str, Adt10)>)>)
                }
                Some(v7) => {
                    let v8: bool = f5(f6(v7.clone(), 0u64)?)?;
                    if if v8 {
                        let a7 = {
                            let a6 = v7.clone();
                            length_list(a6)
                        };
                        let a8 = v1;
                        nat_eq(a7, a8)
                    } else {
                        false
                    } {
                        Ok(Some((v6, v7)))
                    } else {
                        Ok(None::<(Str, List<(Str, Adt10)>)>)
                    }
                }
            }
        }
    }
}

pub fn f1(v0: Adt0) -> Option<Str> {
    let a12 = {
        let a10 = {
            let a9 = f7(v0.clone());
            length_list(a9)
        };
        let a11 = 1u64;
        nat_eq(a10, a11)
    };
    if bool_not(a12) {
        None::<Str>
    } else {
        let m15 = {
            let a13 = f7(v0);
            let a14 = 0u64;
            index_list(a13, a14)
        };
        match m15 {
            None => {
                None::<Str>
            }
            Some(v1) => {
                if f8(v1.clone()) {
                    Some(f9(v1))
                } else {
                    None::<Str>
                }
            }
        }
    }
}

pub fn f2(v0: Adt27) -> R<Option<Str>> {
    let m16 = f10(v0)?;
    match m16 {
        None => {
            Ok(None::<Str>)
        }
        Some(v1) => {
            let v2: Str = match v1.clone() {
                Adt12::C0(h17, _) => {
                    h17
                }
            };
            let _: Str = match v1 {
                Adt12::C0(_, h18) => {
                    h18
                }
            };
            Ok(Some(v2))
        }
    }
}

pub fn f3(v0: Adt6, v1: Option<Str>, v2: Str) -> R<Str> {
    let a19 = v2.clone();
    let a20 = Str::lit("Self");
    if equal(a19, a20) {
        let m21 = v1;
        match m21 {
            None => {
                f11(match v0 {
                    Adt6::C0(_, h22, _, _, _) => {
                        h22
                    }
                }, v2)
            }
            Some(v3) => {
                f11(match v0 {
                    Adt6::C0(_, h23, _, _, _) => {
                        h23
                    }
                }, v3)
            }
        }
    } else {
        f11(match v0 {
            Adt6::C0(_, h24, _, _, _) => {
                h24
            }
        }, v2)
    }
}

pub fn f4(p31: List<Adt9>, v1: Str) -> Option<List<(Str, Adt10)>> {
    let m30 = p31;
    {
        let mut m30 = m30;
        loop {
            let step = {
                let v0 = m30;
                let m25 = v0;
                match m25.uncons() {
                    None => {
                        Err::<List<Adt9>, Option<List<(Str, Adt10)>>>(None::<List<(Str, Adt10)>>)
                    }
                    Some((v2, v3)) => {
                        let a27 = match v2.clone() {
                            Adt9::C0(h26, _) => {
                                h26
                            }
                        };
                        let a28 = v1.clone();
                        if equal(a27, a28) {
                            Err::<List<Adt9>, Option<List<(Str, Adt10)>>>(Some(match v2 {
                                Adt9::C0(_, h29) => {
                                    h29
                                }
                            }))
                        } else {
                            Ok::<List<Adt9>, Option<List<(Str, Adt10)>>>(v3)
                        }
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

pub fn f5(p42: List<(u64, (Str, Adt10))>) -> R<bool> {
    let m41 = p42;
    {
        let mut m41 = m41;
        loop {
            let step = {
                let v0 = m41;
                let m32 = v0;
                match m32.uncons() {
                    None => {
                        Err::<List<(u64, (Str, Adt10))>, R<bool>>(Ok(true))
                    }
                    Some((v1, v2)) => {
                        let v3: u64 = {
                            let (h33, _) = v1;
                            h33
                        };
                        let v4: (Str, Adt10) = {
                            let (_, h34) = v1;
                            h34
                        };
                        let v5: Str = {
                            let (h35, _) = v4;
                            h35
                        };
                        let _: Adt10 = {
                            let (_, h36) = v4;
                            h36
                        };
                        let a39 = v5;
                        let a40 = f12({
                            let a37 = List::cons(f13(v3)?, List::<Str>::nil());
                            let a38 = Str::lit("");
                            join(a37, a38)
                        })?;
                        if equal(a39, a40) {
                            Ok::<List<(u64, (Str, Adt10))>, R<bool>>(v2)
                        } else {
                            Err::<List<(u64, (Str, Adt10))>, R<bool>>(Ok(false))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m41 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f6(v0: List<(Str, Adt10)>, v1: u64) -> R<List<(u64, (Str, Adt10))>> {
    let m43 = v0;
    match m43.uncons() {
        None => {
            Ok(List::<(u64, (Str, Adt10))>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons((v1, v2), f6(v3, {
                let a44 = v1;
                let a45 = 1u64;
                nat_add(a44, a45)?
            })?))
        }
    }
}

pub fn f7(v0: Adt0) -> List<Adt1> {
    let m46 = v0;
    match m46 {
        Adt0::C0(v1, _) => {
            v1
        }
    }
}

pub fn f8(v0: Adt1) -> bool {
    let m47 = f14(v0);
    match m47 {
        Adt2::C0 => {
            true
        }
        Adt2::C1(_) => {
            false
        }
        Adt2::C2 => {
            false
        }
    }
}

pub fn f9(v0: Adt1) -> Str {
    let m48 = v0;
    match m48 {
        Adt1::C0(v1, _) => {
            v1
        }
    }
}

pub fn f10(v0: Adt27) -> R<Option<Adt12>> {
    let m50 = f15(match v0.clone() {
        Adt27::C0(h49, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
            h49
        }
    }, Str::lit("::"))?;
    match m50 {
        None => {
            Ok(None::<Adt12>)
        }
        Some(v1) => {
            Ok(Some(Adt12::C0(f16(match v0.clone() {
                Adt27::C0(h51, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                    h51
                }
            }, 0u64, v1), f16(match v0.clone() {
                Adt27::C0(h52, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                    h52
                }
            }, {
                let a53 = v1;
                let a54 = f17(Str::lit("::"));
                nat_add(a53, a54)?
            }, f17(match v0 {
                Adt27::C0(h55, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                    h55
                }
            })))))
        }
    }
}

pub fn f11(v0: Adt7, v1: Str) -> R<Str> {
    let v2: Str = f18(v1)?;
    let v3: Str = f19(v2.clone(), v0.clone());
    let a56 = f20(v2, f21());
    if if bool_not(a56) {
        f20(v3.clone(), f21())
    } else {
        false
    } {
        let m58 = f22(match v0 {
            Adt7::C0(_, _, h57, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                h57
            }
        }, v3.clone());
        match m58 {
            None => {
                Ok(v3)
            }
            Some(v4) => {
                Ok(v4)
            }
        }
    } else {
        Ok(v3)
    }
}

pub fn f12(v0: Str) -> R<Str> {
    let m59 = f23(v0.clone(), 4294967295u64)?;
    match m59 {
        Ok(v1) => {
            let a60 = List::cons(Str::lit("item"), List::cons(f13(v1)?, List::<Str>::nil()));
            let a61 = Str::lit("");
            Ok(join(a60, a61))
        }
        Err(_) => {
            f24(v0)
        }
    }
}

pub fn f13(v0: u64) -> R<Str> {
    Ok(f25({
        let a62 = v0;
        let a63 = 1u64;
        nat_add(a62, a63)?
    }, v0))
}

pub fn f14(v0: Adt1) -> Adt2 {
    let m64 = v0;
    match m64 {
        Adt1::C0(_, v2) => {
            v2
        }
    }
}

pub fn f15(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a65 = v0;
        utf8_encode(a65)
    };
    f26({
        let a67 = {
            let a66 = v2.clone();
            length_bytes(a66)
        };
        let a68 = 1u64;
        nat_add(a67, a68)?
    }, v2, {
        let a69 = v1;
        utf8_encode(a69)
    }, 0u64)
}

pub fn f16(v0: Str, v1: u64, v2: u64) -> Str {
    f27({
        let a70 = v0;
        utf8_encode(a70)
    }, v1, v2)
}

pub fn f17(v0: Str) -> u64 {
    let a72 = {
        let a71 = v0;
        utf8_encode(a71)
    };
    length_bytes(a72)
}

pub fn f18(v0: Str) -> R<Str> {
    let m73 = f28(v0.clone())?;
    match m73 {
        None => {
            Ok(v0)
        }
        Some(v1) => {
            let v2: Str = match v1.clone() {
                Adt12::C0(h74, _) => {
                    h74
                }
            };
            let v3: Str = match v1 {
                Adt12::C0(_, h75) => {
                    h75
                }
            };
            let m76 = f29(v3, Str::lit(">"));
            match m76 {
                None => {
                    Ok(v0)
                }
                Some(v4) => {
                    if f30(f31(v4, Str::lit(","))?)? {
                        f32(v2)
                    } else {
                        Ok(v0)
                    }
                }
            }
        }
    }
}

pub fn f19(v0: Str, v1: Adt7) -> Str {
    let m77 = f33(v0.clone(), v1);
    match m77 {
        None => {
            v0
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f20(v0: Str, v1: Str) -> bool {
    f34({
        let a78 = v0;
        utf8_encode(a78)
    }, 0u64, {
        let a79 = v1;
        utf8_encode(a79)
    })
}

pub fn f21() -> Str {
    Str::lit("@type_")
}

pub fn f22(p86: List<Adt12>, v1: Str) -> Option<Str> {
    let m85 = p86;
    {
        let mut m85 = m85;
        loop {
            let step = {
                let v0 = m85;
                let m80 = v0;
                match m80.uncons() {
                    None => {
                        Err::<List<Adt12>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a82 = match v2.clone() {
                            Adt12::C0(h81, _) => {
                                h81
                            }
                        };
                        let a83 = v1.clone();
                        if equal(a82, a83) {
                            Err::<List<Adt12>, Option<Str>>(Some(match v2 {
                                Adt12::C0(_, h84) => {
                                    h84
                                }
                            }))
                        } else {
                            Ok::<List<Adt12>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m85 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f23(v0: Str, v1: u64) -> R<Result<u64, Adt77>> {
    let v2: Bytes = {
        let a87 = v0;
        utf8_encode(a87)
    };
    let v3: u64 = {
        let a88 = v2.clone();
        length_bytes(a88)
    };
    let a89 = v3;
    let a90 = 0u64;
    if nat_eq(a89, a90) {
        Ok(Err::<u64, Adt77>(Adt77::C0))
    } else {
        let a91 = f35(v2.clone(), 0u64)?;
        let a92 = 43u64;
        if nat_eq(a91, a92) {
            let a93 = v3;
            let a94 = 1u64;
            if nat_eq(a93, a94) {
                Ok(Err::<u64, Adt77>(Adt77::C1))
            } else {
                f36(v3, v2, 1u64, 0u64, v1)
            }
        } else {
            f36(v3, v2, 0u64, 0u64, v1)
        }
    }
}

pub fn f24(v0: Str) -> R<Str> {
    let v1: Str = f37(List::cons(f38(v0, Str::lit("r#"))?, List::<Str>::nil()))?;
    let a95 = v1.clone();
    let a96 = Str::lit("");
    if if equal(a95, a96) {
        true
    } else {
        f39(f40(), v1.clone())
    } {
        let a97 = List::cons(v1, List::cons(Str::lit("Value"), List::<Str>::nil()));
        let a98 = Str::lit("");
        Ok(join(a97, a98))
    } else {
        Ok(v1)
    }
}

pub fn f25(v0: u64, v1: u64) -> Str {
    let m99 = v0;
    if m99 == 0 {
        Str::lit("")
    } else {
        let v2 = m99 - 1;
        let a100 = v1;
        let a101 = 10u64;
        if nat_lt(a100, a101) {
            f41(v1)
        } else {
            let a108 = List::cons(f25(v2, {
                let a102 = v1;
                let a103 = 10u64;
                let a104 = 0u64;
                nat_quot(a102, a103, a104)
            }), List::cons(f41({
                let a105 = v1;
                let a106 = 10u64;
                let a107 = 0u64;
                nat_rem(a105, a106, a107)
            }), List::<Str>::nil()));
            let a109 = Str::lit("");
            join(a108, a109)
        }
    }
}

pub fn f26(p120: u64, v1: Bytes, v2: Bytes, p121: u64) -> R<Option<u64>> {
    let m119 = (p120, p121);
    {
        let mut m119 = m119;
        loop {
            let step = {
                let (v0, v3) = m119;
                let m110 = v0;
                if m110 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m110 - 1;
                    let a115 = {
                        let a111 = v1.clone();
                        length_bytes(a111)
                    };
                    let a116 = {
                        let a113 = v3;
                        let a114 = {
                            let a112 = v2.clone();
                            length_bytes(a112)
                        };
                        nat_add(a113, a114)?
                    };
                    if nat_lt(a115, a116) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f34(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a117 = v3;
                                let a118 = 1u64;
                                nat_add(a117, a118)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m119 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f27(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m127 = {
        let a124 = v0;
        let a125 = v1;
        let a126 = {
            let a122 = v2;
            let a123 = v1;
            nat_sub(a122, a123)
        };
        slice_bytes(a124, a125, a126)
    };
    match m127 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m129 = {
                let a128 = v3;
                utf8_decode(a128)
            };
            match m129 {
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

pub fn f28(v0: Str) -> R<Option<Adt12>> {
    let m130 = f15(v0.clone(), Str::lit("<"))?;
    match m130 {
        None => {
            Ok(None::<Adt12>)
        }
        Some(v1) => {
            Ok(Some(Adt12::C0(f16(v0.clone(), 0u64, v1), f16(v0.clone(), {
                let a131 = v1;
                let a132 = f17(Str::lit("<"));
                nat_add(a131, a132)?
            }, f17(v0)))))
        }
    }
}

pub fn f29(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a133 = v0.clone();
        utf8_encode(a133)
    };
    let v3: u64 = {
        let a134 = v2.clone();
        length_bytes(a134)
    };
    let v4: u64 = f17(v1.clone());
    if f42(v0, v1) {
        Some(f27(v2, 0u64, {
            let a135 = v3;
            let a136 = v4;
            nat_sub(a135, a136)
        }))
    } else {
        None::<Str>
    }
}

pub fn f30(p139: List<Str>) -> R<bool> {
    let m138 = p139;
    {
        let mut m138 = m138;
        loop {
            let step = {
                let v0 = m138;
                let m137 = v0;
                match m137.uncons() {
                    None => {
                        Err::<List<Str>, R<bool>>(Ok(true))
                    }
                    Some((v1, v2)) => {
                        if f43(v1)? {
                            Ok::<List<Str>, R<bool>>(v2)
                        } else {
                            Err::<List<Str>, R<bool>>(Ok(false))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m138 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f31(v0: Str, v1: Str) -> R<List<Str>> {
    let v2: Bytes = {
        let a140 = v0.clone();
        utf8_encode(a140)
    };
    let v3: Bytes = {
        let a141 = v1;
        utf8_encode(a141)
    };
    let a143 = {
        let a142 = v3.clone();
        length_bytes(a142)
    };
    let a144 = 0u64;
    if nat_eq(a143, a144) {
        Ok(List::cons(Str::lit(""), {
            let a145 = f44(v0)?;
            let a146 = List::cons(Str::lit(""), List::<Str>::nil());
            append_list(a145, a146)
        }))
    } else {
        f45({
            let a148 = {
                let a147 = v2.clone();
                length_bytes(a147)
            };
            let a149 = 1u64;
            nat_add(a148, a149)?
        }, v2, v3, 0u64, 0u64)
    }
}

pub fn f32(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a150 = v0;
        utf8_encode(a150)
    };
    let v2: u64 = {
        let a151 = v1.clone();
        length_bytes(a151)
    };
    Ok(f27(v1.clone(), 0u64, f46(v2, v1, v2)?))
}

pub fn f33(v0: Str, v1: Adt7) -> Option<Str> {
    let m153 = f47(match v1 {
        Adt7::C0(_, _, h152, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
            h152
        }
    }, v0);
    match m153 {
        None => {
            None::<Str>
        }
        Some(v2) => {
            Some(v2)
        }
    }
}

pub fn f34(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m158 = {
        let a155 = v0;
        let a156 = v1;
        let a157 = {
            let a154 = v2.clone();
            length_bytes(a154)
        };
        slice_bytes(a155, a156, a157)
    };
    match m158 {
        None => {
            false
        }
        Some(v3) => {
            let a159 = v3;
            let a160 = v2;
            equal(a159, a160)
        }
    }
}

pub fn f35(v0: Bytes, v1: u64) -> R<u64> {
    let m163 = {
        let a161 = v0;
        let a162 = v1;
        index_bytes(a161, a162)
    };
    match m163 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a208 = {
                let a184 = {
                    let a172 = {
                        let a166 = {
                            let a164 = v3;
                            let a165 = 128u8;
                            fixed_u8::bit_and(a164, a165)
                        };
                        let a167 = 128u8;
                        if equal(a166, a167) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a173 = {
                        let a170 = {
                            let a168 = v3;
                            let a169 = 64u8;
                            fixed_u8::bit_and(a168, a169)
                        };
                        let a171 = 64u8;
                        if equal(a170, a171) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a172, a173)?
                };
                let a185 = {
                    let a182 = {
                        let a176 = {
                            let a174 = v3;
                            let a175 = 32u8;
                            fixed_u8::bit_and(a174, a175)
                        };
                        let a177 = 32u8;
                        if equal(a176, a177) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a183 = {
                        let a180 = {
                            let a178 = v3;
                            let a179 = 16u8;
                            fixed_u8::bit_and(a178, a179)
                        };
                        let a181 = 16u8;
                        if equal(a180, a181) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a182, a183)?
                };
                nat_add(a184, a185)?
            };
            let a209 = {
                let a206 = {
                    let a194 = {
                        let a188 = {
                            let a186 = v3;
                            let a187 = 8u8;
                            fixed_u8::bit_and(a186, a187)
                        };
                        let a189 = 8u8;
                        if equal(a188, a189) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a195 = {
                        let a192 = {
                            let a190 = v3;
                            let a191 = 4u8;
                            fixed_u8::bit_and(a190, a191)
                        };
                        let a193 = 4u8;
                        if equal(a192, a193) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a194, a195)?
                };
                let a207 = {
                    let a204 = {
                        let a198 = {
                            let a196 = v3;
                            let a197 = 2u8;
                            fixed_u8::bit_and(a196, a197)
                        };
                        let a199 = 2u8;
                        if equal(a198, a199) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a205 = {
                        let a202 = {
                            let a200 = v3;
                            let a201 = 1u8;
                            fixed_u8::bit_and(a200, a201)
                        };
                        let a203 = 1u8;
                        if equal(a202, a203) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a204, a205)?
                };
                nat_add(a206, a207)?
            };
            nat_add(a208, a209)
        }
    }
}

pub fn f36(p229: u64, v1: Bytes, p230: u64, p231: u64, v4: u64) -> R<Result<u64, Adt77>> {
    let m228 = (p229, (p230, p231));
    {
        let mut m228 = m228;
        loop {
            let step = {
                let (v0, (v2, v3)) = m228;
                let m210 = v0;
                if m210 == 0 {
                    Err::<(u64, (u64, u64)), R<Result<u64, Adt77>>>(Ok(Ok::<u64, Adt77>(v3)))
                } else {
                    let v5 = m210 - 1;
                    let a212 = {
                        let a211 = v1.clone();
                        length_bytes(a211)
                    };
                    let a213 = v2;
                    if nat_le(a212, a213) {
                        Err::<(u64, (u64, u64)), R<Result<u64, Adt77>>>(Ok(Ok::<u64, Adt77>(v3)))
                    } else {
                        let v6: u64 = f35(v1.clone(), v2)?;
                        let a214 = 48u64;
                        let a215 = v6;
                        if if nat_le(a214, a215) {
                            let a216 = v6;
                            let a217 = 57u64;
                            nat_le(a216, a217)
                        } else {
                            false
                        } {
                            let v7: u64 = {
                                let a222 = {
                                    let a218 = v3;
                                    let a219 = 10u64;
                                    nat_mul(a218, a219)?
                                };
                                let a223 = {
                                    let a220 = v6;
                                    let a221 = 48u64;
                                    nat_sub(a220, a221)
                                };
                                nat_add(a222, a223)?
                            };
                            let a224 = v4;
                            let a225 = v7;
                            if nat_lt(a224, a225) {
                                Err::<(u64, (u64, u64)), R<Result<u64, Adt77>>>(Ok(Err::<u64, Adt77>(Adt77::C2)))
                            } else {
                                Ok::<(u64, (u64, u64)), R<Result<u64, Adt77>>>((v5, ({
                                    let a226 = v2;
                                    let a227 = 1u64;
                                    nat_add(a226, a227)?
                                }, v7)))
                            }
                        } else {
                            Err::<(u64, (u64, u64)), R<Result<u64, Adt77>>>(Ok(Err::<u64, Adt77>(Adt77::C1)))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m228 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f37(v0: List<Str>) -> R<Str> {
    let a232 = f48(f49(f44(f50(v0)?)?, 0u64)?)?;
    let a233 = Str::lit("");
    Ok(join(a232, a233))
}

pub fn f38(v0: Str, v1: Str) -> R<Str> {
    let v2: Bytes = {
        let a234 = v0.clone();
        utf8_encode(a234)
    };
    let v3: Bytes = {
        let a235 = v1;
        utf8_encode(a235)
    };
    let a237 = {
        let a236 = v3.clone();
        length_bytes(a236)
    };
    let a238 = 0u64;
    if nat_eq(a237, a238) {
        Ok(v0)
    } else {
        Ok(f27(v2.clone(), f51({
            let a239 = v2.clone();
            length_bytes(a239)
        }, v2.clone(), v3, 0u64)?, {
            let a240 = v2;
            length_bytes(a240)
        }))
    }
}

pub fn f39(p245: List<Str>, v1: Str) -> bool {
    let m244 = p245;
    {
        let mut m244 = m244;
        loop {
            let step = {
                let v0 = m244;
                let m241 = v0;
                match m241.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a242 = v2;
                        let a243 = v1.clone();
                        if equal(a242, a243) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m244 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f40() -> List<Str> {
    let a274 = {
        let a258 = {
            let a250 = {
                let a246 = List::cons(Str::lit("at"), List::cons(Str::lit("by"), List::cons(Str::lit("calc"), List::cons(Str::lit("def"), List::cons(Str::lit("do"), List::cons(Str::lit("else"), List::<Str>::nil()))))));
                let a247 = List::cons(Str::lit("end"), List::cons(Str::lit("example"), List::cons(Str::lit("fun"), List::cons(Str::lit("have"), List::cons(Str::lit("if"), List::cons(Str::lit("in"), List::<Str>::nil()))))));
                append_list(a246, a247)
            };
            let a251 = {
                let a248 = List::cons(Str::lit("instance"), List::cons(Str::lit("let"), List::cons(Str::lit("match"), List::cons(Str::lit("mut"), List::cons(Str::lit("nomatch"), List::cons(Str::lit("open"), List::<Str>::nil()))))));
                let a249 = List::cons(Str::lit("prop"), List::cons(Str::lit("return"), List::cons(Str::lit("show"), List::cons(Str::lit("then"), List::cons(Str::lit("theorem"), List::cons(Str::lit("type"), List::cons(Str::lit("where"), List::<Str>::nil())))))));
                append_list(a248, a249)
            };
            append_list(a250, a251)
        };
        let a259 = {
            let a256 = {
                let a252 = List::cons(Str::lit("with"), List::cons(Str::lit("from"), List::cons(Str::lit("for"), List::cons(Str::lit("try"), List::cons(Str::lit("catch"), List::cons(Str::lit("break"), List::<Str>::nil()))))));
                let a253 = List::cons(Str::lit("continue"), List::cons(Str::lit("unless"), List::cons(Str::lit("structure"), List::cons(Str::lit("inductive"), List::cons(Str::lit("class"), List::cons(Str::lit("namespace"), List::cons(Str::lit("section"), List::<Str>::nil())))))));
                append_list(a252, a253)
            };
            let a257 = {
                let a254 = List::cons(Str::lit("local"), List::cons(Str::lit("private"), List::cons(Str::lit("protected"), List::cons(Str::lit("partial"), List::cons(Str::lit("unsafe"), List::cons(Str::lit("macro"), List::<Str>::nil()))))));
                let a255 = List::cons(Str::lit("syntax"), List::cons(Str::lit("import"), List::cons(Str::lit("export"), List::cons(Str::lit("axiom"), List::cons(Str::lit("abbrev"), List::cons(Str::lit("opaque"), List::cons(Str::lit("mutual"), List::<Str>::nil())))))));
                append_list(a254, a255)
            };
            append_list(a256, a257)
        };
        append_list(a258, a259)
    };
    let a275 = {
        let a272 = {
            let a264 = {
                let a260 = List::cons(Str::lit("variable"), List::cons(Str::lit("universe"), List::cons(Str::lit("deriving"), List::cons(Str::lit("extends"), List::cons(Str::lit("suffices"), List::cons(Str::lit("obtain"), List::<Str>::nil()))))));
                let a261 = List::cons(Str::lit("record"), List::cons(Str::lit("ctor"), List::cons(Str::lit("prim"), List::cons(Str::lit("project"), List::cons(Str::lit("cons"), List::cons(Str::lit("nil"), List::<Str>::nil()))))));
                append_list(a260, a261)
            };
            let a265 = {
                let a262 = List::cons(Str::lit("not"), List::cons(Str::lit("true"), List::cons(Str::lit("false"), List::cons(Str::lit("forall"), List::cons(Str::lit("first"), List::cons(Str::lit("second"), List::<Str>::nil()))))));
                let a263 = List::cons(Str::lit("apply"), List::cons(Str::lit("ref"), List::cons(Str::lit("checked"), List::cons(Str::lit("self"), List::cons(Str::lit("noncomputable"), List::cons(Str::lit("termination_by"), List::cons(Str::lit("and_congr"), List::<Str>::nil())))))));
                append_list(a262, a263)
            };
            append_list(a264, a265)
        };
        let a273 = {
            let a270 = {
                let a266 = List::cons(Str::lit("and_true"), List::cons(Str::lit("beq_iff_eq"), List::cons(Str::lit("congr"), List::cons(Str::lit("decide"), List::cons(Str::lit("decide_eq_false_iff_not"), List::cons(Str::lit("decide_eq_true_eq"), List::<Str>::nil()))))));
                let a267 = List::cons(Str::lit("id"), List::cons(Str::lit("reduceIte"), List::cons(Str::lit("rfl"), List::cons(Str::lit("true_and"), List::cons(Str::lit("isFalse"), List::cons(Str::lit("isTrue"), List::cons(Str::lit("none"), List::<Str>::nil())))))));
                append_list(a266, a267)
            };
            let a271 = {
                let a268 = List::cons(Str::lit("some"), List::cons(Str::lit("below"), List::cons(Str::lit("brecOn"), List::cons(Str::lit("casesOn"), List::cons(Str::lit("ctorElim"), List::cons(Str::lit("ctorElimType"), List::<Str>::nil()))))));
                let a269 = List::cons(Str::lit("ctorIdx"), List::cons(Str::lit("mk"), List::cons(Str::lit("noConfusion"), List::cons(Str::lit("noConfusionType"), List::cons(Str::lit("rec"), List::cons(Str::lit("recOn"), List::cons(Str::lit("toCtorIdx"), List::<Str>::nil())))))));
                append_list(a268, a269)
            };
            append_list(a270, a271)
        };
        append_list(a272, a273)
    };
    append_list(a274, a275)
}

pub fn f41(v0: u64) -> Str {
    let a276 = v0;
    let a277 = 0u64;
    if nat_eq(a276, a277) {
        Str::lit("0")
    } else {
        let a278 = v0;
        let a279 = 1u64;
        if nat_eq(a278, a279) {
            Str::lit("1")
        } else {
            let a280 = v0;
            let a281 = 2u64;
            if nat_eq(a280, a281) {
                Str::lit("2")
            } else {
                let a282 = v0;
                let a283 = 3u64;
                if nat_eq(a282, a283) {
                    Str::lit("3")
                } else {
                    let a284 = v0;
                    let a285 = 4u64;
                    if nat_eq(a284, a285) {
                        Str::lit("4")
                    } else {
                        let a286 = v0;
                        let a287 = 5u64;
                        if nat_eq(a286, a287) {
                            Str::lit("5")
                        } else {
                            let a288 = v0;
                            let a289 = 6u64;
                            if nat_eq(a288, a289) {
                                Str::lit("6")
                            } else {
                                let a290 = v0;
                                let a291 = 7u64;
                                if nat_eq(a290, a291) {
                                    Str::lit("7")
                                } else {
                                    let a292 = v0;
                                    let a293 = 8u64;
                                    if nat_eq(a292, a293) {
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

pub fn f42(v0: Str, v1: Str) -> bool {
    let v2: Bytes = {
        let a294 = v0;
        utf8_encode(a294)
    };
    let v3: Bytes = {
        let a295 = v1;
        utf8_encode(a295)
    };
    let v4: u64 = {
        let a296 = v2.clone();
        length_bytes(a296)
    };
    let v5: u64 = {
        let a297 = v3.clone();
        length_bytes(a297)
    };
    let a298 = v5;
    let a299 = v4;
    if nat_le(a298, a299) {
        f34(v2, {
            let a300 = v4;
            let a301 = v5;
            nat_sub(a300, a301)
        }, v3)
    } else {
        false
    }
}

pub fn f43(v0: Str) -> R<bool> {
    let m302 = f52(f53(v0)?, Str::lit("'"));
    match m302 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            let a303 = f54(v1, Str::lit("'"))?;
            Ok(bool_not(a303))
        }
    }
}

pub fn f44(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a304 = v0;
        utf8_encode(a304)
    };
    f55({
        let a305 = v1.clone();
        length_bytes(a305)
    }, v1, 0u64)
}

pub fn f45(v0: u64, v1: Bytes, v2: Bytes, v3: u64, v4: u64) -> R<List<Str>> {
    let m306 = v0;
    if m306 == 0 {
        Ok(List::cons(f27(v1.clone(), v3, {
            let a307 = v1;
            length_bytes(a307)
        }), List::<Str>::nil()))
    } else {
        let v5 = m306 - 1;
        let a312 = {
            let a308 = v1.clone();
            length_bytes(a308)
        };
        let a313 = {
            let a310 = v4;
            let a311 = {
                let a309 = v2.clone();
                length_bytes(a309)
            };
            nat_add(a310, a311)?
        };
        if nat_lt(a312, a313) {
            Ok(List::cons(f27(v1.clone(), v3, {
                let a314 = v1;
                length_bytes(a314)
            }), List::<Str>::nil()))
        } else {
            if f34(v1.clone(), v4, v2.clone()) {
                Ok(List::cons(f27(v1.clone(), v3, v4), f45(v5, v1, v2.clone(), {
                    let a316 = v4;
                    let a317 = {
                        let a315 = v2.clone();
                        length_bytes(a315)
                    };
                    nat_add(a316, a317)?
                }, {
                    let a319 = v4;
                    let a320 = {
                        let a318 = v2;
                        length_bytes(a318)
                    };
                    nat_add(a319, a320)?
                })?))
            } else {
                f45(v5, v1, v2, v3, {
                    let a321 = v4;
                    let a322 = 1u64;
                    nat_add(a321, a322)?
                })
            }
        }
    }
}

pub fn f46(p329: u64, v1: Bytes, p330: u64) -> R<u64> {
    let m328 = (p329, p330);
    {
        let mut m328 = m328;
        loop {
            let step = {
                let (v0, v2) = m328;
                let m323 = v0;
                if m323 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m323 - 1;
                    let v4: u64 = f56(v1.clone(), v2)?;
                    let a324 = v4;
                    let a325 = 0u64;
                    if nat_eq(a324, a325) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a326 = v2;
                            let a327 = v4;
                            nat_sub(a326, a327)
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m328 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f47(p337: List<Adt12>, v1: Str) -> Option<Str> {
    let m336 = p337;
    {
        let mut m336 = m336;
        loop {
            let step = {
                let v0 = m336;
                let m331 = v0;
                match m331.uncons() {
                    None => {
                        Err::<List<Adt12>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a333 = match v2.clone() {
                            Adt12::C0(h332, _) => {
                                h332
                            }
                        };
                        let a334 = v1.clone();
                        if equal(a333, a334) {
                            Err::<List<Adt12>, Option<Str>>(Some(match v2 {
                                Adt12::C0(_, h335) => {
                                    h335
                                }
                            }))
                        } else {
                            Ok::<List<Adt12>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m336 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f48(v0: List<Adt17>) -> R<List<Str>> {
    let m338 = v0;
    match m338.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt17::C0(h339, _) => {
                    h339
                }
            };
            let v4: Str = match v1 {
                Adt17::C0(_, h340) => {
                    h340
                }
            };
            Ok(List::cons({
                let a341 = v3;
                let a342 = 0u64;
                if nat_eq(a341, a342) {
                    f57(v4)?
                } else {
                    v4
                }
            }, f48(v2)?))
        }
    }
}

pub fn f49(v0: List<Str>, v1: u64) -> R<List<Adt17>> {
    let m343 = v0;
    match m343.uncons() {
        None => {
            Ok(List::<Adt17>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt17::C0(v1, v2), f49(v3, {
                let a344 = v1;
                let a345 = 1u64;
                nat_add(a344, a345)?
            })?))
        }
    }
}

pub fn f50(v0: List<Str>) -> R<Str> {
    let v1: Str = Str::lit("");
    let v2: Str = f58(v0, v1)?;
    if f59(v2.clone())? {
        let a346 = List::cons(Str::lit("N"), List::cons(v2, List::<Str>::nil()));
        let a347 = Str::lit("");
        Ok(join(a346, a347))
    } else {
        Ok(v2)
    }
}

pub fn f51(p353: u64, v1: Bytes, v2: Bytes, p354: u64) -> R<u64> {
    let m352 = (p353, p354);
    {
        let mut m352 = m352;
        loop {
            let step = {
                let (v0, v3) = m352;
                let m348 = v0;
                if m348 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v3))
                } else {
                    let v4 = m348 - 1;
                    if f34(v1.clone(), v3, v2.clone()) {
                        Ok::<(u64, u64), R<u64>>((v4, {
                            let a350 = v3;
                            let a351 = {
                                let a349 = v2.clone();
                                length_bytes(a349)
                            };
                            nat_add(a350, a351)?
                        }))
                    } else {
                        Err::<(u64, u64), R<u64>>(Ok(v3))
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

pub fn f52(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a355 = v0;
        utf8_encode(a355)
    };
    let v3: Bytes = {
        let a356 = v1;
        utf8_encode(a356)
    };
    if f34(v2.clone(), 0u64, v3.clone()) {
        Some(f27(v2.clone(), {
            let a357 = v3;
            length_bytes(a357)
        }, {
            let a358 = v2;
            length_bytes(a358)
        }))
    } else {
        None::<Str>
    }
}

pub fn f53(v0: Str) -> R<Str> {
    f32(f60(v0)?)
}

pub fn f54(v0: Str, v1: Str) -> R<bool> {
    let m359 = f15(v0, v1)?;
    match m359 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f55(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m360 = v0;
    if m360 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m360 - 1;
        let a362 = {
            let a361 = v1.clone();
            length_bytes(a361)
        };
        let a363 = v2;
        if nat_le(a362, a363) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f61(f35(v1.clone(), v2)?);
            Ok(List::cons(f27(v1.clone(), v2, {
                let a364 = v2;
                let a365 = v4;
                nat_add(a364, a365)?
            }), f55(v3, v1, {
                let a366 = v2;
                let a367 = v4;
                nat_add(a366, a367)?
            })?))
        }
    }
}

pub fn f56(v0: Bytes, v1: u64) -> R<u64> {
    let a368 = v1;
    let a369 = 0u64;
    if nat_eq(a368, a369) {
        Ok(0u64)
    } else {
        if f62(f35(v0.clone(), {
            let a370 = v1;
            let a371 = 1u64;
            nat_sub(a370, a371)
        })?) {
            Ok(1u64)
        } else {
            let a372 = 2u64;
            let a373 = v1;
            if if nat_le(a372, a373) {
                let a376 = f63(v0.clone(), {
                    let a374 = v1;
                    let a375 = 2u64;
                    nat_sub(a374, a375)
                })?;
                let a377 = 2u64;
                nat_eq(a376, a377)
            } else {
                false
            } {
                Ok(2u64)
            } else {
                let a378 = 3u64;
                let a379 = v1;
                if if nat_le(a378, a379) {
                    let a382 = f63(v0, {
                        let a380 = v1;
                        let a381 = 3u64;
                        nat_sub(a380, a381)
                    })?;
                    let a383 = 3u64;
                    nat_eq(a382, a383)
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

pub fn f57(v0: Str) -> R<Str> {
    f64(v0, 65u64, Bytes::lit(&[0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a]))
}

pub fn f58(p389: List<Str>, p390: Str) -> R<Str> {
    let m388 = (p389, p390);
    {
        let mut m388 = m388;
        loop {
            let step = {
                let (v0, v1) = m388;
                let m384 = v0;
                match m384.uncons() {
                    None => {
                        Err::<(List<Str>, Str), R<Str>>(Ok(v1))
                    }
                    Some((v2, v3)) => {
                        let v4: bool = true;
                        let v5: bool = false;
                        let v6: Adt78 = f65(f44(v2)?, Adt78::C0(v1, v5, v4))?;
                        let v7: Str = match v6.clone() {
                            Adt78::C0(h385, _, _) => {
                                h385
                            }
                        };
                        let _: bool = match v6.clone() {
                            Adt78::C0(_, h386, _) => {
                                h386
                            }
                        };
                        let _: bool = match v6 {
                            Adt78::C0(_, _, h387) => {
                                h387
                            }
                        };
                        Ok::<(List<Str>, Str), R<Str>>((v3, v7))
                    }
                }
            };
            match step {
                Ok(next) => { m388 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f59(v0: Str) -> R<bool> {
    let m393 = {
        let a391 = f44(v0)?;
        let a392 = 0u64;
        index_list(a391, a392)
    };
    match m393 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            f66(v1)
        }
    }
}

pub fn f60(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a394 = v0;
        utf8_encode(a394)
    };
    let v2: u64 = {
        let a395 = v1.clone();
        length_bytes(a395)
    };
    Ok(f27(v1.clone(), f67(v2, v1, 0u64)?, v2))
}

pub fn f61(v0: u64) -> u64 {
    let a396 = v0;
    let a397 = 128u64;
    if nat_lt(a396, a397) {
        1u64
    } else {
        let a398 = v0;
        let a399 = 224u64;
        if nat_lt(a398, a399) {
            2u64
        } else {
            let a400 = v0;
            let a401 = 240u64;
            if nat_lt(a400, a401) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f62(v0: u64) -> bool {
    let a402 = v0;
    let a403 = 32u64;
    if nat_eq(a402, a403) {
        true
    } else {
        let a404 = 9u64;
        let a405 = v0;
        if nat_le(a404, a405) {
            let a406 = v0;
            let a407 = 13u64;
            nat_le(a406, a407)
        } else {
            false
        }
    }
}

pub fn f63(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f35(v0.clone(), v1)?;
    let v3: u64 = f35(v0.clone(), {
        let a408 = v1;
        let a409 = 1u64;
        nat_add(a408, a409)?
    })?;
    let v4: u64 = f35(v0, {
        let a410 = v1;
        let a411 = 2u64;
        nat_add(a410, a411)?
    })?;
    if f62(v2) {
        Ok(1u64)
    } else {
        let a412 = v2;
        let a413 = 194u64;
        if nat_eq(a412, a413) {
            let a414 = v3;
            let a415 = 133u64;
            if if nat_eq(a414, a415) {
                true
            } else {
                let a416 = v3;
                let a417 = 160u64;
                nat_eq(a416, a417)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            let a418 = v2;
            let a419 = 225u64;
            if nat_eq(a418, a419) {
                let a420 = v3;
                let a421 = 154u64;
                if if nat_eq(a420, a421) {
                    let a422 = v4;
                    let a423 = 128u64;
                    nat_eq(a422, a423)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                let a424 = v2;
                let a425 = 226u64;
                if nat_eq(a424, a425) {
                    let a426 = v3;
                    let a427 = 128u64;
                    if nat_eq(a426, a427) {
                        let a428 = 128u64;
                        let a429 = v4;
                        if if if nat_le(a428, a429) {
                            let a430 = v4;
                            let a431 = 138u64;
                            nat_le(a430, a431)
                        } else {
                            false
                        } {
                            true
                        } else {
                            let a432 = v4;
                            let a433 = 168u64;
                            if nat_eq(a432, a433) {
                                true
                            } else {
                                let a434 = v4;
                                let a435 = 169u64;
                                if nat_eq(a434, a435) {
                                    true
                                } else {
                                    let a436 = v4;
                                    let a437 = 175u64;
                                    nat_eq(a436, a437)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        let a438 = v3;
                        let a439 = 129u64;
                        if if nat_eq(a438, a439) {
                            let a440 = v4;
                            let a441 = 159u64;
                            nat_eq(a440, a441)
                        } else {
                            false
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    }
                } else {
                    let a442 = v2;
                    let a443 = 227u64;
                    if if nat_eq(a442, a443) {
                        let a444 = v3;
                        let a445 = 128u64;
                        if nat_eq(a444, a445) {
                            let a446 = v4;
                            let a447 = 128u64;
                            nat_eq(a446, a447)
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

pub fn f64(v0: Str, v1: u64, v2: Bytes) -> R<Str> {
    let v3: Bytes = {
        let a448 = v0.clone();
        utf8_encode(a448)
    };
    let m452 = {
        let a451 = f68({
            let a449 = v3.clone();
            length_bytes(a449)
        }, v3, 0u64, v1, v2, {
            let a450 = Str::lit("");
            utf8_encode(a450)
        })?;
        utf8_decode(a451)
    };
    match m452 {
        None => {
            Ok(v0)
        }
        Some(v4) => {
            Ok(v4)
        }
    }
}

pub fn f65(p468: List<Str>, p469: Adt78) -> R<Adt78> {
    let m467 = (p468, p469);
    {
        let mut m467 = m467;
        loop {
            let step = {
                let (v0, v1) = m467;
                let m453 = v0;
                match m453.uncons() {
                    None => {
                        Err::<(List<Str>, Adt78), R<Adt78>>(Ok(v1))
                    }
                    Some((v2, v3)) => {
                        let v4: Str = match v1.clone() {
                            Adt78::C0(h454, _, _) => {
                                h454
                            }
                        };
                        let v5: bool = match v1.clone() {
                            Adt78::C0(_, h455, _) => {
                                h455
                            }
                        };
                        let v6: bool = match v1 {
                            Adt78::C0(_, _, h456) => {
                                h456
                            }
                        };
                        let a457 = f69(v2.clone())?;
                        if bool_not(a457) {
                            let v7: bool = true;
                            let v8: bool = false;
                            Ok::<(List<Str>, Adt78), R<Adt78>>((v3, Adt78::C0(v4, v8, v7)))
                        } else {
                            let v14: Adt79 = if v6 {
                                let v9: Str = {
                                    let a458 = List::cons(v4, List::cons(f70(v2.clone())?, List::<Str>::nil()));
                                    let a459 = Str::lit("");
                                    join(a458, a459)
                                };
                                let v10: bool = false;
                                Adt79::C0(v9, v10)
                            } else {
                                let v13: Str = if if f71(v2.clone())? {
                                    let a460 = v5;
                                    bool_not(a460)
                                } else {
                                    false
                                } {
                                    let v11: Str = {
                                        let a461 = List::cons(v4, List::cons(f57(v2.clone())?, List::<Str>::nil()));
                                        let a462 = Str::lit("");
                                        join(a461, a462)
                                    };
                                    v11
                                } else {
                                    let v12: Str = {
                                        let a463 = List::cons(v4, List::cons(v2.clone(), List::<Str>::nil()));
                                        let a464 = Str::lit("");
                                        join(a463, a464)
                                    };
                                    v12
                                };
                                Adt79::C0(v13, v6)
                            };
                            let v15: Str = match v14.clone() {
                                Adt79::C0(h465, _) => {
                                    h465
                                }
                            };
                            let v16: bool = match v14 {
                                Adt79::C0(_, h466) => {
                                    h466
                                }
                            };
                            let v17: bool = if f72(v2.clone())? {
                                true
                            } else {
                                f66(v2)?
                            };
                            Ok::<(List<Str>, Adt78), R<Adt78>>((v3, Adt78::C0(v15, v17, v16)))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m467 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f66(v0: Str) -> R<bool> {
    let v1: u64 = f73(v0)?;
    let a470 = 48u64;
    let a471 = v1;
    if nat_le(a470, a471) {
        let a472 = v1;
        let a473 = 57u64;
        Ok(nat_le(a472, a473))
    } else {
        Ok(false)
    }
}

pub fn f67(p480: u64, v1: Bytes, p481: u64) -> R<u64> {
    let m479 = (p480, p481);
    {
        let mut m479 = m479;
        loop {
            let step = {
                let (v0, v2) = m479;
                let m474 = v0;
                if m474 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m474 - 1;
                    let v4: u64 = f63(v1.clone(), v2)?;
                    let a475 = v4;
                    let a476 = 0u64;
                    if nat_eq(a475, a476) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a477 = v2;
                            let a478 = v4;
                            nat_add(a477, a478)?
                        }))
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

pub fn f68(p504: u64, v1: Bytes, p505: u64, v3: u64, v4: Bytes, p506: Bytes) -> R<Bytes> {
    let m503 = (p504, (p505, p506));
    {
        let mut m503 = m503;
        loop {
            let step = {
                let (v0, (v2, v5)) = m503;
                let m482 = v0;
                if m482 == 0 {
                    Err::<(u64, (u64, Bytes)), R<Bytes>>(Ok(v5))
                } else {
                    let v6 = m482 - 1;
                    let m486 = {
                        let a483 = v1.clone();
                        let a484 = v2;
                        let a485 = 1u64;
                        slice_bytes(a483, a484, a485)
                    };
                    match m486 {
                        None => {
                            Err::<(u64, (u64, Bytes)), R<Bytes>>(Ok(v5))
                        }
                        Some(v7) => {
                            let v8: u64 = f35(v1.clone(), v2)?;
                            let v10: Bytes = {
                                let a487 = v3;
                                let a488 = v8;
                                if if nat_le(a487, a488) {
                                    let a491 = v8;
                                    let a492 = {
                                        let a489 = v3;
                                        let a490 = 26u64;
                                        nat_add(a489, a490)?
                                    };
                                    nat_lt(a491, a492)
                                } else {
                                    false
                                } {
                                    let m498 = {
                                        let a495 = v4.clone();
                                        let a496 = {
                                            let a493 = v8;
                                            let a494 = v3;
                                            nat_sub(a493, a494)
                                        };
                                        let a497 = 1u64;
                                        slice_bytes(a495, a496, a497)
                                    };
                                    match m498 {
                                        None => {
                                            v7
                                        }
                                        Some(v9) => {
                                            v9
                                        }
                                    }
                                } else {
                                    v7
                                }
                            };
                            Ok::<(u64, (u64, Bytes)), R<Bytes>>((v6, ({
                                let a499 = v2;
                                let a500 = 1u64;
                                nat_add(a499, a500)?
                            }, {
                                let a501 = v5;
                                let a502 = v10;
                                append_bytes(a501, a502)
                            })))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m503 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f69(v0: Str) -> R<bool> {
    if f74(v0.clone())? {
        Ok(true)
    } else {
        f66(v0)
    }
}

pub fn f70(v0: Str) -> R<Str> {
    f64(v0, 97u64, Bytes::lit(&[0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a]))
}

pub fn f71(v0: Str) -> R<bool> {
    let v1: u64 = f73(v0)?;
    let a507 = 65u64;
    let a508 = v1;
    if nat_le(a507, a508) {
        let a509 = v1;
        let a510 = 90u64;
        Ok(nat_le(a509, a510))
    } else {
        Ok(false)
    }
}

pub fn f72(v0: Str) -> R<bool> {
    let v1: u64 = f73(v0)?;
    let a511 = 97u64;
    let a512 = v1;
    if nat_le(a511, a512) {
        let a513 = v1;
        let a514 = 122u64;
        Ok(nat_le(a513, a514))
    } else {
        Ok(false)
    }
}

pub fn f73(v0: Str) -> R<u64> {
    f35({
        let a515 = v0;
        utf8_encode(a515)
    }, 0u64)
}

pub fn f74(v0: Str) -> R<bool> {
    if f71(v0.clone())? {
        Ok(true)
    } else {
        f72(v0)
    }
}

pub fn run(p0: Adt0, p1: u64, p2: Adt6, p3: Adt27) -> R<Option<(Str, List<(Str, Adt10)>)>> {
    f0(p0, p1, p2, p3)
}
