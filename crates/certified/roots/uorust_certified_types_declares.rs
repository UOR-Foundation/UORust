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
    C0(List<Adt1>, List<Adt2>, List<Adt5>, List<Adt5>, List<Adt6>, List<List<Str>>, List<Adt1>, List<Adt1>, bool, List<Adt7>, List<Adt8>, List<Adt9>, List<Adt11>, List<Str>, List<Adt5>, bool, List<Adt5>, bool, List<Adt12>, List<Adt12>, List<Adt12>, List<Adt13>),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt2 {
    C0(Str, List<(Str, Adt3)>),
}

#[derive(Clone)]
pub enum Adt3 {
    C0,
    C1,
    C2(Option<u64>),
    C3(u64),
    C4(Adt4),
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
    C15(std::rc::Rc<Adt3>),
    C16(std::rc::Rc<Adt3>, std::rc::Rc<Adt3>),
    C17(std::rc::Rc<Adt3>),
    C18(List<Adt3>),
    C19(List<Adt3>),
    C20(std::rc::Rc<Adt3>, std::rc::Rc<Adt3>, bool),
    C21(std::rc::Rc<Adt3>, bool),
    C22(List<Adt3>, std::rc::Rc<Adt3>),
    C23(Str),
}

#[derive(Clone)]
pub enum Adt4 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(Str, Str),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(Str, List<(Str, List<(Option<Str>, Adt3)>)>),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(Str, Adt4),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(Str, Adt5),
}

#[derive(Clone)]
pub enum Adt9 {
    C0(Str, List<Adt10>),
}

#[derive(Clone)]
pub enum Adt10 {
    C0(u64, Str),
}

#[derive(Clone)]
pub enum Adt11 {
    C0(Str, List<i64>),
}

#[derive(Clone)]
pub enum Adt12 {
    C0(Str, Adt3),
}

#[derive(Clone)]
pub enum Adt13 {
    C0(Adt14, Str),
}

#[derive(Clone)]
pub enum Adt14 {
    C0(Str, Str, Str),
}

pub fn f0(v0: Adt0, v1: Str) -> R<bool> {
    let v2: Str = f1(v0.clone(), v1)?;
    if if if f2(match v0.clone() {
        Adt0::C0(h1, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
            h1
        }
    }, v2.clone()) {
        true
    } else {
        f3(match v0.clone() {
            Adt0::C0(_, h2, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                h2
            }
        }, v2.clone())
    } {
        true
    } else {
        f4(match v0.clone() {
            Adt0::C0(_, _, _, _, h3, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                h3
            }
        }, v2.clone())
    } {
        Ok(true)
    } else {
        Ok(f5(match v0 {
            Adt0::C0(_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, h4, _, _, _, _, _) => {
                h4
            }
        }, v2))
    }
}

pub fn f1(v0: Adt0, v1: Str) -> R<Str> {
    let v2: Str = f6(v1)?;
    let v3: Str = f7(v2.clone(), v0.clone());
    let a5 = f8(v2, f9());
    if if bool_not(a5) {
        f8(v3.clone(), f9())
    } else {
        false
    } {
        let m7 = f10(match v0 {
            Adt0::C0(_, _, h6, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                h6
            }
        }, v3.clone());
        match m7 {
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

pub fn f2(p13: List<Adt1>, v1: Str) -> bool {
    let m12 = p13;
    {
        let mut m12 = m12;
        loop {
            let step = {
                let v0 = m12;
                let m8 = v0;
                match m8.uncons() {
                    None => {
                        Err::<List<Adt1>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a10 = match v2 {
                            Adt1::C0(h9, _) => {
                                h9
                            }
                        };
                        let a11 = v1.clone();
                        if equal(a10, a11) {
                            Err::<List<Adt1>, bool>(true)
                        } else {
                            Ok::<List<Adt1>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m12 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f3(p19: List<Adt2>, v1: Str) -> bool {
    let m18 = p19;
    {
        let mut m18 = m18;
        loop {
            let step = {
                let v0 = m18;
                let m14 = v0;
                match m14.uncons() {
                    None => {
                        Err::<List<Adt2>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a16 = match v2 {
                            Adt2::C0(h15, _) => {
                                h15
                            }
                        };
                        let a17 = v1.clone();
                        if equal(a16, a17) {
                            Err::<List<Adt2>, bool>(true)
                        } else {
                            Ok::<List<Adt2>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m18 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f4(p25: List<Adt6>, v1: Str) -> bool {
    let m24 = p25;
    {
        let mut m24 = m24;
        loop {
            let step = {
                let v0 = m24;
                let m20 = v0;
                match m20.uncons() {
                    None => {
                        Err::<List<Adt6>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a22 = match v2 {
                            Adt6::C0(h21, _) => {
                                h21
                            }
                        };
                        let a23 = v1.clone();
                        if equal(a22, a23) {
                            Err::<List<Adt6>, bool>(true)
                        } else {
                            Ok::<List<Adt6>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m24 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f5(p31: List<Adt5>, v1: Str) -> bool {
    let m30 = p31;
    {
        let mut m30 = m30;
        loop {
            let step = {
                let v0 = m30;
                let m26 = v0;
                match m26.uncons() {
                    None => {
                        Err::<List<Adt5>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a28 = match v2 {
                            Adt5::C0(h27, _) => {
                                h27
                            }
                        };
                        let a29 = v1.clone();
                        if equal(a28, a29) {
                            Err::<List<Adt5>, bool>(true)
                        } else {
                            Ok::<List<Adt5>, bool>(v3)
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

pub fn f6(v0: Str) -> R<Str> {
    let m32 = f11(v0.clone())?;
    match m32 {
        None => {
            Ok(v0)
        }
        Some(v1) => {
            let v2: Str = match v1.clone() {
                Adt5::C0(h33, _) => {
                    h33
                }
            };
            let v3: Str = match v1 {
                Adt5::C0(_, h34) => {
                    h34
                }
            };
            let m35 = f12(v3, Str::lit(">"));
            match m35 {
                None => {
                    Ok(v0)
                }
                Some(v4) => {
                    if f13(f14(v4, Str::lit(","))?)? {
                        f15(v2)
                    } else {
                        Ok(v0)
                    }
                }
            }
        }
    }
}

pub fn f7(v0: Str, v1: Adt0) -> Str {
    let m36 = f16(v0.clone(), v1);
    match m36 {
        None => {
            v0
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f8(v0: Str, v1: Str) -> bool {
    f17({
        let a37 = v0;
        utf8_encode(a37)
    }, 0u64, {
        let a38 = v1;
        utf8_encode(a38)
    })
}

pub fn f9() -> Str {
    Str::lit("@type_")
}

pub fn f10(p45: List<Adt5>, v1: Str) -> Option<Str> {
    let m44 = p45;
    {
        let mut m44 = m44;
        loop {
            let step = {
                let v0 = m44;
                let m39 = v0;
                match m39.uncons() {
                    None => {
                        Err::<List<Adt5>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a41 = match v2.clone() {
                            Adt5::C0(h40, _) => {
                                h40
                            }
                        };
                        let a42 = v1.clone();
                        if equal(a41, a42) {
                            Err::<List<Adt5>, Option<Str>>(Some(match v2 {
                                Adt5::C0(_, h43) => {
                                    h43
                                }
                            }))
                        } else {
                            Ok::<List<Adt5>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m44 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f11(v0: Str) -> R<Option<Adt5>> {
    let m46 = f18(v0.clone(), Str::lit("<"))?;
    match m46 {
        None => {
            Ok(None::<Adt5>)
        }
        Some(v1) => {
            Ok(Some(Adt5::C0(f19(v0.clone(), 0u64, v1), f19(v0.clone(), {
                let a47 = v1;
                let a48 = f20(Str::lit("<"));
                nat_add(a47, a48)?
            }, f20(v0)))))
        }
    }
}

pub fn f12(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a49 = v0.clone();
        utf8_encode(a49)
    };
    let v3: u64 = {
        let a50 = v2.clone();
        length_bytes(a50)
    };
    let v4: u64 = f20(v1.clone());
    if f21(v0, v1) {
        Some(f22(v2, 0u64, {
            let a51 = v3;
            let a52 = v4;
            nat_sub(a51, a52)
        }))
    } else {
        None::<Str>
    }
}

pub fn f13(p55: List<Str>) -> R<bool> {
    let m54 = p55;
    {
        let mut m54 = m54;
        loop {
            let step = {
                let v0 = m54;
                let m53 = v0;
                match m53.uncons() {
                    None => {
                        Err::<List<Str>, R<bool>>(Ok(true))
                    }
                    Some((v1, v2)) => {
                        if f23(v1)? {
                            Ok::<List<Str>, R<bool>>(v2)
                        } else {
                            Err::<List<Str>, R<bool>>(Ok(false))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m54 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f14(v0: Str, v1: Str) -> R<List<Str>> {
    let v2: Bytes = {
        let a56 = v0.clone();
        utf8_encode(a56)
    };
    let v3: Bytes = {
        let a57 = v1;
        utf8_encode(a57)
    };
    let a59 = {
        let a58 = v3.clone();
        length_bytes(a58)
    };
    let a60 = 0u64;
    if nat_eq(a59, a60) {
        Ok(List::cons(Str::lit(""), {
            let a61 = f24(v0)?;
            let a62 = List::cons(Str::lit(""), List::<Str>::nil());
            append_list(a61, a62)
        }))
    } else {
        f25({
            let a64 = {
                let a63 = v2.clone();
                length_bytes(a63)
            };
            let a65 = 1u64;
            nat_add(a64, a65)?
        }, v2, v3, 0u64, 0u64)
    }
}

pub fn f15(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a66 = v0;
        utf8_encode(a66)
    };
    let v2: u64 = {
        let a67 = v1.clone();
        length_bytes(a67)
    };
    Ok(f22(v1.clone(), 0u64, f26(v2, v1, v2)?))
}

pub fn f16(v0: Str, v1: Adt0) -> Option<Str> {
    let m69 = f27(match v1 {
        Adt0::C0(_, _, h68, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
            h68
        }
    }, v0);
    match m69 {
        None => {
            None::<Str>
        }
        Some(v2) => {
            Some(v2)
        }
    }
}

pub fn f17(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m74 = {
        let a71 = v0;
        let a72 = v1;
        let a73 = {
            let a70 = v2.clone();
            length_bytes(a70)
        };
        slice_bytes(a71, a72, a73)
    };
    match m74 {
        None => {
            false
        }
        Some(v3) => {
            let a75 = v3;
            let a76 = v2;
            equal(a75, a76)
        }
    }
}

pub fn f18(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a77 = v0;
        utf8_encode(a77)
    };
    f28({
        let a79 = {
            let a78 = v2.clone();
            length_bytes(a78)
        };
        let a80 = 1u64;
        nat_add(a79, a80)?
    }, v2, {
        let a81 = v1;
        utf8_encode(a81)
    }, 0u64)
}

pub fn f19(v0: Str, v1: u64, v2: u64) -> Str {
    f22({
        let a82 = v0;
        utf8_encode(a82)
    }, v1, v2)
}

pub fn f20(v0: Str) -> u64 {
    let a84 = {
        let a83 = v0;
        utf8_encode(a83)
    };
    length_bytes(a84)
}

pub fn f21(v0: Str, v1: Str) -> bool {
    let v2: Bytes = {
        let a85 = v0;
        utf8_encode(a85)
    };
    let v3: Bytes = {
        let a86 = v1;
        utf8_encode(a86)
    };
    let v4: u64 = {
        let a87 = v2.clone();
        length_bytes(a87)
    };
    let v5: u64 = {
        let a88 = v3.clone();
        length_bytes(a88)
    };
    let a89 = v5;
    let a90 = v4;
    if nat_le(a89, a90) {
        f17(v2, {
            let a91 = v4;
            let a92 = v5;
            nat_sub(a91, a92)
        }, v3)
    } else {
        false
    }
}

pub fn f22(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m98 = {
        let a95 = v0;
        let a96 = v1;
        let a97 = {
            let a93 = v2;
            let a94 = v1;
            nat_sub(a93, a94)
        };
        slice_bytes(a95, a96, a97)
    };
    match m98 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m100 = {
                let a99 = v3;
                utf8_decode(a99)
            };
            match m100 {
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

pub fn f23(v0: Str) -> R<bool> {
    let m101 = f29(f30(v0)?, Str::lit("'"));
    match m101 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            let a102 = f31(v1, Str::lit("'"))?;
            Ok(bool_not(a102))
        }
    }
}

pub fn f24(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a103 = v0;
        utf8_encode(a103)
    };
    f32({
        let a104 = v1.clone();
        length_bytes(a104)
    }, v1, 0u64)
}

pub fn f25(v0: u64, v1: Bytes, v2: Bytes, v3: u64, v4: u64) -> R<List<Str>> {
    let m105 = v0;
    if m105 == 0 {
        Ok(List::cons(f22(v1.clone(), v3, {
            let a106 = v1;
            length_bytes(a106)
        }), List::<Str>::nil()))
    } else {
        let v5 = m105 - 1;
        let a111 = {
            let a107 = v1.clone();
            length_bytes(a107)
        };
        let a112 = {
            let a109 = v4;
            let a110 = {
                let a108 = v2.clone();
                length_bytes(a108)
            };
            nat_add(a109, a110)?
        };
        if nat_lt(a111, a112) {
            Ok(List::cons(f22(v1.clone(), v3, {
                let a113 = v1;
                length_bytes(a113)
            }), List::<Str>::nil()))
        } else {
            if f17(v1.clone(), v4, v2.clone()) {
                Ok(List::cons(f22(v1.clone(), v3, v4), f25(v5, v1, v2.clone(), {
                    let a115 = v4;
                    let a116 = {
                        let a114 = v2.clone();
                        length_bytes(a114)
                    };
                    nat_add(a115, a116)?
                }, {
                    let a118 = v4;
                    let a119 = {
                        let a117 = v2;
                        length_bytes(a117)
                    };
                    nat_add(a118, a119)?
                })?))
            } else {
                f25(v5, v1, v2, v3, {
                    let a120 = v4;
                    let a121 = 1u64;
                    nat_add(a120, a121)?
                })
            }
        }
    }
}

pub fn f26(p128: u64, v1: Bytes, p129: u64) -> R<u64> {
    let m127 = (p128, p129);
    {
        let mut m127 = m127;
        loop {
            let step = {
                let (v0, v2) = m127;
                let m122 = v0;
                if m122 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m122 - 1;
                    let v4: u64 = f33(v1.clone(), v2)?;
                    let a123 = v4;
                    let a124 = 0u64;
                    if nat_eq(a123, a124) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a125 = v2;
                            let a126 = v4;
                            nat_sub(a125, a126)
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m127 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f27(p136: List<Adt5>, v1: Str) -> Option<Str> {
    let m135 = p136;
    {
        let mut m135 = m135;
        loop {
            let step = {
                let v0 = m135;
                let m130 = v0;
                match m130.uncons() {
                    None => {
                        Err::<List<Adt5>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a132 = match v2.clone() {
                            Adt5::C0(h131, _) => {
                                h131
                            }
                        };
                        let a133 = v1.clone();
                        if equal(a132, a133) {
                            Err::<List<Adt5>, Option<Str>>(Some(match v2 {
                                Adt5::C0(_, h134) => {
                                    h134
                                }
                            }))
                        } else {
                            Ok::<List<Adt5>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m135 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f28(p147: u64, v1: Bytes, v2: Bytes, p148: u64) -> R<Option<u64>> {
    let m146 = (p147, p148);
    {
        let mut m146 = m146;
        loop {
            let step = {
                let (v0, v3) = m146;
                let m137 = v0;
                if m137 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m137 - 1;
                    let a142 = {
                        let a138 = v1.clone();
                        length_bytes(a138)
                    };
                    let a143 = {
                        let a140 = v3;
                        let a141 = {
                            let a139 = v2.clone();
                            length_bytes(a139)
                        };
                        nat_add(a140, a141)?
                    };
                    if nat_lt(a142, a143) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f17(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a144 = v3;
                                let a145 = 1u64;
                                nat_add(a144, a145)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m146 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f29(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a149 = v0;
        utf8_encode(a149)
    };
    let v3: Bytes = {
        let a150 = v1;
        utf8_encode(a150)
    };
    if f17(v2.clone(), 0u64, v3.clone()) {
        Some(f22(v2.clone(), {
            let a151 = v3;
            length_bytes(a151)
        }, {
            let a152 = v2;
            length_bytes(a152)
        }))
    } else {
        None::<Str>
    }
}

pub fn f30(v0: Str) -> R<Str> {
    f15(f34(v0)?)
}

pub fn f31(v0: Str, v1: Str) -> R<bool> {
    let m153 = f18(v0, v1)?;
    match m153 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f32(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m154 = v0;
    if m154 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m154 - 1;
        let a156 = {
            let a155 = v1.clone();
            length_bytes(a155)
        };
        let a157 = v2;
        if nat_le(a156, a157) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f35(f36(v1.clone(), v2)?);
            Ok(List::cons(f22(v1.clone(), v2, {
                let a158 = v2;
                let a159 = v4;
                nat_add(a158, a159)?
            }), f32(v3, v1, {
                let a160 = v2;
                let a161 = v4;
                nat_add(a160, a161)?
            })?))
        }
    }
}

pub fn f33(v0: Bytes, v1: u64) -> R<u64> {
    let a162 = v1;
    let a163 = 0u64;
    if nat_eq(a162, a163) {
        Ok(0u64)
    } else {
        if f37(f36(v0.clone(), {
            let a164 = v1;
            let a165 = 1u64;
            nat_sub(a164, a165)
        })?) {
            Ok(1u64)
        } else {
            let a166 = 2u64;
            let a167 = v1;
            if if nat_le(a166, a167) {
                let a170 = f38(v0.clone(), {
                    let a168 = v1;
                    let a169 = 2u64;
                    nat_sub(a168, a169)
                })?;
                let a171 = 2u64;
                nat_eq(a170, a171)
            } else {
                false
            } {
                Ok(2u64)
            } else {
                let a172 = 3u64;
                let a173 = v1;
                if if nat_le(a172, a173) {
                    let a176 = f38(v0, {
                        let a174 = v1;
                        let a175 = 3u64;
                        nat_sub(a174, a175)
                    })?;
                    let a177 = 3u64;
                    nat_eq(a176, a177)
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

pub fn f34(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a178 = v0;
        utf8_encode(a178)
    };
    let v2: u64 = {
        let a179 = v1.clone();
        length_bytes(a179)
    };
    Ok(f22(v1.clone(), f39(v2, v1, 0u64)?, v2))
}

pub fn f35(v0: u64) -> u64 {
    let a180 = v0;
    let a181 = 128u64;
    if nat_lt(a180, a181) {
        1u64
    } else {
        let a182 = v0;
        let a183 = 224u64;
        if nat_lt(a182, a183) {
            2u64
        } else {
            let a184 = v0;
            let a185 = 240u64;
            if nat_lt(a184, a185) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f36(v0: Bytes, v1: u64) -> R<u64> {
    let m188 = {
        let a186 = v0;
        let a187 = v1;
        index_bytes(a186, a187)
    };
    match m188 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a233 = {
                let a209 = {
                    let a197 = {
                        let a191 = {
                            let a189 = v3;
                            let a190 = 128u8;
                            fixed_u8::bit_and(a189, a190)
                        };
                        let a192 = 128u8;
                        if equal(a191, a192) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a198 = {
                        let a195 = {
                            let a193 = v3;
                            let a194 = 64u8;
                            fixed_u8::bit_and(a193, a194)
                        };
                        let a196 = 64u8;
                        if equal(a195, a196) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a197, a198)?
                };
                let a210 = {
                    let a207 = {
                        let a201 = {
                            let a199 = v3;
                            let a200 = 32u8;
                            fixed_u8::bit_and(a199, a200)
                        };
                        let a202 = 32u8;
                        if equal(a201, a202) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a208 = {
                        let a205 = {
                            let a203 = v3;
                            let a204 = 16u8;
                            fixed_u8::bit_and(a203, a204)
                        };
                        let a206 = 16u8;
                        if equal(a205, a206) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a207, a208)?
                };
                nat_add(a209, a210)?
            };
            let a234 = {
                let a231 = {
                    let a219 = {
                        let a213 = {
                            let a211 = v3;
                            let a212 = 8u8;
                            fixed_u8::bit_and(a211, a212)
                        };
                        let a214 = 8u8;
                        if equal(a213, a214) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a220 = {
                        let a217 = {
                            let a215 = v3;
                            let a216 = 4u8;
                            fixed_u8::bit_and(a215, a216)
                        };
                        let a218 = 4u8;
                        if equal(a217, a218) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a219, a220)?
                };
                let a232 = {
                    let a229 = {
                        let a223 = {
                            let a221 = v3;
                            let a222 = 2u8;
                            fixed_u8::bit_and(a221, a222)
                        };
                        let a224 = 2u8;
                        if equal(a223, a224) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a230 = {
                        let a227 = {
                            let a225 = v3;
                            let a226 = 1u8;
                            fixed_u8::bit_and(a225, a226)
                        };
                        let a228 = 1u8;
                        if equal(a227, a228) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a229, a230)?
                };
                nat_add(a231, a232)?
            };
            nat_add(a233, a234)
        }
    }
}

pub fn f37(v0: u64) -> bool {
    let a235 = v0;
    let a236 = 32u64;
    if nat_eq(a235, a236) {
        true
    } else {
        let a237 = 9u64;
        let a238 = v0;
        if nat_le(a237, a238) {
            let a239 = v0;
            let a240 = 13u64;
            nat_le(a239, a240)
        } else {
            false
        }
    }
}

pub fn f38(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f36(v0.clone(), v1)?;
    let v3: u64 = f36(v0.clone(), {
        let a241 = v1;
        let a242 = 1u64;
        nat_add(a241, a242)?
    })?;
    let v4: u64 = f36(v0, {
        let a243 = v1;
        let a244 = 2u64;
        nat_add(a243, a244)?
    })?;
    if f37(v2) {
        Ok(1u64)
    } else {
        let a245 = v2;
        let a246 = 194u64;
        if nat_eq(a245, a246) {
            let a247 = v3;
            let a248 = 133u64;
            if if nat_eq(a247, a248) {
                true
            } else {
                let a249 = v3;
                let a250 = 160u64;
                nat_eq(a249, a250)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            let a251 = v2;
            let a252 = 225u64;
            if nat_eq(a251, a252) {
                let a253 = v3;
                let a254 = 154u64;
                if if nat_eq(a253, a254) {
                    let a255 = v4;
                    let a256 = 128u64;
                    nat_eq(a255, a256)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                let a257 = v2;
                let a258 = 226u64;
                if nat_eq(a257, a258) {
                    let a259 = v3;
                    let a260 = 128u64;
                    if nat_eq(a259, a260) {
                        let a261 = 128u64;
                        let a262 = v4;
                        if if if nat_le(a261, a262) {
                            let a263 = v4;
                            let a264 = 138u64;
                            nat_le(a263, a264)
                        } else {
                            false
                        } {
                            true
                        } else {
                            let a265 = v4;
                            let a266 = 168u64;
                            if nat_eq(a265, a266) {
                                true
                            } else {
                                let a267 = v4;
                                let a268 = 169u64;
                                if nat_eq(a267, a268) {
                                    true
                                } else {
                                    let a269 = v4;
                                    let a270 = 175u64;
                                    nat_eq(a269, a270)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        let a271 = v3;
                        let a272 = 129u64;
                        if if nat_eq(a271, a272) {
                            let a273 = v4;
                            let a274 = 159u64;
                            nat_eq(a273, a274)
                        } else {
                            false
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    }
                } else {
                    let a275 = v2;
                    let a276 = 227u64;
                    if if nat_eq(a275, a276) {
                        let a277 = v3;
                        let a278 = 128u64;
                        if nat_eq(a277, a278) {
                            let a279 = v4;
                            let a280 = 128u64;
                            nat_eq(a279, a280)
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

pub fn f39(p287: u64, v1: Bytes, p288: u64) -> R<u64> {
    let m286 = (p287, p288);
    {
        let mut m286 = m286;
        loop {
            let step = {
                let (v0, v2) = m286;
                let m281 = v0;
                if m281 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m281 - 1;
                    let v4: u64 = f38(v1.clone(), v2)?;
                    let a282 = v4;
                    let a283 = 0u64;
                    if nat_eq(a282, a283) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a284 = v2;
                            let a285 = v4;
                            nat_add(a284, a285)?
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m286 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn run(p0: Adt0, p1: Str) -> R<bool> {
    f0(p0, p1)
}
