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

pub fn f0(v0: Adt0, v1: Str) -> R<Str> {
    let v2: Str = f1(v1)?;
    let v3: Str = f2(v2.clone(), v0.clone());
    let a1 = f3(v2, f4());
    if if bool_not(a1) {
        f3(v3.clone(), f4())
    } else {
        false
    } {
        let m3 = f5(match v0 {
            Adt0::C0(_, _, h2, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                h2
            }
        }, v3.clone());
        match m3 {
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

pub fn f1(v0: Str) -> R<Str> {
    let m4 = f6(v0.clone())?;
    match m4 {
        None => {
            Ok(v0)
        }
        Some(v1) => {
            let v2: Str = match v1.clone() {
                Adt5::C0(h5, _) => {
                    h5
                }
            };
            let v3: Str = match v1 {
                Adt5::C0(_, h6) => {
                    h6
                }
            };
            let m7 = f7(v3, Str::lit(">"));
            match m7 {
                None => {
                    Ok(v0)
                }
                Some(v4) => {
                    if f8(f9(v4, Str::lit(","))?)? {
                        f10(v2)
                    } else {
                        Ok(v0)
                    }
                }
            }
        }
    }
}

pub fn f2(v0: Str, v1: Adt0) -> Str {
    let m8 = f11(v0.clone(), v1);
    match m8 {
        None => {
            v0
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f3(v0: Str, v1: Str) -> bool {
    f12({
        let a9 = v0;
        utf8_encode(a9)
    }, 0u64, {
        let a10 = v1;
        utf8_encode(a10)
    })
}

pub fn f4() -> Str {
    Str::lit("@type_")
}

pub fn f5(p17: List<Adt5>, v1: Str) -> Option<Str> {
    let m16 = p17;
    {
        let mut m16 = m16;
        loop {
            let step = {
                let v0 = m16;
                let m11 = v0;
                match m11.uncons() {
                    None => {
                        Err::<List<Adt5>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a13 = match v2.clone() {
                            Adt5::C0(h12, _) => {
                                h12
                            }
                        };
                        let a14 = v1.clone();
                        if equal(a13, a14) {
                            Err::<List<Adt5>, Option<Str>>(Some(match v2 {
                                Adt5::C0(_, h15) => {
                                    h15
                                }
                            }))
                        } else {
                            Ok::<List<Adt5>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m16 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f6(v0: Str) -> R<Option<Adt5>> {
    let m18 = f13(v0.clone(), Str::lit("<"))?;
    match m18 {
        None => {
            Ok(None::<Adt5>)
        }
        Some(v1) => {
            Ok(Some(Adt5::C0(f14(v0.clone(), 0u64, v1), f14(v0.clone(), {
                let a19 = v1;
                let a20 = f15(Str::lit("<"));
                nat_add(a19, a20)?
            }, f15(v0)))))
        }
    }
}

pub fn f7(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a21 = v0.clone();
        utf8_encode(a21)
    };
    let v3: u64 = {
        let a22 = v2.clone();
        length_bytes(a22)
    };
    let v4: u64 = f15(v1.clone());
    if f16(v0, v1) {
        Some(f17(v2, 0u64, {
            let a23 = v3;
            let a24 = v4;
            nat_sub(a23, a24)
        }))
    } else {
        None::<Str>
    }
}

pub fn f8(p27: List<Str>) -> R<bool> {
    let m26 = p27;
    {
        let mut m26 = m26;
        loop {
            let step = {
                let v0 = m26;
                let m25 = v0;
                match m25.uncons() {
                    None => {
                        Err::<List<Str>, R<bool>>(Ok(true))
                    }
                    Some((v1, v2)) => {
                        if f18(v1)? {
                            Ok::<List<Str>, R<bool>>(v2)
                        } else {
                            Err::<List<Str>, R<bool>>(Ok(false))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m26 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f9(v0: Str, v1: Str) -> R<List<Str>> {
    let v2: Bytes = {
        let a28 = v0.clone();
        utf8_encode(a28)
    };
    let v3: Bytes = {
        let a29 = v1;
        utf8_encode(a29)
    };
    let a31 = {
        let a30 = v3.clone();
        length_bytes(a30)
    };
    let a32 = 0u64;
    if nat_eq(a31, a32) {
        Ok(List::cons(Str::lit(""), {
            let a33 = f19(v0)?;
            let a34 = List::cons(Str::lit(""), List::<Str>::nil());
            append_list(a33, a34)
        }))
    } else {
        f20({
            let a36 = {
                let a35 = v2.clone();
                length_bytes(a35)
            };
            let a37 = 1u64;
            nat_add(a36, a37)?
        }, v2, v3, 0u64, 0u64)
    }
}

pub fn f10(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a38 = v0;
        utf8_encode(a38)
    };
    let v2: u64 = {
        let a39 = v1.clone();
        length_bytes(a39)
    };
    Ok(f17(v1.clone(), 0u64, f21(v2, v1, v2)?))
}

pub fn f11(v0: Str, v1: Adt0) -> Option<Str> {
    let m41 = f22(match v1 {
        Adt0::C0(_, _, h40, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
            h40
        }
    }, v0);
    match m41 {
        None => {
            None::<Str>
        }
        Some(v2) => {
            Some(v2)
        }
    }
}

pub fn f12(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m46 = {
        let a43 = v0;
        let a44 = v1;
        let a45 = {
            let a42 = v2.clone();
            length_bytes(a42)
        };
        slice_bytes(a43, a44, a45)
    };
    match m46 {
        None => {
            false
        }
        Some(v3) => {
            let a47 = v3;
            let a48 = v2;
            equal(a47, a48)
        }
    }
}

pub fn f13(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a49 = v0;
        utf8_encode(a49)
    };
    f23({
        let a51 = {
            let a50 = v2.clone();
            length_bytes(a50)
        };
        let a52 = 1u64;
        nat_add(a51, a52)?
    }, v2, {
        let a53 = v1;
        utf8_encode(a53)
    }, 0u64)
}

pub fn f14(v0: Str, v1: u64, v2: u64) -> Str {
    f17({
        let a54 = v0;
        utf8_encode(a54)
    }, v1, v2)
}

pub fn f15(v0: Str) -> u64 {
    let a56 = {
        let a55 = v0;
        utf8_encode(a55)
    };
    length_bytes(a56)
}

pub fn f16(v0: Str, v1: Str) -> bool {
    let v2: Bytes = {
        let a57 = v0;
        utf8_encode(a57)
    };
    let v3: Bytes = {
        let a58 = v1;
        utf8_encode(a58)
    };
    let v4: u64 = {
        let a59 = v2.clone();
        length_bytes(a59)
    };
    let v5: u64 = {
        let a60 = v3.clone();
        length_bytes(a60)
    };
    let a61 = v5;
    let a62 = v4;
    if nat_le(a61, a62) {
        f12(v2, {
            let a63 = v4;
            let a64 = v5;
            nat_sub(a63, a64)
        }, v3)
    } else {
        false
    }
}

pub fn f17(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m70 = {
        let a67 = v0;
        let a68 = v1;
        let a69 = {
            let a65 = v2;
            let a66 = v1;
            nat_sub(a65, a66)
        };
        slice_bytes(a67, a68, a69)
    };
    match m70 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m72 = {
                let a71 = v3;
                utf8_decode(a71)
            };
            match m72 {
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

pub fn f18(v0: Str) -> R<bool> {
    let m73 = f24(f25(v0)?, Str::lit("'"));
    match m73 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            let a74 = f26(v1, Str::lit("'"))?;
            Ok(bool_not(a74))
        }
    }
}

pub fn f19(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a75 = v0;
        utf8_encode(a75)
    };
    f27({
        let a76 = v1.clone();
        length_bytes(a76)
    }, v1, 0u64)
}

pub fn f20(v0: u64, v1: Bytes, v2: Bytes, v3: u64, v4: u64) -> R<List<Str>> {
    let m77 = v0;
    if m77 == 0 {
        Ok(List::cons(f17(v1.clone(), v3, {
            let a78 = v1;
            length_bytes(a78)
        }), List::<Str>::nil()))
    } else {
        let v5 = m77 - 1;
        let a83 = {
            let a79 = v1.clone();
            length_bytes(a79)
        };
        let a84 = {
            let a81 = v4;
            let a82 = {
                let a80 = v2.clone();
                length_bytes(a80)
            };
            nat_add(a81, a82)?
        };
        if nat_lt(a83, a84) {
            Ok(List::cons(f17(v1.clone(), v3, {
                let a85 = v1;
                length_bytes(a85)
            }), List::<Str>::nil()))
        } else {
            if f12(v1.clone(), v4, v2.clone()) {
                Ok(List::cons(f17(v1.clone(), v3, v4), f20(v5, v1, v2.clone(), {
                    let a87 = v4;
                    let a88 = {
                        let a86 = v2.clone();
                        length_bytes(a86)
                    };
                    nat_add(a87, a88)?
                }, {
                    let a90 = v4;
                    let a91 = {
                        let a89 = v2;
                        length_bytes(a89)
                    };
                    nat_add(a90, a91)?
                })?))
            } else {
                f20(v5, v1, v2, v3, {
                    let a92 = v4;
                    let a93 = 1u64;
                    nat_add(a92, a93)?
                })
            }
        }
    }
}

pub fn f21(p100: u64, v1: Bytes, p101: u64) -> R<u64> {
    let m99 = (p100, p101);
    {
        let mut m99 = m99;
        loop {
            let step = {
                let (v0, v2) = m99;
                let m94 = v0;
                if m94 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m94 - 1;
                    let v4: u64 = f28(v1.clone(), v2)?;
                    let a95 = v4;
                    let a96 = 0u64;
                    if nat_eq(a95, a96) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a97 = v2;
                            let a98 = v4;
                            nat_sub(a97, a98)
                        }))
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

pub fn f22(p108: List<Adt5>, v1: Str) -> Option<Str> {
    let m107 = p108;
    {
        let mut m107 = m107;
        loop {
            let step = {
                let v0 = m107;
                let m102 = v0;
                match m102.uncons() {
                    None => {
                        Err::<List<Adt5>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a104 = match v2.clone() {
                            Adt5::C0(h103, _) => {
                                h103
                            }
                        };
                        let a105 = v1.clone();
                        if equal(a104, a105) {
                            Err::<List<Adt5>, Option<Str>>(Some(match v2 {
                                Adt5::C0(_, h106) => {
                                    h106
                                }
                            }))
                        } else {
                            Ok::<List<Adt5>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m107 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f23(p119: u64, v1: Bytes, v2: Bytes, p120: u64) -> R<Option<u64>> {
    let m118 = (p119, p120);
    {
        let mut m118 = m118;
        loop {
            let step = {
                let (v0, v3) = m118;
                let m109 = v0;
                if m109 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m109 - 1;
                    let a114 = {
                        let a110 = v1.clone();
                        length_bytes(a110)
                    };
                    let a115 = {
                        let a112 = v3;
                        let a113 = {
                            let a111 = v2.clone();
                            length_bytes(a111)
                        };
                        nat_add(a112, a113)?
                    };
                    if nat_lt(a114, a115) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f12(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a116 = v3;
                                let a117 = 1u64;
                                nat_add(a116, a117)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m118 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f24(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a121 = v0;
        utf8_encode(a121)
    };
    let v3: Bytes = {
        let a122 = v1;
        utf8_encode(a122)
    };
    if f12(v2.clone(), 0u64, v3.clone()) {
        Some(f17(v2.clone(), {
            let a123 = v3;
            length_bytes(a123)
        }, {
            let a124 = v2;
            length_bytes(a124)
        }))
    } else {
        None::<Str>
    }
}

pub fn f25(v0: Str) -> R<Str> {
    f10(f29(v0)?)
}

pub fn f26(v0: Str, v1: Str) -> R<bool> {
    let m125 = f13(v0, v1)?;
    match m125 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f27(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m126 = v0;
    if m126 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m126 - 1;
        let a128 = {
            let a127 = v1.clone();
            length_bytes(a127)
        };
        let a129 = v2;
        if nat_le(a128, a129) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f30(f31(v1.clone(), v2)?);
            Ok(List::cons(f17(v1.clone(), v2, {
                let a130 = v2;
                let a131 = v4;
                nat_add(a130, a131)?
            }), f27(v3, v1, {
                let a132 = v2;
                let a133 = v4;
                nat_add(a132, a133)?
            })?))
        }
    }
}

pub fn f28(v0: Bytes, v1: u64) -> R<u64> {
    let a134 = v1;
    let a135 = 0u64;
    if nat_eq(a134, a135) {
        Ok(0u64)
    } else {
        if f32(f31(v0.clone(), {
            let a136 = v1;
            let a137 = 1u64;
            nat_sub(a136, a137)
        })?) {
            Ok(1u64)
        } else {
            let a138 = 2u64;
            let a139 = v1;
            if if nat_le(a138, a139) {
                let a142 = f33(v0.clone(), {
                    let a140 = v1;
                    let a141 = 2u64;
                    nat_sub(a140, a141)
                })?;
                let a143 = 2u64;
                nat_eq(a142, a143)
            } else {
                false
            } {
                Ok(2u64)
            } else {
                let a144 = 3u64;
                let a145 = v1;
                if if nat_le(a144, a145) {
                    let a148 = f33(v0, {
                        let a146 = v1;
                        let a147 = 3u64;
                        nat_sub(a146, a147)
                    })?;
                    let a149 = 3u64;
                    nat_eq(a148, a149)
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

pub fn f29(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a150 = v0;
        utf8_encode(a150)
    };
    let v2: u64 = {
        let a151 = v1.clone();
        length_bytes(a151)
    };
    Ok(f17(v1.clone(), f34(v2, v1, 0u64)?, v2))
}

pub fn f30(v0: u64) -> u64 {
    let a152 = v0;
    let a153 = 128u64;
    if nat_lt(a152, a153) {
        1u64
    } else {
        let a154 = v0;
        let a155 = 224u64;
        if nat_lt(a154, a155) {
            2u64
        } else {
            let a156 = v0;
            let a157 = 240u64;
            if nat_lt(a156, a157) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f31(v0: Bytes, v1: u64) -> R<u64> {
    let m160 = {
        let a158 = v0;
        let a159 = v1;
        index_bytes(a158, a159)
    };
    match m160 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a205 = {
                let a181 = {
                    let a169 = {
                        let a163 = {
                            let a161 = v3;
                            let a162 = 128u8;
                            fixed_u8::bit_and(a161, a162)
                        };
                        let a164 = 128u8;
                        if equal(a163, a164) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a170 = {
                        let a167 = {
                            let a165 = v3;
                            let a166 = 64u8;
                            fixed_u8::bit_and(a165, a166)
                        };
                        let a168 = 64u8;
                        if equal(a167, a168) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a169, a170)?
                };
                let a182 = {
                    let a179 = {
                        let a173 = {
                            let a171 = v3;
                            let a172 = 32u8;
                            fixed_u8::bit_and(a171, a172)
                        };
                        let a174 = 32u8;
                        if equal(a173, a174) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a180 = {
                        let a177 = {
                            let a175 = v3;
                            let a176 = 16u8;
                            fixed_u8::bit_and(a175, a176)
                        };
                        let a178 = 16u8;
                        if equal(a177, a178) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a179, a180)?
                };
                nat_add(a181, a182)?
            };
            let a206 = {
                let a203 = {
                    let a191 = {
                        let a185 = {
                            let a183 = v3;
                            let a184 = 8u8;
                            fixed_u8::bit_and(a183, a184)
                        };
                        let a186 = 8u8;
                        if equal(a185, a186) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a192 = {
                        let a189 = {
                            let a187 = v3;
                            let a188 = 4u8;
                            fixed_u8::bit_and(a187, a188)
                        };
                        let a190 = 4u8;
                        if equal(a189, a190) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a191, a192)?
                };
                let a204 = {
                    let a201 = {
                        let a195 = {
                            let a193 = v3;
                            let a194 = 2u8;
                            fixed_u8::bit_and(a193, a194)
                        };
                        let a196 = 2u8;
                        if equal(a195, a196) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a202 = {
                        let a199 = {
                            let a197 = v3;
                            let a198 = 1u8;
                            fixed_u8::bit_and(a197, a198)
                        };
                        let a200 = 1u8;
                        if equal(a199, a200) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a201, a202)?
                };
                nat_add(a203, a204)?
            };
            nat_add(a205, a206)
        }
    }
}

pub fn f32(v0: u64) -> bool {
    let a207 = v0;
    let a208 = 32u64;
    if nat_eq(a207, a208) {
        true
    } else {
        let a209 = 9u64;
        let a210 = v0;
        if nat_le(a209, a210) {
            let a211 = v0;
            let a212 = 13u64;
            nat_le(a211, a212)
        } else {
            false
        }
    }
}

pub fn f33(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f31(v0.clone(), v1)?;
    let v3: u64 = f31(v0.clone(), {
        let a213 = v1;
        let a214 = 1u64;
        nat_add(a213, a214)?
    })?;
    let v4: u64 = f31(v0, {
        let a215 = v1;
        let a216 = 2u64;
        nat_add(a215, a216)?
    })?;
    if f32(v2) {
        Ok(1u64)
    } else {
        let a217 = v2;
        let a218 = 194u64;
        if nat_eq(a217, a218) {
            let a219 = v3;
            let a220 = 133u64;
            if if nat_eq(a219, a220) {
                true
            } else {
                let a221 = v3;
                let a222 = 160u64;
                nat_eq(a221, a222)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            let a223 = v2;
            let a224 = 225u64;
            if nat_eq(a223, a224) {
                let a225 = v3;
                let a226 = 154u64;
                if if nat_eq(a225, a226) {
                    let a227 = v4;
                    let a228 = 128u64;
                    nat_eq(a227, a228)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                let a229 = v2;
                let a230 = 226u64;
                if nat_eq(a229, a230) {
                    let a231 = v3;
                    let a232 = 128u64;
                    if nat_eq(a231, a232) {
                        let a233 = 128u64;
                        let a234 = v4;
                        if if if nat_le(a233, a234) {
                            let a235 = v4;
                            let a236 = 138u64;
                            nat_le(a235, a236)
                        } else {
                            false
                        } {
                            true
                        } else {
                            let a237 = v4;
                            let a238 = 168u64;
                            if nat_eq(a237, a238) {
                                true
                            } else {
                                let a239 = v4;
                                let a240 = 169u64;
                                if nat_eq(a239, a240) {
                                    true
                                } else {
                                    let a241 = v4;
                                    let a242 = 175u64;
                                    nat_eq(a241, a242)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        let a243 = v3;
                        let a244 = 129u64;
                        if if nat_eq(a243, a244) {
                            let a245 = v4;
                            let a246 = 159u64;
                            nat_eq(a245, a246)
                        } else {
                            false
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    }
                } else {
                    let a247 = v2;
                    let a248 = 227u64;
                    if if nat_eq(a247, a248) {
                        let a249 = v3;
                        let a250 = 128u64;
                        if nat_eq(a249, a250) {
                            let a251 = v4;
                            let a252 = 128u64;
                            nat_eq(a251, a252)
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

pub fn f34(p259: u64, v1: Bytes, p260: u64) -> R<u64> {
    let m258 = (p259, p260);
    {
        let mut m258 = m258;
        loop {
            let step = {
                let (v0, v2) = m258;
                let m253 = v0;
                if m253 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m253 - 1;
                    let v4: u64 = f33(v1.clone(), v2)?;
                    let a254 = v4;
                    let a255 = 0u64;
                    if nat_eq(a254, a255) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a256 = v2;
                            let a257 = v4;
                            nat_add(a256, a257)?
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m258 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn run(p0: Adt0, p1: Str) -> R<Str> {
    f0(p0, p1)
}
