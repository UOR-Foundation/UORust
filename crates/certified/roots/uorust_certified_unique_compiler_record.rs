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
    C0(List<Adt1>, List<Str>, List<Str>, List<Adt2>, List<Adt1>, List<Adt5>, List<Adt6>, List<Str>, List<Str>, List<Str>, List<Adt7>, List<Adt6>, List<Adt9>, List<Adt10>, List<Adt12>, List<Adt9>, List<Adt13>, List<Adt6>),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(Str, List<Str>, List<Adt2>, List<Adt3>, Option<List<Str>>, Option<List<Adt4>>, bool, Option<List<i64>>, List<Str>, List<Str>),
}

#[derive(Clone)]
pub enum Adt2 {
    C0(Str, Str),
}

#[derive(Clone)]
pub enum Adt3 {
    C0(Option<Str>, Str),
}

#[derive(Clone)]
pub enum Adt4 {
    C0(Str, List<Adt3>),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(Adt2, Str),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(Str, List<Str>),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(Str, Adt8),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(Str, List<Str>, Str),
}

#[derive(Clone)]
pub enum Adt9 {
    C0(Str, List<Adt2>),
}

#[derive(Clone)]
pub enum Adt10 {
    C0(Adt11, Adt2),
}

#[derive(Clone)]
pub enum Adt11 {
    C0(Str, Str, Str),
}

#[derive(Clone)]
pub enum Adt12 {
    C0(Str, Adt2),
}

#[derive(Clone)]
pub enum Adt13 {
    C0(Str, Option<List<Option<Str>>>),
}

pub fn f0(v0: Adt0, v1: Str) -> R<bool> {
    let v2: Str = f1(v1.clone())?;
    let v3: List<Adt1> = f2(match v0.clone() {
        Adt0::C0(h1, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
            h1
        }
    }, v2, v1.clone())?;
    if f3(v1, v3.clone(), v0) {
        Ok(f4(v3))
    } else {
        Ok(false)
    }
}

pub fn f1(v0: Str) -> R<Str> {
    let m4 = {
        let a2 = f5(v0.clone(), Str::lit("::"))?;
        let a3 = 0u64;
        index_list(a2, a3)
    };
    match m4 {
        None => {
            Ok(v0)
        }
        Some(v1) => {
            Ok(v1)
        }
    }
}

pub fn f2(v0: List<Adt1>, v1: Str, v2: Str) -> R<List<Adt1>> {
    let m5 = v0;
    match m5.uncons() {
        None => {
            Ok(List::<Adt1>::nil())
        }
        Some((v3, v4)) => {
            if f6(v1.clone(), v2.clone(), v3.clone())? {
                Ok(List::cons(v3, f2(v4, v1, v2)?))
            } else {
                f2(v4, v1, v2)
            }
        }
    }
}

pub fn f3(v0: Str, v1: List<Adt1>, v2: Adt0) -> bool {
    let m8 = {
        let a6 = v1;
        let a7 = 0u64;
        index_list(a6, a7)
    };
    match m8 {
        None => {
            false
        }
        Some(v3) => {
            let a10 = match v3 {
                Adt1::C0(h9, _, _, _, _, _, _, _, _, _) => {
                    h9
                }
            };
            let a11 = v0.clone();
            if equal(a10, a11) {
                let a13 = f7(match v2 {
                    Adt0::C0(_, h12, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _) => {
                        h12
                    }
                }, v0);
                bool_not(a13)
            } else {
                false
            }
        }
    }
}

pub fn f4(v0: List<Adt1>) -> bool {
    let m16 = {
        let a14 = v0;
        let a15 = 0u64;
        index_list(a14, a15)
    };
    match m16 {
        None => {
            true
        }
        Some(_) => {
            false
        }
    }
}

pub fn f5(v0: Str, v1: Str) -> R<List<Str>> {
    let v2: Bytes = {
        let a17 = v0.clone();
        utf8_encode(a17)
    };
    let v3: Bytes = {
        let a18 = v1.clone();
        utf8_encode(a18)
    };
    let a20 = {
        let a19 = v3.clone();
        length_bytes(a19)
    };
    let a21 = 0u64;
    if nat_eq(a20, a21) {
        Ok(f8(f9(v0, v1)?, List::<Str>::nil()))
    } else {
        Ok(f10({
            let a23 = {
                let a22 = v2.clone();
                length_bytes(a22)
            };
            let a24 = 1u64;
            nat_add(a23, a24)?
        }, v2.clone(), v3, {
            let a25 = v2.clone();
            length_bytes(a25)
        }, {
            let a26 = v2;
            length_bytes(a26)
        }))
    }
}

pub fn f6(v0: Str, _: Str, v2: Adt1) -> R<bool> {
    let m30 = {
        let a28 = f5(match v2 {
            Adt1::C0(h27, _, _, _, _, _, _, _, _, _) => {
                h27
            }
        }, Str::lit("::"))?;
        let a29 = 0u64;
        index_list(a28, a29)
    };
    match m30 {
        None => {
            let m31 = Some(v0);
            match m31 {
                None => {
                    Ok(true)
                }
                Some(_) => {
                    Ok(false)
                }
            }
        }
        Some(v4) => {
            let m32 = Some(v0);
            match m32 {
                None => {
                    Ok(false)
                }
                Some(v5) => {
                    let a33 = v4;
                    let a34 = v5;
                    Ok(equal(a33, a34))
                }
            }
        }
    }
}

pub fn f7(p39: List<Str>, v1: Str) -> bool {
    let m38 = p39;
    {
        let mut m38 = m38;
        loop {
            let step = {
                let v0 = m38;
                let m35 = v0;
                match m35.uncons() {
                    None => {
                        Err::<List<Str>, bool>(false)
                    }
                    Some((v2, v3)) => {
                        let a36 = v2;
                        let a37 = v1.clone();
                        if equal(a36, a37) {
                            Err::<List<Str>, bool>(true)
                        } else {
                            Ok::<List<Str>, bool>(v3)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m38 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f8(p42: List<Str>, p43: List<Str>) -> List<Str> {
    let m41 = (p42, p43);
    {
        let mut m41 = m41;
        loop {
            let step = {
                let (v0, v1) = m41;
                let m40 = v0;
                match m40.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, List::cons(v2, v1)))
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

pub fn f9(v0: Str, v1: Str) -> R<List<Str>> {
    let v2: Bytes = {
        let a44 = v0.clone();
        utf8_encode(a44)
    };
    let v3: Bytes = {
        let a45 = v1;
        utf8_encode(a45)
    };
    let a47 = {
        let a46 = v3.clone();
        length_bytes(a46)
    };
    let a48 = 0u64;
    if nat_eq(a47, a48) {
        Ok(List::cons(Str::lit(""), {
            let a49 = f11(v0)?;
            let a50 = List::cons(Str::lit(""), List::<Str>::nil());
            append_list(a49, a50)
        }))
    } else {
        f12({
            let a52 = {
                let a51 = v2.clone();
                length_bytes(a51)
            };
            let a53 = 1u64;
            nat_add(a52, a53)?
        }, v2, v3, 0u64, 0u64)
    }
}

pub fn f10(v0: u64, v1: Bytes, v2: Bytes, v3: u64, v4: u64) -> List<Str> {
    let m54 = v0;
    if m54 == 0 {
        List::cons(f13(v1, 0u64, v3), List::<Str>::nil())
    } else {
        let v5 = m54 - 1;
        let a56 = v4;
        let a57 = {
            let a55 = v2.clone();
            length_bytes(a55)
        };
        if nat_lt(a56, a57) {
            List::cons(f13(v1, 0u64, v3), List::<Str>::nil())
        } else {
            if f14(v1.clone(), {
                let a59 = v4;
                let a60 = {
                    let a58 = v2.clone();
                    length_bytes(a58)
                };
                nat_sub(a59, a60)
            }, v2.clone()) {
                List::cons(f13(v1.clone(), v4, v3), f10(v5, v1, v2.clone(), {
                    let a62 = v4;
                    let a63 = {
                        let a61 = v2.clone();
                        length_bytes(a61)
                    };
                    nat_sub(a62, a63)
                }, {
                    let a65 = v4;
                    let a66 = {
                        let a64 = v2;
                        length_bytes(a64)
                    };
                    nat_sub(a65, a66)
                }))
            } else {
                f10(v5, v1, v2, v3, {
                    let a67 = v4;
                    let a68 = 1u64;
                    nat_sub(a67, a68)
                })
            }
        }
    }
}

pub fn f11(v0: Str) -> R<List<Str>> {
    let v1: Bytes = {
        let a69 = v0;
        utf8_encode(a69)
    };
    f15({
        let a70 = v1.clone();
        length_bytes(a70)
    }, v1, 0u64)
}

pub fn f12(v0: u64, v1: Bytes, v2: Bytes, v3: u64, v4: u64) -> R<List<Str>> {
    let m71 = v0;
    if m71 == 0 {
        Ok(List::cons(f13(v1.clone(), v3, {
            let a72 = v1;
            length_bytes(a72)
        }), List::<Str>::nil()))
    } else {
        let v5 = m71 - 1;
        let a77 = {
            let a73 = v1.clone();
            length_bytes(a73)
        };
        let a78 = {
            let a75 = v4;
            let a76 = {
                let a74 = v2.clone();
                length_bytes(a74)
            };
            nat_add(a75, a76)?
        };
        if nat_lt(a77, a78) {
            Ok(List::cons(f13(v1.clone(), v3, {
                let a79 = v1;
                length_bytes(a79)
            }), List::<Str>::nil()))
        } else {
            if f14(v1.clone(), v4, v2.clone()) {
                Ok(List::cons(f13(v1.clone(), v3, v4), f12(v5, v1, v2.clone(), {
                    let a81 = v4;
                    let a82 = {
                        let a80 = v2.clone();
                        length_bytes(a80)
                    };
                    nat_add(a81, a82)?
                }, {
                    let a84 = v4;
                    let a85 = {
                        let a83 = v2;
                        length_bytes(a83)
                    };
                    nat_add(a84, a85)?
                })?))
            } else {
                f12(v5, v1, v2, v3, {
                    let a86 = v4;
                    let a87 = 1u64;
                    nat_add(a86, a87)?
                })
            }
        }
    }
}

pub fn f13(v0: Bytes, v1: u64, v2: u64) -> Str {
    let m93 = {
        let a90 = v0;
        let a91 = v1;
        let a92 = {
            let a88 = v2;
            let a89 = v1;
            nat_sub(a88, a89)
        };
        slice_bytes(a90, a91, a92)
    };
    match m93 {
        None => {
            Str::lit("")
        }
        Some(v3) => {
            let m95 = {
                let a94 = v3;
                utf8_decode(a94)
            };
            match m95 {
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

pub fn f14(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m100 = {
        let a97 = v0;
        let a98 = v1;
        let a99 = {
            let a96 = v2.clone();
            length_bytes(a96)
        };
        slice_bytes(a97, a98, a99)
    };
    match m100 {
        None => {
            false
        }
        Some(v3) => {
            let a101 = v3;
            let a102 = v2;
            equal(a101, a102)
        }
    }
}

pub fn f15(v0: u64, v1: Bytes, v2: u64) -> R<List<Str>> {
    let m103 = v0;
    if m103 == 0 {
        Ok(List::<Str>::nil())
    } else {
        let v3 = m103 - 1;
        let a105 = {
            let a104 = v1.clone();
            length_bytes(a104)
        };
        let a106 = v2;
        if nat_le(a105, a106) {
            Ok(List::<Str>::nil())
        } else {
            let v4: u64 = f16(f17(v1.clone(), v2)?);
            Ok(List::cons(f13(v1.clone(), v2, {
                let a107 = v2;
                let a108 = v4;
                nat_add(a107, a108)?
            }), f15(v3, v1, {
                let a109 = v2;
                let a110 = v4;
                nat_add(a109, a110)?
            })?))
        }
    }
}

pub fn f16(v0: u64) -> u64 {
    let a111 = v0;
    let a112 = 128u64;
    if nat_lt(a111, a112) {
        1u64
    } else {
        let a113 = v0;
        let a114 = 224u64;
        if nat_lt(a113, a114) {
            2u64
        } else {
            let a115 = v0;
            let a116 = 240u64;
            if nat_lt(a115, a116) {
                3u64
            } else {
                4u64
            }
        }
    }
}

pub fn f17(v0: Bytes, v1: u64) -> R<u64> {
    let m119 = {
        let a117 = v0;
        let a118 = v1;
        index_bytes(a117, a118)
    };
    match m119 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a164 = {
                let a140 = {
                    let a128 = {
                        let a122 = {
                            let a120 = v3;
                            let a121 = 128u8;
                            fixed_u8::bit_and(a120, a121)
                        };
                        let a123 = 128u8;
                        if equal(a122, a123) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a129 = {
                        let a126 = {
                            let a124 = v3;
                            let a125 = 64u8;
                            fixed_u8::bit_and(a124, a125)
                        };
                        let a127 = 64u8;
                        if equal(a126, a127) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a128, a129)?
                };
                let a141 = {
                    let a138 = {
                        let a132 = {
                            let a130 = v3;
                            let a131 = 32u8;
                            fixed_u8::bit_and(a130, a131)
                        };
                        let a133 = 32u8;
                        if equal(a132, a133) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a139 = {
                        let a136 = {
                            let a134 = v3;
                            let a135 = 16u8;
                            fixed_u8::bit_and(a134, a135)
                        };
                        let a137 = 16u8;
                        if equal(a136, a137) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a138, a139)?
                };
                nat_add(a140, a141)?
            };
            let a165 = {
                let a162 = {
                    let a150 = {
                        let a144 = {
                            let a142 = v3;
                            let a143 = 8u8;
                            fixed_u8::bit_and(a142, a143)
                        };
                        let a145 = 8u8;
                        if equal(a144, a145) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a151 = {
                        let a148 = {
                            let a146 = v3;
                            let a147 = 4u8;
                            fixed_u8::bit_and(a146, a147)
                        };
                        let a149 = 4u8;
                        if equal(a148, a149) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a150, a151)?
                };
                let a163 = {
                    let a160 = {
                        let a154 = {
                            let a152 = v3;
                            let a153 = 2u8;
                            fixed_u8::bit_and(a152, a153)
                        };
                        let a155 = 2u8;
                        if equal(a154, a155) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a161 = {
                        let a158 = {
                            let a156 = v3;
                            let a157 = 1u8;
                            fixed_u8::bit_and(a156, a157)
                        };
                        let a159 = 1u8;
                        if equal(a158, a159) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a160, a161)?
                };
                nat_add(a162, a163)?
            };
            nat_add(a164, a165)
        }
    }
}

pub fn run(p0: Adt0, p1: Str) -> R<bool> {
    f0(p0, p1)
}
