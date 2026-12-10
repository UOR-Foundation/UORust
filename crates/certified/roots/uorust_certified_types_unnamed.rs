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

#[derive(Clone)]
pub enum Adt15 {
    C0(Str),
    C1(Str),
    C2,
    C3(Str),
    C4(Str, List<Adt16>),
    C5(Str),
    C6(Str),
    C7(Str),
    C8(Str),
    C9(Str),
    C10(Adt17),
}

#[derive(Clone)]
pub enum Adt16 {
    C0(u64, List<Str>),
}

#[derive(Clone)]
pub enum Adt17 {
    C0(Str, Str),
    C1(Str),
    C2(Str),
    C3,
    C4(Str),
    C5(Str, Str),
    C6(Str, List<Adt18>),
}

#[derive(Clone)]
pub enum Adt18 {
    C0(Str, Adt19),
}

#[derive(Clone)]
pub enum Adt19 {
    C0(u64, u64),
}

pub fn f0(v0: Adt0, v1: Str) -> R<Adt15> {
    let v2: Option<Str> = f1(match v0.clone() {
        Adt0::C0(_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, h1, _, _, _, _, _) => {
            h1
        }
    }, f2(v0, v1.clone())?);
    Ok(Adt15::C1(f3(v2, v1)))
}

pub fn f1(p8: List<Adt5>, v1: Str) -> Option<Str> {
    let m7 = p8;
    {
        let mut m7 = m7;
        loop {
            let step = {
                let v0 = m7;
                let m2 = v0;
                match m2.uncons() {
                    None => {
                        Err::<List<Adt5>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a4 = match v2.clone() {
                            Adt5::C0(h3, _) => {
                                h3
                            }
                        };
                        let a5 = v1.clone();
                        if equal(a4, a5) {
                            Err::<List<Adt5>, Option<Str>>(Some(match v2 {
                                Adt5::C0(_, h6) => {
                                    h6
                                }
                            }))
                        } else {
                            Ok::<List<Adt5>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m7 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f2(v0: Adt0, v1: Str) -> R<Str> {
    let v2: Str = f4(v1)?;
    let v3: Str = f5(v2.clone(), v0.clone());
    let a9 = f6(v2, f7());
    if if bool_not(a9) {
        f6(v3.clone(), f7())
    } else {
        false
    } {
        let m11 = f8(match v0 {
            Adt0::C0(_, _, h10, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                h10
            }
        }, v3.clone());
        match m11 {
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

pub fn f3(v0: Option<Str>, v1: Str) -> Str {
    let m12 = v0;
    match m12 {
        None => {
            v1
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f4(v0: Str) -> R<Str> {
    let m13 = f9(v0.clone())?;
    match m13 {
        None => {
            Ok(v0)
        }
        Some(v1) => {
            let v2: Str = match v1.clone() {
                Adt5::C0(h14, _) => {
                    h14
                }
            };
            let v3: Str = match v1 {
                Adt5::C0(_, h15) => {
                    h15
                }
            };
            let m16 = f10(v3, Str::lit(">"));
            match m16 {
                None => {
                    Ok(v0)
                }
                Some(v4) => {
                    if f11(f12(v4, Str::lit(","))?)? {
                        f13(v2)
                    } else {
                        Ok(v0)
                    }
                }
            }
        }
    }
}

pub fn f5(v0: Str, v1: Adt0) -> Str {
    let m17 = f14(v0.clone(), v1);
    match m17 {
        None => {
            v0
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f6(v0: Str, v1: Str) -> bool {
    f15({
        let a18 = v0;
        utf8_encode(a18)
    }, 0u64, {
        let a19 = v1;
        utf8_encode(a19)
    })
}

pub fn f7() -> Str {
    Str::lit("@type_")
}

pub fn f8(p26: List<Adt5>, v1: Str) -> Option<Str> {
    let m25 = p26;
    {
        let mut m25 = m25;
        loop {
            let step = {
                let v0 = m25;
                let m20 = v0;
                match m20.uncons() {
                    None => {
                        Err::<List<Adt5>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a22 = match v2.clone() {
                            Adt5::C0(h21, _) => {
                                h21
                            }
                        };
                        let a23 = v1.clone();
                        if equal(a22, a23) {
                            Err::<List<Adt5>, Option<Str>>(Some(match v2 {
                                Adt5::C0(_, h24) => {
                                    h24
                                }
                            }))
                        } else {
                            Ok::<List<Adt5>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m25 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f9(v0: Str) -> R<Option<Adt5>> {
    let m27 = f16(v0.clone(), Str::lit("<"))?;
    match m27 {
        None => {
            Ok(None::<Adt5>)
        }
        Some(v1) => {
            Ok(Some(Adt5::C0(f17(v0.clone(), 0u64, v1), f17(v0.clone(), {
                let a28 = v1;
                let a29 = f18(Str::lit("<"));
                nat_add(a28, a29)?
            }, f18(v0)))))
        }
    }
}

pub fn f10(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a30 = v0.clone();
        utf8_encode(a30)
    };
    let v3: u64 = {
        let a31 = v2.clone();
        length_bytes(a31)
    };
    let v4: u64 = f18(v1.clone());
    if f19(v0, v1) {
        Some(f20(v2, 0u64, {
            let a32 = v3;
            let a33 = v4;
            nat_sub(a32, a33)
        }))
    } else {
        None::<Str>
    }
}

pub fn f11(p36: List<Str>) -> R<bool> {
    let m35 = p36;
    {
        let mut m35 = m35;
        loop {
            let step = {
                let v0 = m35;
                let m34 = v0;
                match m34.uncons() {
                    None => {
                        Err::<List<Str>, R<bool>>(Ok(true))
                    }
                    Some((v1, v2)) => {
                        if f21(v1)? {
                            Ok::<List<Str>, R<bool>>(v2)
                        } else {
                            Err::<List<Str>, R<bool>>(Ok(false))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m35 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f12(v0: Str, v1: Str) -> R<List<Str>> {
    let v2: Bytes = {
        let a37 = v0.clone();
        utf8_encode(a37)
    };
    let v3: Bytes = {
        let a38 = v1;
        utf8_encode(a38)
    };
    let a40 = {
        let a39 = v3.clone();
        length_bytes(a39)
    };
    let a41 = 0u64;
    if nat_eq(a40, a41) {
        Ok(List::cons(Str::lit(""), {
            let a42 = f22(v0)?;
            let a43 = List::cons(Str::lit(""), List::<Str>::nil());
            append_list(a42, a43)
        }))
    } else {
        f23({
            let a45 = {
                let a44 = v2.clone();
                length_bytes(a44)
            };
            let a46 = 1u64;
            nat_add(a45, a46)?
        }, v2, v3, 0u64, 0u64)
    }
}

pub fn f13(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a47 = v0;
        utf8_encode(a47)
    };
    let v2: u64 = {
        let a48 = v1.clone();
        length_bytes(a48)
    };
    Ok(f20(v1.clone(), 0u64, f24(v2, v1, v2)?))
}

pub fn f14(v0: Str, v1: Adt0) -> Option<Str> {
    let m50 = f25(match v1 {
        Adt0::C0(_, _, h49, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
            h49
        }
    }, v0);
    match m50 {
        None => {
            None::<Str>
        }
        Some(v2) => {
            Some(v2)
        }
    }
}

pub fn f15(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m55 = {
        let a52 = v0;
        let a53 = v1;
        let a54 = {
            let a51 = v2.clone();
            length_bytes(a51)
        };
        slice_bytes(a52, a53, a54)
    };
    match m55 {
        None => {
            false
        }
        Some(v3) => {
            let a56 = v3;
            let a57 = v2;
            equal(a56, a57)
        }
    }
}

pub fn f16(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a58 = v0;
        utf8_encode(a58)
    };
    f26({
        let a60 = {
            let a59 = v2.clone();
            length_bytes(a59)
        };
        let a61 = 1u64;
        nat_add(a60, a61)?
    }, v2, {
        let a62 = v1;
        utf8_encode(a62)
    }, 0u64)
}

pub fn f17(v0: Str, v1: u64, v2: u64) -> Str {
    f20({
        let a63 = v0;
        utf8_encode(a63)
    }, v1, v2)
}

pub fn f18(v0: Str) -> u64 {
    let a65 = {
        let a64 = v0;
        utf8_encode(a64)
    };
    length_bytes(a65)
}

pub fn f19(v0: Str, v1: Str) -> bool {
    let v2: Bytes = {
        let a66 = v0;
        utf8_encode(a66)
    };
    let v3: Bytes = {
        let a67 = v1;
        utf8_encode(a67)
    };
    let v4: u64 = {
        let a68 = v2.clone();
        length_bytes(a68)
    };
    let v5: u64 = {
        let a69 = v3.clone();
        length_bytes(a69)
    };
    let a70 = v5;
    let a71 = v4;
    if nat_le(a70, a71) {
        f15(v2, {
            let a72 = v4;
            let a73 = v5;
            nat_sub(a72, a73)
        }, v3)
    } else {
        false
    }
}

pub fn f20(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m79 = {
        let a76 = v0;
        let a77 = v1;
        let a78 = {
            let a74 = v2;
            let a75 = v1;
            nat_sub(a74, a75)
        };
        slice_bytes(a76, a77, a78)
    };
    match m79 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m81 = {
                let a80 = v3;
                utf8_decode(a80)
            };
            match m81 {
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

pub fn f21(v0: Str) -> R<bool> {
    let m82 = f27(f28(v0)?, Str::lit("'"));
    match m82 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            let a83 = f29(v1, Str::lit("'"))?;
            Ok(bool_not(a83))
        }
    }
}

pub fn f22(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a84 = v0;
        utf8_encode(a84)
    };
    f30({
        let a85 = v1.clone();
        length_bytes(a85)
    }, v1, 0u64)
}

pub fn f23(v0: u64, v1: Bytes, v2: Bytes, v3: u64, v4: u64) -> R<List<Str>> {
    let m86 = v0;
    if m86 == 0 {
        Ok(List::cons(f20(v1.clone(), v3, {
            let a87 = v1;
            length_bytes(a87)
        }), List::<Str>::nil()))
    } else {
        let v5 = m86 - 1;
        let a92 = {
            let a88 = v1.clone();
            length_bytes(a88)
        };
        let a93 = {
            let a90 = v4;
            let a91 = {
                let a89 = v2.clone();
                length_bytes(a89)
            };
            nat_add(a90, a91)?
        };
        if nat_lt(a92, a93) {
            Ok(List::cons(f20(v1.clone(), v3, {
                let a94 = v1;
                length_bytes(a94)
            }), List::<Str>::nil()))
        } else {
            if f15(v1.clone(), v4, v2.clone()) {
                Ok(List::cons(f20(v1.clone(), v3, v4), f23(v5, v1, v2.clone(), {
                    let a96 = v4;
                    let a97 = {
                        let a95 = v2.clone();
                        length_bytes(a95)
                    };
                    nat_add(a96, a97)?
                }, {
                    let a99 = v4;
                    let a100 = {
                        let a98 = v2;
                        length_bytes(a98)
                    };
                    nat_add(a99, a100)?
                })?))
            } else {
                f23(v5, v1, v2, v3, {
                    let a101 = v4;
                    let a102 = 1u64;
                    nat_add(a101, a102)?
                })
            }
        }
    }
}

pub fn f24(p109: u64, v1: Bytes, p110: u64) -> R<u64> {
    let m108 = (p109, p110);
    {
        let mut m108 = m108;
        loop {
            let step = {
                let (v0, v2) = m108;
                let m103 = v0;
                if m103 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m103 - 1;
                    let v4: u64 = f31(v1.clone(), v2)?;
                    let a104 = v4;
                    let a105 = 0u64;
                    if nat_eq(a104, a105) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a106 = v2;
                            let a107 = v4;
                            nat_sub(a106, a107)
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m108 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f25(p117: List<Adt5>, v1: Str) -> Option<Str> {
    let m116 = p117;
    {
        let mut m116 = m116;
        loop {
            let step = {
                let v0 = m116;
                let m111 = v0;
                match m111.uncons() {
                    None => {
                        Err::<List<Adt5>, Option<Str>>(None::<Str>)
                    }
                    Some((v2, v3)) => {
                        let a113 = match v2.clone() {
                            Adt5::C0(h112, _) => {
                                h112
                            }
                        };
                        let a114 = v1.clone();
                        if equal(a113, a114) {
                            Err::<List<Adt5>, Option<Str>>(Some(match v2 {
                                Adt5::C0(_, h115) => {
                                    h115
                                }
                            }))
                        } else {
                            Ok::<List<Adt5>, Option<Str>>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m116 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f26(p128: u64, v1: Bytes, v2: Bytes, p129: u64) -> R<Option<u64>> {
    let m127 = (p128, p129);
    {
        let mut m127 = m127;
        loop {
            let step = {
                let (v0, v3) = m127;
                let m118 = v0;
                if m118 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m118 - 1;
                    let a123 = {
                        let a119 = v1.clone();
                        length_bytes(a119)
                    };
                    let a124 = {
                        let a121 = v3;
                        let a122 = {
                            let a120 = v2.clone();
                            length_bytes(a120)
                        };
                        nat_add(a121, a122)?
                    };
                    if nat_lt(a123, a124) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f15(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a125 = v3;
                                let a126 = 1u64;
                                nat_add(a125, a126)?
                            }))
                        }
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

pub fn f27(v0: Str, v1: Str) -> Option<Str> {
    let v2: Bytes = {
        let a130 = v0;
        utf8_encode(a130)
    };
    let v3: Bytes = {
        let a131 = v1;
        utf8_encode(a131)
    };
    if f15(v2.clone(), 0u64, v3.clone()) {
        Some(f20(v2.clone(), {
            let a132 = v3;
            length_bytes(a132)
        }, {
            let a133 = v2;
            length_bytes(a133)
        }))
    } else {
        None::<Str>
    }
}

pub fn f28(v0: Str) -> R<Str> {
    f13(f32(v0)?)
}

pub fn f29(v0: Str, v1: Str) -> R<bool> {
    let m134 = f16(v0, v1)?;
    match m134 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f30(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m135 = v0;
    if m135 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m135 - 1;
        let a137 = {
            let a136 = v1.clone();
            length_bytes(a136)
        };
        let a138 = v2;
        if nat_le(a137, a138) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f33(f34(v1.clone(), v2)?);
            Ok(List::cons(f20(v1.clone(), v2, {
                let a139 = v2;
                let a140 = v4;
                nat_add(a139, a140)?
            }), f30(v3, v1, {
                let a141 = v2;
                let a142 = v4;
                nat_add(a141, a142)?
            })?))
        }
    }
}

pub fn f31(v0: Bytes, v1: u64) -> R<u64> {
    let a143 = v1;
    let a144 = 0u64;
    if nat_eq(a143, a144) {
        Ok(0u64)
    } else {
        if f35(f34(v0.clone(), {
            let a145 = v1;
            let a146 = 1u64;
            nat_sub(a145, a146)
        })?) {
            Ok(1u64)
        } else {
            let a147 = 2u64;
            let a148 = v1;
            if if nat_le(a147, a148) {
                let a151 = f36(v0.clone(), {
                    let a149 = v1;
                    let a150 = 2u64;
                    nat_sub(a149, a150)
                })?;
                let a152 = 2u64;
                nat_eq(a151, a152)
            } else {
                false
            } {
                Ok(2u64)
            } else {
                let a153 = 3u64;
                let a154 = v1;
                if if nat_le(a153, a154) {
                    let a157 = f36(v0, {
                        let a155 = v1;
                        let a156 = 3u64;
                        nat_sub(a155, a156)
                    })?;
                    let a158 = 3u64;
                    nat_eq(a157, a158)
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

pub fn f32(v0: Str) -> R<Str> {
    let v1: Bytes = {
        let a159 = v0;
        utf8_encode(a159)
    };
    let v2: u64 = {
        let a160 = v1.clone();
        length_bytes(a160)
    };
    Ok(f20(v1.clone(), f37(v2, v1, 0u64)?, v2))
}

pub fn f33(v0: u64) -> u64 {
    let a161 = v0;
    let a162 = 128u64;
    if nat_lt(a161, a162) {
        1u64
    } else {
        let a163 = v0;
        let a164 = 224u64;
        if nat_lt(a163, a164) {
            2u64
        } else {
            let a165 = v0;
            let a166 = 240u64;
            if nat_lt(a165, a166) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f34(v0: Bytes, v1: u64) -> R<u64> {
    let m169 = {
        let a167 = v0;
        let a168 = v1;
        index_bytes(a167, a168)
    };
    match m169 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a214 = {
                let a190 = {
                    let a178 = {
                        let a172 = {
                            let a170 = v3;
                            let a171 = 128u8;
                            fixed_u8::bit_and(a170, a171)
                        };
                        let a173 = 128u8;
                        if equal(a172, a173) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a179 = {
                        let a176 = {
                            let a174 = v3;
                            let a175 = 64u8;
                            fixed_u8::bit_and(a174, a175)
                        };
                        let a177 = 64u8;
                        if equal(a176, a177) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a178, a179)?
                };
                let a191 = {
                    let a188 = {
                        let a182 = {
                            let a180 = v3;
                            let a181 = 32u8;
                            fixed_u8::bit_and(a180, a181)
                        };
                        let a183 = 32u8;
                        if equal(a182, a183) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a189 = {
                        let a186 = {
                            let a184 = v3;
                            let a185 = 16u8;
                            fixed_u8::bit_and(a184, a185)
                        };
                        let a187 = 16u8;
                        if equal(a186, a187) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a188, a189)?
                };
                nat_add(a190, a191)?
            };
            let a215 = {
                let a212 = {
                    let a200 = {
                        let a194 = {
                            let a192 = v3;
                            let a193 = 8u8;
                            fixed_u8::bit_and(a192, a193)
                        };
                        let a195 = 8u8;
                        if equal(a194, a195) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a201 = {
                        let a198 = {
                            let a196 = v3;
                            let a197 = 4u8;
                            fixed_u8::bit_and(a196, a197)
                        };
                        let a199 = 4u8;
                        if equal(a198, a199) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a200, a201)?
                };
                let a213 = {
                    let a210 = {
                        let a204 = {
                            let a202 = v3;
                            let a203 = 2u8;
                            fixed_u8::bit_and(a202, a203)
                        };
                        let a205 = 2u8;
                        if equal(a204, a205) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a211 = {
                        let a208 = {
                            let a206 = v3;
                            let a207 = 1u8;
                            fixed_u8::bit_and(a206, a207)
                        };
                        let a209 = 1u8;
                        if equal(a208, a209) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a210, a211)?
                };
                nat_add(a212, a213)?
            };
            nat_add(a214, a215)
        }
    }
}

pub fn f35(v0: u64) -> bool {
    let a216 = v0;
    let a217 = 32u64;
    if nat_eq(a216, a217) {
        true
    } else {
        let a218 = 9u64;
        let a219 = v0;
        if nat_le(a218, a219) {
            let a220 = v0;
            let a221 = 13u64;
            nat_le(a220, a221)
        } else {
            false
        }
    }
}

pub fn f36(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f34(v0.clone(), v1)?;
    let v3: u64 = f34(v0.clone(), {
        let a222 = v1;
        let a223 = 1u64;
        nat_add(a222, a223)?
    })?;
    let v4: u64 = f34(v0, {
        let a224 = v1;
        let a225 = 2u64;
        nat_add(a224, a225)?
    })?;
    if f35(v2) {
        Ok(1u64)
    } else {
        let a226 = v2;
        let a227 = 194u64;
        if nat_eq(a226, a227) {
            let a228 = v3;
            let a229 = 133u64;
            if if nat_eq(a228, a229) {
                true
            } else {
                let a230 = v3;
                let a231 = 160u64;
                nat_eq(a230, a231)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            let a232 = v2;
            let a233 = 225u64;
            if nat_eq(a232, a233) {
                let a234 = v3;
                let a235 = 154u64;
                if if nat_eq(a234, a235) {
                    let a236 = v4;
                    let a237 = 128u64;
                    nat_eq(a236, a237)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                let a238 = v2;
                let a239 = 226u64;
                if nat_eq(a238, a239) {
                    let a240 = v3;
                    let a241 = 128u64;
                    if nat_eq(a240, a241) {
                        let a242 = 128u64;
                        let a243 = v4;
                        if if if nat_le(a242, a243) {
                            let a244 = v4;
                            let a245 = 138u64;
                            nat_le(a244, a245)
                        } else {
                            false
                        } {
                            true
                        } else {
                            let a246 = v4;
                            let a247 = 168u64;
                            if nat_eq(a246, a247) {
                                true
                            } else {
                                let a248 = v4;
                                let a249 = 169u64;
                                if nat_eq(a248, a249) {
                                    true
                                } else {
                                    let a250 = v4;
                                    let a251 = 175u64;
                                    nat_eq(a250, a251)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        let a252 = v3;
                        let a253 = 129u64;
                        if if nat_eq(a252, a253) {
                            let a254 = v4;
                            let a255 = 159u64;
                            nat_eq(a254, a255)
                        } else {
                            false
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    }
                } else {
                    let a256 = v2;
                    let a257 = 227u64;
                    if if nat_eq(a256, a257) {
                        let a258 = v3;
                        let a259 = 128u64;
                        if nat_eq(a258, a259) {
                            let a260 = v4;
                            let a261 = 128u64;
                            nat_eq(a260, a261)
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

pub fn f37(p268: u64, v1: Bytes, p269: u64) -> R<u64> {
    let m267 = (p268, p269);
    {
        let mut m267 = m267;
        loop {
            let step = {
                let (v0, v2) = m267;
                let m262 = v0;
                if m262 == 0 {
                    Err::<(u64, u64), R<u64>>(Ok(v2))
                } else {
                    let v3 = m262 - 1;
                    let v4: u64 = f36(v1.clone(), v2)?;
                    let a263 = v4;
                    let a264 = 0u64;
                    if nat_eq(a263, a264) {
                        Err::<(u64, u64), R<u64>>(Ok(v2))
                    } else {
                        Ok::<(u64, u64), R<u64>>((v3, {
                            let a265 = v2;
                            let a266 = v4;
                            nat_add(a265, a266)?
                        }))
                    }
                }
            };
            match step {
                Ok(next) => { m267 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn run(p0: Adt0, p1: Str) -> R<Adt15> {
    f0(p0, p1)
}
