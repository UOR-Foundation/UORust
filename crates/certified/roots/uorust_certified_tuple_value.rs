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
    C0(u64, Str),
}

pub fn f0(v0: Adt0, v1: List<Str>) -> R<Str> {
    let v2: Option<Str> = None::<Str>;
    let m1 = v0;
    match m1 {
        Adt0::C0 => {
            let v3: List<Str> = f1(f2(v1, 0u64)?)?;
            let a6 = {
                let a4 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C0)?, List::<Str>::nil()));
                let a5 = List::cons(Str::lit(" {"), List::cons({
                    let a2 = v3;
                    let a3 = Str::lit(", ");
                    join(a2, a3)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a4, a5)
            };
            let a7 = Str::lit("");
            Ok(join(a6, a7))
        }
        Adt0::C1 => {
            let v4: List<Str> = f4(f5(v1, 0u64)?)?;
            let a12 = {
                let a10 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C1)?, List::<Str>::nil()));
                let a11 = List::cons(Str::lit(" {"), List::cons({
                    let a8 = v4;
                    let a9 = Str::lit(", ");
                    join(a8, a9)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a10, a11)
            };
            let a13 = Str::lit("");
            Ok(join(a12, a13))
        }
        Adt0::C2(v5) => {
            let v6: List<Str> = f6(f7(v1, 0u64)?)?;
            let a18 = {
                let a16 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C2(v5))?, List::<Str>::nil()));
                let a17 = List::cons(Str::lit(" {"), List::cons({
                    let a14 = v6;
                    let a15 = Str::lit(", ");
                    join(a14, a15)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a16, a17)
            };
            let a19 = Str::lit("");
            Ok(join(a18, a19))
        }
        Adt0::C3(v7) => {
            let v8: List<Str> = f8(f9(v1, 0u64)?)?;
            let a24 = {
                let a22 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C3(v7))?, List::<Str>::nil()));
                let a23 = List::cons(Str::lit(" {"), List::cons({
                    let a20 = v8;
                    let a21 = Str::lit(", ");
                    join(a20, a21)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a22, a23)
            };
            let a25 = Str::lit("");
            Ok(join(a24, a25))
        }
        Adt0::C4(v9) => {
            let v10: List<Str> = f10(f11(v1, 0u64)?)?;
            let a30 = {
                let a28 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C4(v9))?, List::<Str>::nil()));
                let a29 = List::cons(Str::lit(" {"), List::cons({
                    let a26 = v10;
                    let a27 = Str::lit(", ");
                    join(a26, a27)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a28, a29)
            };
            let a31 = Str::lit("");
            Ok(join(a30, a31))
        }
        Adt0::C5(v11) => {
            let v12: List<Str> = f12(f13(v1, 0u64)?)?;
            let a36 = {
                let a34 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C5(v11))?, List::<Str>::nil()));
                let a35 = List::cons(Str::lit(" {"), List::cons({
                    let a32 = v12;
                    let a33 = Str::lit(", ");
                    join(a32, a33)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a34, a35)
            };
            let a37 = Str::lit("");
            Ok(join(a36, a37))
        }
        Adt0::C6 => {
            let v13: List<Str> = f14(f15(v1, 0u64)?)?;
            let a42 = {
                let a40 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C6)?, List::<Str>::nil()));
                let a41 = List::cons(Str::lit(" {"), List::cons({
                    let a38 = v13;
                    let a39 = Str::lit(", ");
                    join(a38, a39)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a40, a41)
            };
            let a43 = Str::lit("");
            Ok(join(a42, a43))
        }
        Adt0::C7 => {
            let v14: List<Str> = f16(f17(v1, 0u64)?)?;
            let a48 = {
                let a46 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C7)?, List::<Str>::nil()));
                let a47 = List::cons(Str::lit(" {"), List::cons({
                    let a44 = v14;
                    let a45 = Str::lit(", ");
                    join(a44, a45)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a46, a47)
            };
            let a49 = Str::lit("");
            Ok(join(a48, a49))
        }
        Adt0::C8(v15) => {
            let v16: List<Str> = f18(f19(v1, 0u64)?)?;
            let a54 = {
                let a52 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C8(v15))?, List::<Str>::nil()));
                let a53 = List::cons(Str::lit(" {"), List::cons({
                    let a50 = v16;
                    let a51 = Str::lit(", ");
                    join(a50, a51)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a52, a53)
            };
            let a55 = Str::lit("");
            Ok(join(a54, a55))
        }
        Adt0::C9 => {
            let v17: List<Str> = f20(f21(v1, 0u64)?)?;
            let a60 = {
                let a58 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C9)?, List::<Str>::nil()));
                let a59 = List::cons(Str::lit(" {"), List::cons({
                    let a56 = v17;
                    let a57 = Str::lit(", ");
                    join(a56, a57)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a58, a59)
            };
            let a61 = Str::lit("");
            Ok(join(a60, a61))
        }
        Adt0::C10 => {
            let v18: List<Str> = f22(f23(v1, 0u64)?)?;
            let a66 = {
                let a64 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C10)?, List::<Str>::nil()));
                let a65 = List::cons(Str::lit(" {"), List::cons({
                    let a62 = v18;
                    let a63 = Str::lit(", ");
                    join(a62, a63)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a64, a65)
            };
            let a67 = Str::lit("");
            Ok(join(a66, a67))
        }
        Adt0::C11 => {
            let v19: List<Str> = f24(f25(v1, 0u64)?)?;
            let a72 = {
                let a70 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C11)?, List::<Str>::nil()));
                let a71 = List::cons(Str::lit(" {"), List::cons({
                    let a68 = v19;
                    let a69 = Str::lit(", ");
                    join(a68, a69)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a70, a71)
            };
            let a73 = Str::lit("");
            Ok(join(a72, a73))
        }
        Adt0::C12 => {
            let v20: List<Str> = f26(f27(v1, 0u64)?)?;
            let a78 = {
                let a76 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C12)?, List::<Str>::nil()));
                let a77 = List::cons(Str::lit(" {"), List::cons({
                    let a74 = v20;
                    let a75 = Str::lit(", ");
                    join(a74, a75)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a76, a77)
            };
            let a79 = Str::lit("");
            Ok(join(a78, a79))
        }
        Adt0::C13 => {
            let v21: List<Str> = f28(f29(v1, 0u64)?)?;
            let a84 = {
                let a82 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C13)?, List::<Str>::nil()));
                let a83 = List::cons(Str::lit(" {"), List::cons({
                    let a80 = v21;
                    let a81 = Str::lit(", ");
                    join(a80, a81)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a82, a83)
            };
            let a85 = Str::lit("");
            Ok(join(a84, a85))
        }
        Adt0::C14(v22) => {
            let v23: List<Str> = f30(f31(v1, 0u64)?)?;
            let a90 = {
                let a88 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C14(v22))?, List::<Str>::nil()));
                let a89 = List::cons(Str::lit(" {"), List::cons({
                    let a86 = v23;
                    let a87 = Str::lit(", ");
                    join(a86, a87)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a88, a89)
            };
            let a91 = Str::lit("");
            Ok(join(a90, a91))
        }
        Adt0::C15(r141) => {
            let v24 = (*r141).clone();
            let v25: List<Str> = f32(f33(v1, 0u64)?)?;
            let a96 = {
                let a94 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C15(std::rc::Rc::new(v24)))?, List::<Str>::nil()));
                let a95 = List::cons(Str::lit(" {"), List::cons({
                    let a92 = v25;
                    let a93 = Str::lit(", ");
                    join(a92, a93)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a94, a95)
            };
            let a97 = Str::lit("");
            Ok(join(a96, a97))
        }
        Adt0::C16(r142, r143) => {
            let v26 = (*r142).clone();
            let v27 = (*r143).clone();
            let v28: List<Str> = f34(f35(v1, 0u64)?)?;
            let a102 = {
                let a100 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C16(std::rc::Rc::new(v26), std::rc::Rc::new(v27)))?, List::<Str>::nil()));
                let a101 = List::cons(Str::lit(" {"), List::cons({
                    let a98 = v28;
                    let a99 = Str::lit(", ");
                    join(a98, a99)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a100, a101)
            };
            let a103 = Str::lit("");
            Ok(join(a102, a103))
        }
        Adt0::C17(r144) => {
            let v29 = (*r144).clone();
            let v30: List<Str> = f36(f37(v1, 0u64)?)?;
            let a108 = {
                let a106 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C17(std::rc::Rc::new(v29)))?, List::<Str>::nil()));
                let a107 = List::cons(Str::lit(" {"), List::cons({
                    let a104 = v30;
                    let a105 = Str::lit(", ");
                    join(a104, a105)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a106, a107)
            };
            let a109 = Str::lit("");
            Ok(join(a108, a109))
        }
        Adt0::C18(v31) => {
            let v32: List<Str> = f38(f39(v1, 0u64)?)?;
            let a114 = {
                let a112 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C18(v31))?, List::<Str>::nil()));
                let a113 = List::cons(Str::lit(" {"), List::cons({
                    let a110 = v32;
                    let a111 = Str::lit(", ");
                    join(a110, a111)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a112, a113)
            };
            let a115 = Str::lit("");
            Ok(join(a114, a115))
        }
        Adt0::C19(_) => {
            let m116 = f40(f41(v1), v2);
            match m116 {
                None => {
                    Ok(Str::lit("()"))
                }
                Some(v34) => {
                    Ok(v34)
                }
            }
        }
        Adt0::C20(r145, r146, v37) => {
            let v35 = (*r145).clone();
            let v36 = (*r146).clone();
            let v38: List<Str> = f42(f43(v1, 0u64)?)?;
            let a121 = {
                let a119 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C20(std::rc::Rc::new(v35), std::rc::Rc::new(v36), v37))?, List::<Str>::nil()));
                let a120 = List::cons(Str::lit(" {"), List::cons({
                    let a117 = v38;
                    let a118 = Str::lit(", ");
                    join(a117, a118)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a119, a120)
            };
            let a122 = Str::lit("");
            Ok(join(a121, a122))
        }
        Adt0::C21(r147, v40) => {
            let v39 = (*r147).clone();
            let v41: List<Str> = f44(f45(v1, 0u64)?)?;
            let a127 = {
                let a125 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C21(std::rc::Rc::new(v39), v40))?, List::<Str>::nil()));
                let a126 = List::cons(Str::lit(" {"), List::cons({
                    let a123 = v41;
                    let a124 = Str::lit(", ");
                    join(a123, a124)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a125, a126)
            };
            let a128 = Str::lit("");
            Ok(join(a127, a128))
        }
        Adt0::C22(v42, r148) => {
            let v43 = (*r148).clone();
            let v44: List<Str> = f46(f47(v1, 0u64)?)?;
            let a133 = {
                let a131 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C22(v42, std::rc::Rc::new(v43)))?, List::<Str>::nil()));
                let a132 = List::cons(Str::lit(" {"), List::cons({
                    let a129 = v44;
                    let a130 = Str::lit(", ");
                    join(a129, a130)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a131, a132)
            };
            let a134 = Str::lit("");
            Ok(join(a133, a134))
        }
        Adt0::C23(v45) => {
            let v46: List<Str> = f48(f49(v1, 0u64)?)?;
            let a139 = {
                let a137 = List::cons(Str::lit("(record "), List::cons(f3(Adt0::C23(v45))?, List::<Str>::nil()));
                let a138 = List::cons(Str::lit(" {"), List::cons({
                    let a135 = v46;
                    let a136 = Str::lit(", ");
                    join(a135, a136)
                }, List::cons(Str::lit("})"), List::<Str>::nil())));
                append_list(a137, a138)
            };
            let a140 = Str::lit("");
            Ok(join(a139, a140))
        }
    }
}

pub fn f1(v0: List<Adt2>) -> R<List<Str>> {
    let m149 = v0;
    match m149.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h150, _) => {
                    h150
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h151) => {
                    h151
                }
            };
            Ok(List::cons({
                let a154 = {
                    let a152 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a153 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a152, a153)
                };
                let a155 = Str::lit("");
                join(a154, a155)
            }, f1(v2)?))
        }
    }
}

pub fn f2(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m156 = v0;
    match m156.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f2(v3, {
                let a157 = v1;
                let a158 = 1u64;
                nat_add(a157, a158)?
            })?))
        }
    }
}

pub fn f3(v0: Adt0) -> R<Str> {
    let m159 = v0;
    match m159 {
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
            let a160 = List::cons(f51(), List::cons(Str::lit("::ParseIntError"), List::<Str>::nil()));
            let a161 = Str::lit("");
            Ok(join(a160, a161))
        }
        Adt0::C13 => {
            let a162 = List::cons(f51(), List::cons(Str::lit("::FilePath"), List::<Str>::nil()));
            let a163 = Str::lit("");
            Ok(join(a162, a163))
        }
        Adt0::C14(v6) => {
            Ok(v6)
        }
        Adt0::C15(r208) => {
            let v7 = (*r208).clone();
            let a166 = {
                let a164 = List::cons(Str::lit("(Option "), List::<Str>::nil());
                let a165 = List::cons(f3(v7)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a164, a165)
            };
            let a167 = Str::lit("");
            Ok(join(a166, a167))
        }
        Adt0::C16(r209, r210) => {
            let v8 = (*r209).clone();
            let v9 = (*r210).clone();
            let a170 = {
                let a168 = List::cons(Str::lit("(Result "), List::cons(f3(v8)?, List::<Str>::nil()));
                let a169 = List::cons(Str::lit(" "), List::cons(f3(v9)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a168, a169)
            };
            let a171 = Str::lit("");
            Ok(join(a170, a171))
        }
        Adt0::C17(r211) => {
            let v10 = (*r211).clone();
            let a174 = {
                let a172 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a173 = List::cons(f3(v10)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a172, a173)
            };
            let a175 = Str::lit("");
            Ok(join(a174, a175))
        }
        Adt0::C18(v11) => {
            let a178 = List::cons(Str::lit("Tuple"), List::cons({
                let a176 = f52(v11)?;
                let a177 = Str::lit("");
                join(a176, a177)
            }, List::<Str>::nil()));
            let a179 = Str::lit("");
            Ok(join(a178, a179))
        }
        Adt0::C19(v12) => {
            Ok(f53(f54(v12)?))
        }
        Adt0::C20(r212, r213, _) => {
            let v13 = (*r212).clone();
            let v14 = (*r213).clone();
            let a183 = {
                let a181 = {
                    let a180 = f55(v13.clone());
                    length_list(a180)
                };
                let a182 = 0u64;
                nat_eq(a181, a182)
            };
            if if bool_not(a183) {
                true
            } else {
                let a187 = {
                    let a185 = {
                        let a184 = f55(v14.clone());
                        length_list(a184)
                    };
                    let a186 = 0u64;
                    nat_eq(a185, a186)
                };
                bool_not(a187)
            } {
                let a190 = {
                    let a188 = List::cons(Str::lit("(List ("), List::cons(f3(v13)?, List::<Str>::nil()));
                    let a189 = List::cons(Str::lit(" * "), List::cons(f3(v14)?, List::cons(Str::lit("))"), List::<Str>::nil())));
                    append_list(a188, a189)
                };
                let a191 = Str::lit("");
                Ok(join(a190, a191))
            } else {
                let a194 = {
                    let a192 = List::cons(Str::lit("(List Tuple"), List::cons(f56(v13)?, List::<Str>::nil()));
                    let a193 = List::cons(f56(v14)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                    append_list(a192, a193)
                };
                let a195 = Str::lit("");
                Ok(join(a194, a195))
            }
        }
        Adt0::C21(r214, _) => {
            let v16 = (*r214).clone();
            let a198 = {
                let a196 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a197 = List::cons(f3(v16)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a196, a197)
            };
            let a199 = Str::lit("");
            Ok(join(a198, a199))
        }
        Adt0::C22(v18, r215) => {
            let v19 = (*r215).clone();
            let a204 = {
                let a202 = List::cons(Str::lit("(Fn ("), List::cons({
                    let a200 = f57(v18)?;
                    let a201 = Str::lit(" ");
                    join(a200, a201)
                }, List::<Str>::nil()));
                let a203 = List::cons(Str::lit(") "), List::cons(f3(v19)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a202, a203)
            };
            let a205 = Str::lit("");
            Ok(join(a204, a205))
        }
        Adt0::C23(v20) => {
            let a206 = List::cons(Str::lit("'"), List::cons(v20, List::<Str>::nil()));
            let a207 = Str::lit("");
            Ok(join(a206, a207))
        }
    }
}

pub fn f4(v0: List<Adt2>) -> R<List<Str>> {
    let m216 = v0;
    match m216.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h217, _) => {
                    h217
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h218) => {
                    h218
                }
            };
            Ok(List::cons({
                let a221 = {
                    let a219 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a220 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a219, a220)
                };
                let a222 = Str::lit("");
                join(a221, a222)
            }, f4(v2)?))
        }
    }
}

pub fn f5(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m223 = v0;
    match m223.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f5(v3, {
                let a224 = v1;
                let a225 = 1u64;
                nat_add(a224, a225)?
            })?))
        }
    }
}

pub fn f6(v0: List<Adt2>) -> R<List<Str>> {
    let m226 = v0;
    match m226.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h227, _) => {
                    h227
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h228) => {
                    h228
                }
            };
            Ok(List::cons({
                let a231 = {
                    let a229 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a230 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a229, a230)
                };
                let a232 = Str::lit("");
                join(a231, a232)
            }, f6(v2)?))
        }
    }
}

pub fn f7(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m233 = v0;
    match m233.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f7(v3, {
                let a234 = v1;
                let a235 = 1u64;
                nat_add(a234, a235)?
            })?))
        }
    }
}

pub fn f8(v0: List<Adt2>) -> R<List<Str>> {
    let m236 = v0;
    match m236.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h237, _) => {
                    h237
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h238) => {
                    h238
                }
            };
            Ok(List::cons({
                let a241 = {
                    let a239 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a240 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a239, a240)
                };
                let a242 = Str::lit("");
                join(a241, a242)
            }, f8(v2)?))
        }
    }
}

pub fn f9(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m243 = v0;
    match m243.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f9(v3, {
                let a244 = v1;
                let a245 = 1u64;
                nat_add(a244, a245)?
            })?))
        }
    }
}

pub fn f10(v0: List<Adt2>) -> R<List<Str>> {
    let m246 = v0;
    match m246.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h247, _) => {
                    h247
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h248) => {
                    h248
                }
            };
            Ok(List::cons({
                let a251 = {
                    let a249 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a250 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a249, a250)
                };
                let a252 = Str::lit("");
                join(a251, a252)
            }, f10(v2)?))
        }
    }
}

pub fn f11(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m253 = v0;
    match m253.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f11(v3, {
                let a254 = v1;
                let a255 = 1u64;
                nat_add(a254, a255)?
            })?))
        }
    }
}

pub fn f12(v0: List<Adt2>) -> R<List<Str>> {
    let m256 = v0;
    match m256.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h257, _) => {
                    h257
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h258) => {
                    h258
                }
            };
            Ok(List::cons({
                let a261 = {
                    let a259 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a260 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a259, a260)
                };
                let a262 = Str::lit("");
                join(a261, a262)
            }, f12(v2)?))
        }
    }
}

pub fn f13(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m263 = v0;
    match m263.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f13(v3, {
                let a264 = v1;
                let a265 = 1u64;
                nat_add(a264, a265)?
            })?))
        }
    }
}

pub fn f14(v0: List<Adt2>) -> R<List<Str>> {
    let m266 = v0;
    match m266.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h267, _) => {
                    h267
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h268) => {
                    h268
                }
            };
            Ok(List::cons({
                let a271 = {
                    let a269 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a270 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a269, a270)
                };
                let a272 = Str::lit("");
                join(a271, a272)
            }, f14(v2)?))
        }
    }
}

pub fn f15(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m273 = v0;
    match m273.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f15(v3, {
                let a274 = v1;
                let a275 = 1u64;
                nat_add(a274, a275)?
            })?))
        }
    }
}

pub fn f16(v0: List<Adt2>) -> R<List<Str>> {
    let m276 = v0;
    match m276.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h277, _) => {
                    h277
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h278) => {
                    h278
                }
            };
            Ok(List::cons({
                let a281 = {
                    let a279 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a280 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a279, a280)
                };
                let a282 = Str::lit("");
                join(a281, a282)
            }, f16(v2)?))
        }
    }
}

pub fn f17(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m283 = v0;
    match m283.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f17(v3, {
                let a284 = v1;
                let a285 = 1u64;
                nat_add(a284, a285)?
            })?))
        }
    }
}

pub fn f18(v0: List<Adt2>) -> R<List<Str>> {
    let m286 = v0;
    match m286.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h287, _) => {
                    h287
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h288) => {
                    h288
                }
            };
            Ok(List::cons({
                let a291 = {
                    let a289 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a290 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a289, a290)
                };
                let a292 = Str::lit("");
                join(a291, a292)
            }, f18(v2)?))
        }
    }
}

pub fn f19(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m293 = v0;
    match m293.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f19(v3, {
                let a294 = v1;
                let a295 = 1u64;
                nat_add(a294, a295)?
            })?))
        }
    }
}

pub fn f20(v0: List<Adt2>) -> R<List<Str>> {
    let m296 = v0;
    match m296.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h297, _) => {
                    h297
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h298) => {
                    h298
                }
            };
            Ok(List::cons({
                let a301 = {
                    let a299 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a300 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a299, a300)
                };
                let a302 = Str::lit("");
                join(a301, a302)
            }, f20(v2)?))
        }
    }
}

pub fn f21(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m303 = v0;
    match m303.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f21(v3, {
                let a304 = v1;
                let a305 = 1u64;
                nat_add(a304, a305)?
            })?))
        }
    }
}

pub fn f22(v0: List<Adt2>) -> R<List<Str>> {
    let m306 = v0;
    match m306.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h307, _) => {
                    h307
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h308) => {
                    h308
                }
            };
            Ok(List::cons({
                let a311 = {
                    let a309 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a310 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a309, a310)
                };
                let a312 = Str::lit("");
                join(a311, a312)
            }, f22(v2)?))
        }
    }
}

pub fn f23(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m313 = v0;
    match m313.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f23(v3, {
                let a314 = v1;
                let a315 = 1u64;
                nat_add(a314, a315)?
            })?))
        }
    }
}

pub fn f24(v0: List<Adt2>) -> R<List<Str>> {
    let m316 = v0;
    match m316.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h317, _) => {
                    h317
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h318) => {
                    h318
                }
            };
            Ok(List::cons({
                let a321 = {
                    let a319 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a320 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a319, a320)
                };
                let a322 = Str::lit("");
                join(a321, a322)
            }, f24(v2)?))
        }
    }
}

pub fn f25(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m323 = v0;
    match m323.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f25(v3, {
                let a324 = v1;
                let a325 = 1u64;
                nat_add(a324, a325)?
            })?))
        }
    }
}

pub fn f26(v0: List<Adt2>) -> R<List<Str>> {
    let m326 = v0;
    match m326.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h327, _) => {
                    h327
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h328) => {
                    h328
                }
            };
            Ok(List::cons({
                let a331 = {
                    let a329 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a330 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a329, a330)
                };
                let a332 = Str::lit("");
                join(a331, a332)
            }, f26(v2)?))
        }
    }
}

pub fn f27(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m333 = v0;
    match m333.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f27(v3, {
                let a334 = v1;
                let a335 = 1u64;
                nat_add(a334, a335)?
            })?))
        }
    }
}

pub fn f28(v0: List<Adt2>) -> R<List<Str>> {
    let m336 = v0;
    match m336.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h337, _) => {
                    h337
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h338) => {
                    h338
                }
            };
            Ok(List::cons({
                let a341 = {
                    let a339 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a340 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a339, a340)
                };
                let a342 = Str::lit("");
                join(a341, a342)
            }, f28(v2)?))
        }
    }
}

pub fn f29(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m343 = v0;
    match m343.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f29(v3, {
                let a344 = v1;
                let a345 = 1u64;
                nat_add(a344, a345)?
            })?))
        }
    }
}

pub fn f30(v0: List<Adt2>) -> R<List<Str>> {
    let m346 = v0;
    match m346.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h347, _) => {
                    h347
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h348) => {
                    h348
                }
            };
            Ok(List::cons({
                let a351 = {
                    let a349 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a350 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a349, a350)
                };
                let a352 = Str::lit("");
                join(a351, a352)
            }, f30(v2)?))
        }
    }
}

pub fn f31(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m353 = v0;
    match m353.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f31(v3, {
                let a354 = v1;
                let a355 = 1u64;
                nat_add(a354, a355)?
            })?))
        }
    }
}

pub fn f32(v0: List<Adt2>) -> R<List<Str>> {
    let m356 = v0;
    match m356.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h357, _) => {
                    h357
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h358) => {
                    h358
                }
            };
            Ok(List::cons({
                let a361 = {
                    let a359 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a360 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a359, a360)
                };
                let a362 = Str::lit("");
                join(a361, a362)
            }, f32(v2)?))
        }
    }
}

pub fn f33(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m363 = v0;
    match m363.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f33(v3, {
                let a364 = v1;
                let a365 = 1u64;
                nat_add(a364, a365)?
            })?))
        }
    }
}

pub fn f34(v0: List<Adt2>) -> R<List<Str>> {
    let m366 = v0;
    match m366.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h367, _) => {
                    h367
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h368) => {
                    h368
                }
            };
            Ok(List::cons({
                let a371 = {
                    let a369 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a370 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a369, a370)
                };
                let a372 = Str::lit("");
                join(a371, a372)
            }, f34(v2)?))
        }
    }
}

pub fn f35(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m373 = v0;
    match m373.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f35(v3, {
                let a374 = v1;
                let a375 = 1u64;
                nat_add(a374, a375)?
            })?))
        }
    }
}

pub fn f36(v0: List<Adt2>) -> R<List<Str>> {
    let m376 = v0;
    match m376.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h377, _) => {
                    h377
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h378) => {
                    h378
                }
            };
            Ok(List::cons({
                let a381 = {
                    let a379 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a380 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a379, a380)
                };
                let a382 = Str::lit("");
                join(a381, a382)
            }, f36(v2)?))
        }
    }
}

pub fn f37(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m383 = v0;
    match m383.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f37(v3, {
                let a384 = v1;
                let a385 = 1u64;
                nat_add(a384, a385)?
            })?))
        }
    }
}

pub fn f38(v0: List<Adt2>) -> R<List<Str>> {
    let m386 = v0;
    match m386.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h387, _) => {
                    h387
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h388) => {
                    h388
                }
            };
            Ok(List::cons({
                let a391 = {
                    let a389 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a390 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a389, a390)
                };
                let a392 = Str::lit("");
                join(a391, a392)
            }, f38(v2)?))
        }
    }
}

pub fn f39(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m393 = v0;
    match m393.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f39(v3, {
                let a394 = v1;
                let a395 = 1u64;
                nat_add(a394, a395)?
            })?))
        }
    }
}

pub fn f40(p398: List<Str>, p399: Option<Str>) -> Option<Str> {
    let m397 = (p398, p399);
    {
        let mut m397 = m397;
        loop {
            let step = {
                let (v0, v1) = m397;
                let m396 = v0;
                match m396.uncons() {
                    None => {
                        Err::<(List<Str>, Option<Str>), Option<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, Option<Str>), Option<Str>>((v3, Some(f58(v2, v1))))
                    }
                }
            };
            match step {
                Ok(next) => { m397 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f41(v0: List<Str>) -> List<Str> {
    let m400 = v0;
    match m400.uncons() {
        None => {
            List::<Str>::nil()
        }
        Some((v1, v2)) => {
            let a401 = f41(v2);
            let a402 = List::cons(v1, List::<Str>::nil());
            append_list(a401, a402)
        }
    }
}

pub fn f42(v0: List<Adt2>) -> R<List<Str>> {
    let m403 = v0;
    match m403.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h404, _) => {
                    h404
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h405) => {
                    h405
                }
            };
            Ok(List::cons({
                let a408 = {
                    let a406 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a407 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a406, a407)
                };
                let a409 = Str::lit("");
                join(a408, a409)
            }, f42(v2)?))
        }
    }
}

pub fn f43(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m410 = v0;
    match m410.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f43(v3, {
                let a411 = v1;
                let a412 = 1u64;
                nat_add(a411, a412)?
            })?))
        }
    }
}

pub fn f44(v0: List<Adt2>) -> R<List<Str>> {
    let m413 = v0;
    match m413.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h414, _) => {
                    h414
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h415) => {
                    h415
                }
            };
            Ok(List::cons({
                let a418 = {
                    let a416 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a417 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a416, a417)
                };
                let a419 = Str::lit("");
                join(a418, a419)
            }, f44(v2)?))
        }
    }
}

pub fn f45(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m420 = v0;
    match m420.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f45(v3, {
                let a421 = v1;
                let a422 = 1u64;
                nat_add(a421, a422)?
            })?))
        }
    }
}

pub fn f46(v0: List<Adt2>) -> R<List<Str>> {
    let m423 = v0;
    match m423.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h424, _) => {
                    h424
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h425) => {
                    h425
                }
            };
            Ok(List::cons({
                let a428 = {
                    let a426 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a427 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a426, a427)
                };
                let a429 = Str::lit("");
                join(a428, a429)
            }, f46(v2)?))
        }
    }
}

pub fn f47(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m430 = v0;
    match m430.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f47(v3, {
                let a431 = v1;
                let a432 = 1u64;
                nat_add(a431, a432)?
            })?))
        }
    }
}

pub fn f48(v0: List<Adt2>) -> R<List<Str>> {
    let m433 = v0;
    match m433.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            let v3: u64 = match v1.clone() {
                Adt2::C0(h434, _) => {
                    h434
                }
            };
            let v4: Str = match v1 {
                Adt2::C0(_, h435) => {
                    h435
                }
            };
            Ok(List::cons({
                let a438 = {
                    let a436 = List::cons(Str::lit("item"), List::cons(f50(v3)?, List::<Str>::nil()));
                    let a437 = List::cons(Str::lit(" := "), List::cons(v4, List::<Str>::nil()));
                    append_list(a436, a437)
                };
                let a439 = Str::lit("");
                join(a438, a439)
            }, f48(v2)?))
        }
    }
}

pub fn f49(v0: List<Str>, v1: u64) -> R<List<Adt2>> {
    let m440 = v0;
    match m440.uncons() {
        None => {
            Ok(List::<Adt2>::nil())
        }
        Some((v2, v3)) => {
            Ok(List::cons(Adt2::C0(v1, v2), f49(v3, {
                let a441 = v1;
                let a442 = 1u64;
                nat_add(a441, a442)?
            })?))
        }
    }
}

pub fn f50(v0: u64) -> R<Str> {
    Ok(f59({
        let a443 = v0;
        let a444 = 1u64;
        nat_add(a443, a444)?
    }, v0))
}

pub fn f51() -> Str {
    Str::lit("Prelude")
}

pub fn f52(v0: List<Adt0>) -> R<List<Str>> {
    let m445 = v0;
    match m445.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f56(v1)?, f52(v2)?))
        }
    }
}

pub fn f53(v0: List<Str>) -> Str {
    let m446 = v0;
    match m446.uncons() {
        None => {
            Str::lit("Unit")
        }
        Some((v1, v2)) => {
            let m447 = v2.clone();
            match m447.uncons() {
                None => {
                    v1
                }
                Some((_, _)) => {
                    let a450 = {
                        let a448 = List::cons(Str::lit("("), List::cons(v1, List::<Str>::nil()));
                        let a449 = List::cons(Str::lit(" * "), List::cons(f53(v2), List::cons(Str::lit(")"), List::<Str>::nil())));
                        append_list(a448, a449)
                    };
                    let a451 = Str::lit("");
                    join(a450, a451)
                }
            }
        }
    }
}

pub fn f54(v0: List<Adt0>) -> R<List<Str>> {
    let m452 = v0;
    match m452.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f3(v1)?, f54(v2)?))
        }
    }
}

pub fn f55(v0: Adt0) -> List<Str> {
    let m453 = v0;
    match m453 {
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
        Adt0::C15(r454) => {
            let v7 = (*r454).clone();
            f55(v7)
        }
        Adt0::C16(r455, r456) => {
            let v8 = (*r455).clone();
            let v9 = (*r456).clone();
            let v10: List<Str> = f55(v8);
            let v11: List<Str> = f60(f55(v9), v10);
            v11
        }
        Adt0::C17(r457) => {
            let v12 = (*r457).clone();
            f55(v12)
        }
        Adt0::C18(v13) => {
            let v14: List<Str> = List::<Str>::nil();
            let v15: List<Str> = f61(v13, v14);
            v15
        }
        Adt0::C19(v16) => {
            let v17: List<Str> = List::<Str>::nil();
            let v18: List<Str> = f62(v16, v17);
            v18
        }
        Adt0::C20(r458, r459, _) => {
            let v19 = (*r458).clone();
            let v20 = (*r459).clone();
            let v22: List<Str> = f55(v19);
            let v23: List<Str> = f63(f55(v20), v22);
            v23
        }
        Adt0::C21(r460, _) => {
            let v24 = (*r460).clone();
            f55(v24)
        }
        Adt0::C22(v26, r461) => {
            let v27 = (*r461).clone();
            let v28: List<Str> = f55(v27);
            let v29: List<Str> = f64(v26, v28);
            v29
        }
        Adt0::C23(v30) => {
            f65(List::cons(v30, List::<Str>::nil()), List::<Str>::nil())
        }
    }
}

pub fn f56(v0: Adt0) -> R<Str> {
    let m462 = v0;
    match m462 {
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
            Ok(f66())
        }
        Adt0::C6 => {
            Ok(f66())
        }
        Adt0::C7 => {
            let a465 = {
                let a463 = List::cons(Str::lit("Pair"), List::<Str>::nil());
                let a464 = List::cons(f66(), List::cons(f66(), List::<Str>::nil()));
                append_list(a463, a464)
            };
            let a466 = Str::lit("");
            Ok(join(a465, a466))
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
            if f67(v6.clone(), Str::lit("::"))? {
                let a467 = List::cons(Str::lit("__Qualified"), List::cons(f68(f69(v6)?), List::<Str>::nil()));
                let a468 = Str::lit("");
                Ok(join(a467, a468))
            } else {
                Ok(v6)
            }
        }
        Adt0::C15(r509) => {
            let v7 = (*r509).clone();
            let a469 = List::cons(Str::lit("Option"), List::cons(f56(v7)?, List::<Str>::nil()));
            let a470 = Str::lit("");
            Ok(join(a469, a470))
        }
        Adt0::C16(r510, r511) => {
            let v8 = (*r510).clone();
            let v9 = (*r511).clone();
            let a473 = {
                let a471 = List::cons(Str::lit("Result"), List::<Str>::nil());
                let a472 = List::cons(f56(v8)?, List::cons(f56(v9)?, List::<Str>::nil()));
                append_list(a471, a472)
            };
            let a474 = Str::lit("");
            Ok(join(a473, a474))
        }
        Adt0::C17(r512) => {
            let v10 = (*r512).clone();
            let a475 = List::cons(Str::lit("List"), List::cons(f56(v10)?, List::<Str>::nil()));
            let a476 = Str::lit("");
            Ok(join(a475, a476))
        }
        Adt0::C18(v11) => {
            let a479 = List::cons(Str::lit("Tuple"), List::cons({
                let a477 = f70(v11)?;
                let a478 = Str::lit("");
                join(a477, a478)
            }, List::<Str>::nil()));
            let a480 = Str::lit("");
            Ok(join(a479, a480))
        }
        Adt0::C19(v12) => {
            let a483 = List::cons(Str::lit("Pair"), List::cons({
                let a481 = f71(v12)?;
                let a482 = Str::lit("");
                join(a481, a482)
            }, List::<Str>::nil()));
            let a484 = Str::lit("");
            Ok(join(a483, a484))
        }
        Adt0::C20(r513, r514, _) => {
            let v13 = (*r513).clone();
            let v14 = (*r514).clone();
            let a488 = {
                let a486 = {
                    let a485 = f55(v13.clone());
                    length_list(a485)
                };
                let a487 = 0u64;
                nat_eq(a486, a487)
            };
            if if bool_not(a488) {
                true
            } else {
                let a492 = {
                    let a490 = {
                        let a489 = f55(v14.clone());
                        length_list(a489)
                    };
                    let a491 = 0u64;
                    nat_eq(a490, a491)
                };
                bool_not(a492)
            } {
                let a495 = {
                    let a493 = List::cons(Str::lit("ListPair"), List::<Str>::nil());
                    let a494 = List::cons(f56(v13)?, List::cons(f56(v14)?, List::<Str>::nil()));
                    append_list(a493, a494)
                };
                let a496 = Str::lit("");
                Ok(join(a495, a496))
            } else {
                let a499 = {
                    let a497 = List::cons(Str::lit("ListTuple"), List::<Str>::nil());
                    let a498 = List::cons(f56(v13)?, List::cons(f56(v14)?, List::<Str>::nil()));
                    append_list(a497, a498)
                };
                let a500 = Str::lit("");
                Ok(join(a499, a500))
            }
        }
        Adt0::C21(r515, _) => {
            let v16 = (*r515).clone();
            let a501 = List::cons(Str::lit("List"), List::cons(f56(v16)?, List::<Str>::nil()));
            let a502 = Str::lit("");
            Ok(join(a501, a502))
        }
        Adt0::C22(v18, r516) => {
            let v19 = (*r516).clone();
            let a507 = {
                let a505 = List::cons(Str::lit("Fn"), List::cons({
                    let a503 = f72(v18)?;
                    let a504 = Str::lit("");
                    join(a503, a504)
                }, List::<Str>::nil()));
                let a506 = List::cons(Str::lit("To"), List::cons(f56(v19)?, List::<Str>::nil()));
                append_list(a505, a506)
            };
            let a508 = Str::lit("");
            Ok(join(a507, a508))
        }
        Adt0::C23(v20) => {
            Ok(v20)
        }
    }
}

pub fn f57(v0: List<Adt0>) -> R<List<Str>> {
    let m517 = v0;
    match m517.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f3(v1)?, f57(v2)?))
        }
    }
}

pub fn f58(v0: Str, v1: Option<Str>) -> Str {
    let m518 = v1;
    match m518 {
        None => {
            v0
        }
        Some(v2) => {
            let a521 = {
                let a519 = List::cons(Str::lit("("), List::cons(v0, List::<Str>::nil()));
                let a520 = List::cons(Str::lit(", "), List::cons(v2, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a519, a520)
            };
            let a522 = Str::lit("");
            join(a521, a522)
        }
    }
}

pub fn f59(v0: u64, v1: u64) -> Str {
    let m523 = v0;
    if m523 == 0 {
        Str::lit("")
    } else {
        let v2 = m523 - 1;
        let a524 = v1;
        let a525 = 10u64;
        if nat_lt(a524, a525) {
            f73(v1)
        } else {
            let a532 = List::cons(f59(v2, {
                let a526 = v1;
                let a527 = 10u64;
                let a528 = 0u64;
                nat_quot(a526, a527, a528)
            }), List::cons(f73({
                let a529 = v1;
                let a530 = 10u64;
                let a531 = 0u64;
                nat_rem(a529, a530, a531)
            }), List::<Str>::nil()));
            let a533 = Str::lit("");
            join(a532, a533)
        }
    }
}

pub fn f60(p536: List<Str>, p537: List<Str>) -> List<Str> {
    let m535 = (p536, p537);
    {
        let mut m535 = m535;
        loop {
            let step = {
                let (v0, v1) = m535;
                let m534 = v0;
                match m534.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f74(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m535 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f61(p540: List<Adt0>, p541: List<Str>) -> List<Str> {
    let m539 = (p540, p541);
    {
        let mut m539 = m539;
        loop {
            let step = {
                let (v0, v1) = m539;
                let m538 = v0;
                match m538.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f75(f55(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m539 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f62(p544: List<Adt0>, p545: List<Str>) -> List<Str> {
    let m543 = (p544, p545);
    {
        let mut m543 = m543;
        loop {
            let step = {
                let (v0, v1) = m543;
                let m542 = v0;
                match m542.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f76(f55(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m543 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f63(p548: List<Str>, p549: List<Str>) -> List<Str> {
    let m547 = (p548, p549);
    {
        let mut m547 = m547;
        loop {
            let step = {
                let (v0, v1) = m547;
                let m546 = v0;
                match m546.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f77(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m547 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f64(p552: List<Adt0>, p553: List<Str>) -> List<Str> {
    let m551 = (p552, p553);
    {
        let mut m551 = m551;
        loop {
            let step = {
                let (v0, v1) = m551;
                let m550 = v0;
                match m550.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f78(f55(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m551 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f65(p556: List<Str>, p557: List<Str>) -> List<Str> {
    let m555 = (p556, p557);
    {
        let mut m555 = m555;
        loop {
            let step = {
                let (v0, v1) = m555;
                let m554 = v0;
                match m554.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f79(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m555 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f66() -> Str {
    Str::lit("LexLeanInt")
}

pub fn f67(v0: Str, v1: Str) -> R<bool> {
    let m558 = f80(v0, v1)?;
    match m558 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f68(v0: List<u64>) -> Str {
    let m560 = {
        let a559 = f81(v0);
        utf8_decode(a559)
    };
    match m560 {
        None => {
            Str::lit("")
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f69(v0: Str) -> R<List<u64>> {
    let v1: Bytes = {
        let a561 = v0;
        utf8_encode(a561)
    };
    f82({
        let a562 = v1.clone();
        length_bytes(a562)
    }, v1, 0u64)
}

pub fn f70(v0: List<Adt0>) -> R<List<Str>> {
    let m563 = v0;
    match m563.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f56(v1)?, f70(v2)?))
        }
    }
}

pub fn f71(v0: List<Adt0>) -> R<List<Str>> {
    let m564 = v0;
    match m564.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f56(v1)?, f71(v2)?))
        }
    }
}

pub fn f72(v0: List<Adt0>) -> R<List<Str>> {
    let m565 = v0;
    match m565.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f56(v1)?, f72(v2)?))
        }
    }
}

pub fn f73(v0: u64) -> Str {
    let a566 = v0;
    let a567 = 0u64;
    if nat_eq(a566, a567) {
        Str::lit("0")
    } else {
        let a568 = v0;
        let a569 = 1u64;
        if nat_eq(a568, a569) {
            Str::lit("1")
        } else {
            let a570 = v0;
            let a571 = 2u64;
            if nat_eq(a570, a571) {
                Str::lit("2")
            } else {
                let a572 = v0;
                let a573 = 3u64;
                if nat_eq(a572, a573) {
                    Str::lit("3")
                } else {
                    let a574 = v0;
                    let a575 = 4u64;
                    if nat_eq(a574, a575) {
                        Str::lit("4")
                    } else {
                        let a576 = v0;
                        let a577 = 5u64;
                        if nat_eq(a576, a577) {
                            Str::lit("5")
                        } else {
                            let a578 = v0;
                            let a579 = 6u64;
                            if nat_eq(a578, a579) {
                                Str::lit("6")
                            } else {
                                let a580 = v0;
                                let a581 = 7u64;
                                if nat_eq(a580, a581) {
                                    Str::lit("7")
                                } else {
                                    let a582 = v0;
                                    let a583 = 8u64;
                                    if nat_eq(a582, a583) {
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

pub fn f74(v0: List<Str>, v1: Str) -> List<Str> {
    let m584 = v0;
    match m584.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a585 = v1.clone();
            let a586 = v2.clone();
            if equal(a585, a586) {
                List::cons(v2, v3)
            } else {
                let m589 = {
                    let a587 = v1.clone();
                    let a588 = v2.clone();
                    compare(a587, a588)
                };
                if match m589 {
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
                    List::cons(v2, f74(v3, v1))
                }
            }
        }
    }
}

pub fn f75(p592: List<Str>, p593: List<Str>) -> List<Str> {
    let m591 = (p592, p593);
    {
        let mut m591 = m591;
        loop {
            let step = {
                let (v0, v1) = m591;
                let m590 = v0;
                match m590.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f83(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m591 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f76(p596: List<Str>, p597: List<Str>) -> List<Str> {
    let m595 = (p596, p597);
    {
        let mut m595 = m595;
        loop {
            let step = {
                let (v0, v1) = m595;
                let m594 = v0;
                match m594.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f84(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m595 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f77(v0: List<Str>, v1: Str) -> List<Str> {
    let m598 = v0;
    match m598.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a599 = v1.clone();
            let a600 = v2.clone();
            if equal(a599, a600) {
                List::cons(v2, v3)
            } else {
                let m603 = {
                    let a601 = v1.clone();
                    let a602 = v2.clone();
                    compare(a601, a602)
                };
                if match m603 {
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
                    List::cons(v2, f77(v3, v1))
                }
            }
        }
    }
}

pub fn f78(p606: List<Str>, p607: List<Str>) -> List<Str> {
    let m605 = (p606, p607);
    {
        let mut m605 = m605;
        loop {
            let step = {
                let (v0, v1) = m605;
                let m604 = v0;
                match m604.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f85(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m605 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f79(v0: List<Str>, v1: Str) -> List<Str> {
    let m608 = v0;
    match m608.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a609 = v1.clone();
            let a610 = v2.clone();
            if equal(a609, a610) {
                List::cons(v2, v3)
            } else {
                let m613 = {
                    let a611 = v1.clone();
                    let a612 = v2.clone();
                    compare(a611, a612)
                };
                if match m613 {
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
                    List::cons(v2, f79(v3, v1))
                }
            }
        }
    }
}

pub fn f80(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a614 = v0;
        utf8_encode(a614)
    };
    f86({
        let a616 = {
            let a615 = v2.clone();
            length_bytes(a615)
        };
        let a617 = 1u64;
        nat_add(a616, a617)?
    }, v2, {
        let a618 = v1;
        utf8_encode(a618)
    }, 0u64)
}

pub fn f81(v0: List<u64>) -> Bytes {
    let m619 = v0;
    match m619.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, v2)) => {
            let a628 = {
                let a626 = f87({
                    let a620 = v1;
                    let a621 = 16u64;
                    let a622 = 0u64;
                    nat_quot(a620, a621, a622)
                });
                let a627 = f87({
                    let a623 = v1;
                    let a624 = 16u64;
                    let a625 = 0u64;
                    nat_rem(a623, a624, a625)
                });
                append_bytes(a626, a627)
            };
            let a629 = f81(v2);
            append_bytes(a628, a629)
        }
    }
}

pub fn f82(v0: u64, v1: Bytes, v2: u64) -> R<List<u64>> {
    let m630 = v0;
    if m630 == 0 {
        Ok(List::<u64>::nil())
    } else {
        let v3 = m630 - 1;
        let m633 = {
            let a631 = v1.clone();
            let a632 = v2;
            index_bytes(a631, a632)
        };
        match m633 {
            None => {
                Ok(List::<u64>::nil())
            }
            Some(v4) => {
                Ok(List::cons({
                    let v5: u8 = v4;
                    let a678 = {
                        let a654 = {
                            let a642 = {
                                let a636 = {
                                    let a634 = v5;
                                    let a635 = 128u8;
                                    fixed_u8::bit_and(a634, a635)
                                };
                                let a637 = 128u8;
                                if equal(a636, a637) {
                                    128u64
                                } else {
                                    0u64
                                }
                            };
                            let a643 = {
                                let a640 = {
                                    let a638 = v5;
                                    let a639 = 64u8;
                                    fixed_u8::bit_and(a638, a639)
                                };
                                let a641 = 64u8;
                                if equal(a640, a641) {
                                    64u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a642, a643)?
                        };
                        let a655 = {
                            let a652 = {
                                let a646 = {
                                    let a644 = v5;
                                    let a645 = 32u8;
                                    fixed_u8::bit_and(a644, a645)
                                };
                                let a647 = 32u8;
                                if equal(a646, a647) {
                                    32u64
                                } else {
                                    0u64
                                }
                            };
                            let a653 = {
                                let a650 = {
                                    let a648 = v5;
                                    let a649 = 16u8;
                                    fixed_u8::bit_and(a648, a649)
                                };
                                let a651 = 16u8;
                                if equal(a650, a651) {
                                    16u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a652, a653)?
                        };
                        nat_add(a654, a655)?
                    };
                    let a679 = {
                        let a676 = {
                            let a664 = {
                                let a658 = {
                                    let a656 = v5;
                                    let a657 = 8u8;
                                    fixed_u8::bit_and(a656, a657)
                                };
                                let a659 = 8u8;
                                if equal(a658, a659) {
                                    8u64
                                } else {
                                    0u64
                                }
                            };
                            let a665 = {
                                let a662 = {
                                    let a660 = v5;
                                    let a661 = 4u8;
                                    fixed_u8::bit_and(a660, a661)
                                };
                                let a663 = 4u8;
                                if equal(a662, a663) {
                                    4u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a664, a665)?
                        };
                        let a677 = {
                            let a674 = {
                                let a668 = {
                                    let a666 = v5;
                                    let a667 = 2u8;
                                    fixed_u8::bit_and(a666, a667)
                                };
                                let a669 = 2u8;
                                if equal(a668, a669) {
                                    2u64
                                } else {
                                    0u64
                                }
                            };
                            let a675 = {
                                let a672 = {
                                    let a670 = v5;
                                    let a671 = 1u8;
                                    fixed_u8::bit_and(a670, a671)
                                };
                                let a673 = 1u8;
                                if equal(a672, a673) {
                                    1u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a674, a675)?
                        };
                        nat_add(a676, a677)?
                    };
                    nat_add(a678, a679)?
                }, f82(v3, v1, {
                    let a680 = v2;
                    let a681 = 1u64;
                    nat_add(a680, a681)?
                })?))
            }
        }
    }
}

pub fn f83(v0: List<Str>, v1: Str) -> List<Str> {
    let m682 = v0;
    match m682.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a683 = v1.clone();
            let a684 = v2.clone();
            if equal(a683, a684) {
                List::cons(v2, v3)
            } else {
                let m687 = {
                    let a685 = v1.clone();
                    let a686 = v2.clone();
                    compare(a685, a686)
                };
                if match m687 {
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
                    List::cons(v2, f83(v3, v1))
                }
            }
        }
    }
}

pub fn f84(v0: List<Str>, v1: Str) -> List<Str> {
    let m688 = v0;
    match m688.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a689 = v1.clone();
            let a690 = v2.clone();
            if equal(a689, a690) {
                List::cons(v2, v3)
            } else {
                let m693 = {
                    let a691 = v1.clone();
                    let a692 = v2.clone();
                    compare(a691, a692)
                };
                if match m693 {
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
                    List::cons(v2, f84(v3, v1))
                }
            }
        }
    }
}

pub fn f85(v0: List<Str>, v1: Str) -> List<Str> {
    let m694 = v0;
    match m694.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a695 = v1.clone();
            let a696 = v2.clone();
            if equal(a695, a696) {
                List::cons(v2, v3)
            } else {
                let m699 = {
                    let a697 = v1.clone();
                    let a698 = v2.clone();
                    compare(a697, a698)
                };
                if match m699 {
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
                    List::cons(v2, f85(v3, v1))
                }
            }
        }
    }
}

pub fn f86(p710: u64, v1: Bytes, v2: Bytes, p711: u64) -> R<Option<u64>> {
    let m709 = (p710, p711);
    {
        let mut m709 = m709;
        loop {
            let step = {
                let (v0, v3) = m709;
                let m700 = v0;
                if m700 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m700 - 1;
                    let a705 = {
                        let a701 = v1.clone();
                        length_bytes(a701)
                    };
                    let a706 = {
                        let a703 = v3;
                        let a704 = {
                            let a702 = v2.clone();
                            length_bytes(a702)
                        };
                        nat_add(a703, a704)?
                    };
                    if nat_lt(a705, a706) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f88(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a707 = v3;
                                let a708 = 1u64;
                                nat_add(a707, a708)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m709 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f87(v0: u64) -> Bytes {
    let m715 = {
        let a712 = Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]);
        let a713 = v0;
        let a714 = 1u64;
        slice_bytes(a712, a713, a714)
    };
    match m715 {
        None => {
            Bytes::lit(&[])
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f88(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m720 = {
        let a717 = v0;
        let a718 = v1;
        let a719 = {
            let a716 = v2.clone();
            length_bytes(a716)
        };
        slice_bytes(a717, a718, a719)
    };
    match m720 {
        None => {
            false
        }
        Some(v3) => {
            let a721 = v3;
            let a722 = v2;
            equal(a721, a722)
        }
    }
}

pub fn run(p0: Adt0, p1: List<Str>) -> R<Str> {
    f0(p0, p1)
}
