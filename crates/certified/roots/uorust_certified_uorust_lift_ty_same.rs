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

pub fn f0(v0: Adt0, v1: Adt0) -> R<bool> {
    let a1 = f1(v0)?;
    let a2 = f1(v1)?;
    Ok(equal(a1, a2))
}

pub fn f1(v0: Adt0) -> R<Str> {
    let m3 = v0;
    match m3 {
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
            let a4 = List::cons(f2(), List::cons(Str::lit("::ParseIntError"), List::<Str>::nil()));
            let a5 = Str::lit("");
            Ok(join(a4, a5))
        }
        Adt0::C13 => {
            let a6 = List::cons(f2(), List::cons(Str::lit("::FilePath"), List::<Str>::nil()));
            let a7 = Str::lit("");
            Ok(join(a6, a7))
        }
        Adt0::C14(v6) => {
            Ok(v6)
        }
        Adt0::C15(r52) => {
            let v7 = (*r52).clone();
            let a10 = {
                let a8 = List::cons(Str::lit("(Option "), List::<Str>::nil());
                let a9 = List::cons(f1(v7)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a8, a9)
            };
            let a11 = Str::lit("");
            Ok(join(a10, a11))
        }
        Adt0::C16(r53, r54) => {
            let v8 = (*r53).clone();
            let v9 = (*r54).clone();
            let a14 = {
                let a12 = List::cons(Str::lit("(Result "), List::cons(f1(v8)?, List::<Str>::nil()));
                let a13 = List::cons(Str::lit(" "), List::cons(f1(v9)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a12, a13)
            };
            let a15 = Str::lit("");
            Ok(join(a14, a15))
        }
        Adt0::C17(r55) => {
            let v10 = (*r55).clone();
            let a18 = {
                let a16 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a17 = List::cons(f1(v10)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a16, a17)
            };
            let a19 = Str::lit("");
            Ok(join(a18, a19))
        }
        Adt0::C18(v11) => {
            let a22 = List::cons(Str::lit("Tuple"), List::cons({
                let a20 = f3(v11)?;
                let a21 = Str::lit("");
                join(a20, a21)
            }, List::<Str>::nil()));
            let a23 = Str::lit("");
            Ok(join(a22, a23))
        }
        Adt0::C19(v12) => {
            Ok(f4(f5(v12)?))
        }
        Adt0::C20(r56, r57, _) => {
            let v13 = (*r56).clone();
            let v14 = (*r57).clone();
            let a27 = {
                let a25 = {
                    let a24 = f6(v13.clone());
                    length_list(a24)
                };
                let a26 = 0u64;
                nat_eq(a25, a26)
            };
            if if bool_not(a27) {
                true
            } else {
                let a31 = {
                    let a29 = {
                        let a28 = f6(v14.clone());
                        length_list(a28)
                    };
                    let a30 = 0u64;
                    nat_eq(a29, a30)
                };
                bool_not(a31)
            } {
                let a34 = {
                    let a32 = List::cons(Str::lit("(List ("), List::cons(f1(v13)?, List::<Str>::nil()));
                    let a33 = List::cons(Str::lit(" * "), List::cons(f1(v14)?, List::cons(Str::lit("))"), List::<Str>::nil())));
                    append_list(a32, a33)
                };
                let a35 = Str::lit("");
                Ok(join(a34, a35))
            } else {
                let a38 = {
                    let a36 = List::cons(Str::lit("(List Tuple"), List::cons(f7(v13)?, List::<Str>::nil()));
                    let a37 = List::cons(f7(v14)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                    append_list(a36, a37)
                };
                let a39 = Str::lit("");
                Ok(join(a38, a39))
            }
        }
        Adt0::C21(r58, _) => {
            let v16 = (*r58).clone();
            let a42 = {
                let a40 = List::cons(Str::lit("(List "), List::<Str>::nil());
                let a41 = List::cons(f1(v16)?, List::cons(Str::lit(")"), List::<Str>::nil()));
                append_list(a40, a41)
            };
            let a43 = Str::lit("");
            Ok(join(a42, a43))
        }
        Adt0::C22(v18, r59) => {
            let v19 = (*r59).clone();
            let a48 = {
                let a46 = List::cons(Str::lit("(Fn ("), List::cons({
                    let a44 = f8(v18)?;
                    let a45 = Str::lit(" ");
                    join(a44, a45)
                }, List::<Str>::nil()));
                let a47 = List::cons(Str::lit(") "), List::cons(f1(v19)?, List::cons(Str::lit(")"), List::<Str>::nil())));
                append_list(a46, a47)
            };
            let a49 = Str::lit("");
            Ok(join(a48, a49))
        }
        Adt0::C23(v20) => {
            let a50 = List::cons(Str::lit("'"), List::cons(v20, List::<Str>::nil()));
            let a51 = Str::lit("");
            Ok(join(a50, a51))
        }
    }
}

pub fn f2() -> Str {
    Str::lit("Prelude")
}

pub fn f3(v0: List<Adt0>) -> R<List<Str>> {
    let m60 = v0;
    match m60.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f3(v2)?))
        }
    }
}

pub fn f4(v0: List<Str>) -> Str {
    let m61 = v0;
    match m61.uncons() {
        None => {
            Str::lit("Unit")
        }
        Some((v1, v2)) => {
            let m62 = v2.clone();
            match m62.uncons() {
                None => {
                    v1
                }
                Some((_, _)) => {
                    let a65 = {
                        let a63 = List::cons(Str::lit("("), List::cons(v1, List::<Str>::nil()));
                        let a64 = List::cons(Str::lit(" * "), List::cons(f4(v2), List::cons(Str::lit(")"), List::<Str>::nil())));
                        append_list(a63, a64)
                    };
                    let a66 = Str::lit("");
                    join(a65, a66)
                }
            }
        }
    }
}

pub fn f5(v0: List<Adt0>) -> R<List<Str>> {
    let m67 = v0;
    match m67.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f1(v1)?, f5(v2)?))
        }
    }
}

pub fn f6(v0: Adt0) -> List<Str> {
    let m68 = v0;
    match m68 {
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
        Adt0::C15(r69) => {
            let v7 = (*r69).clone();
            f6(v7)
        }
        Adt0::C16(r70, r71) => {
            let v8 = (*r70).clone();
            let v9 = (*r71).clone();
            let v10: List<Str> = f6(v8);
            let v11: List<Str> = f9(f6(v9), v10);
            v11
        }
        Adt0::C17(r72) => {
            let v12 = (*r72).clone();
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
        Adt0::C20(r73, r74, _) => {
            let v19 = (*r73).clone();
            let v20 = (*r74).clone();
            let v22: List<Str> = f6(v19);
            let v23: List<Str> = f12(f6(v20), v22);
            v23
        }
        Adt0::C21(r75, _) => {
            let v24 = (*r75).clone();
            f6(v24)
        }
        Adt0::C22(v26, r76) => {
            let v27 = (*r76).clone();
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
    let m77 = v0;
    match m77 {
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
            let a80 = {
                let a78 = List::cons(Str::lit("Pair"), List::<Str>::nil());
                let a79 = List::cons(f15(), List::cons(f15(), List::<Str>::nil()));
                append_list(a78, a79)
            };
            let a81 = Str::lit("");
            Ok(join(a80, a81))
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
                let a82 = List::cons(Str::lit("__Qualified"), List::cons(f17(f18(v6)?), List::<Str>::nil()));
                let a83 = Str::lit("");
                Ok(join(a82, a83))
            } else {
                Ok(v6)
            }
        }
        Adt0::C15(r124) => {
            let v7 = (*r124).clone();
            let a84 = List::cons(Str::lit("Option"), List::cons(f7(v7)?, List::<Str>::nil()));
            let a85 = Str::lit("");
            Ok(join(a84, a85))
        }
        Adt0::C16(r125, r126) => {
            let v8 = (*r125).clone();
            let v9 = (*r126).clone();
            let a88 = {
                let a86 = List::cons(Str::lit("Result"), List::<Str>::nil());
                let a87 = List::cons(f7(v8)?, List::cons(f7(v9)?, List::<Str>::nil()));
                append_list(a86, a87)
            };
            let a89 = Str::lit("");
            Ok(join(a88, a89))
        }
        Adt0::C17(r127) => {
            let v10 = (*r127).clone();
            let a90 = List::cons(Str::lit("List"), List::cons(f7(v10)?, List::<Str>::nil()));
            let a91 = Str::lit("");
            Ok(join(a90, a91))
        }
        Adt0::C18(v11) => {
            let a94 = List::cons(Str::lit("Tuple"), List::cons({
                let a92 = f19(v11)?;
                let a93 = Str::lit("");
                join(a92, a93)
            }, List::<Str>::nil()));
            let a95 = Str::lit("");
            Ok(join(a94, a95))
        }
        Adt0::C19(v12) => {
            let a98 = List::cons(Str::lit("Pair"), List::cons({
                let a96 = f20(v12)?;
                let a97 = Str::lit("");
                join(a96, a97)
            }, List::<Str>::nil()));
            let a99 = Str::lit("");
            Ok(join(a98, a99))
        }
        Adt0::C20(r128, r129, _) => {
            let v13 = (*r128).clone();
            let v14 = (*r129).clone();
            let a103 = {
                let a101 = {
                    let a100 = f6(v13.clone());
                    length_list(a100)
                };
                let a102 = 0u64;
                nat_eq(a101, a102)
            };
            if if bool_not(a103) {
                true
            } else {
                let a107 = {
                    let a105 = {
                        let a104 = f6(v14.clone());
                        length_list(a104)
                    };
                    let a106 = 0u64;
                    nat_eq(a105, a106)
                };
                bool_not(a107)
            } {
                let a110 = {
                    let a108 = List::cons(Str::lit("ListPair"), List::<Str>::nil());
                    let a109 = List::cons(f7(v13)?, List::cons(f7(v14)?, List::<Str>::nil()));
                    append_list(a108, a109)
                };
                let a111 = Str::lit("");
                Ok(join(a110, a111))
            } else {
                let a114 = {
                    let a112 = List::cons(Str::lit("ListTuple"), List::<Str>::nil());
                    let a113 = List::cons(f7(v13)?, List::cons(f7(v14)?, List::<Str>::nil()));
                    append_list(a112, a113)
                };
                let a115 = Str::lit("");
                Ok(join(a114, a115))
            }
        }
        Adt0::C21(r130, _) => {
            let v16 = (*r130).clone();
            let a116 = List::cons(Str::lit("List"), List::cons(f7(v16)?, List::<Str>::nil()));
            let a117 = Str::lit("");
            Ok(join(a116, a117))
        }
        Adt0::C22(v18, r131) => {
            let v19 = (*r131).clone();
            let a122 = {
                let a120 = List::cons(Str::lit("Fn"), List::cons({
                    let a118 = f21(v18)?;
                    let a119 = Str::lit("");
                    join(a118, a119)
                }, List::<Str>::nil()));
                let a121 = List::cons(Str::lit("To"), List::cons(f7(v19)?, List::<Str>::nil()));
                append_list(a120, a121)
            };
            let a123 = Str::lit("");
            Ok(join(a122, a123))
        }
        Adt0::C23(v20) => {
            Ok(v20)
        }
    }
}

pub fn f8(v0: List<Adt0>) -> R<List<Str>> {
    let m132 = v0;
    match m132.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f1(v1)?, f8(v2)?))
        }
    }
}

pub fn f9(p135: List<Str>, p136: List<Str>) -> List<Str> {
    let m134 = (p135, p136);
    {
        let mut m134 = m134;
        loop {
            let step = {
                let (v0, v1) = m134;
                let m133 = v0;
                match m133.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f22(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m134 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f10(p139: List<Adt0>, p140: List<Str>) -> List<Str> {
    let m138 = (p139, p140);
    {
        let mut m138 = m138;
        loop {
            let step = {
                let (v0, v1) = m138;
                let m137 = v0;
                match m137.uncons() {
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
                Ok(next) => { m138 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f11(p143: List<Adt0>, p144: List<Str>) -> List<Str> {
    let m142 = (p143, p144);
    {
        let mut m142 = m142;
        loop {
            let step = {
                let (v0, v1) = m142;
                let m141 = v0;
                match m141.uncons() {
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
                Ok(next) => { m142 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f12(p147: List<Str>, p148: List<Str>) -> List<Str> {
    let m146 = (p147, p148);
    {
        let mut m146 = m146;
        loop {
            let step = {
                let (v0, v1) = m146;
                let m145 = v0;
                match m145.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f25(v1, v2)))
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

pub fn f13(p151: List<Adt0>, p152: List<Str>) -> List<Str> {
    let m150 = (p151, p152);
    {
        let mut m150 = m150;
        loop {
            let step = {
                let (v0, v1) = m150;
                let m149 = v0;
                match m149.uncons() {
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
                Ok(next) => { m150 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f14(p155: List<Str>, p156: List<Str>) -> List<Str> {
    let m154 = (p155, p156);
    {
        let mut m154 = m154;
        loop {
            let step = {
                let (v0, v1) = m154;
                let m153 = v0;
                match m153.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f27(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m154 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f15() -> Str {
    Str::lit("LexLeanInt")
}

pub fn f16(v0: Str, v1: Str) -> R<bool> {
    let m157 = f28(v0, v1)?;
    match m157 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f17(v0: List<u64>) -> Str {
    let m159 = {
        let a158 = f29(v0);
        utf8_decode(a158)
    };
    match m159 {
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
        let a160 = v0;
        utf8_encode(a160)
    };
    f30({
        let a161 = v1.clone();
        length_bytes(a161)
    }, v1, 0u64)
}

pub fn f19(v0: List<Adt0>) -> R<List<Str>> {
    let m162 = v0;
    match m162.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f19(v2)?))
        }
    }
}

pub fn f20(v0: List<Adt0>) -> R<List<Str>> {
    let m163 = v0;
    match m163.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f20(v2)?))
        }
    }
}

pub fn f21(v0: List<Adt0>) -> R<List<Str>> {
    let m164 = v0;
    match m164.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f7(v1)?, f21(v2)?))
        }
    }
}

pub fn f22(v0: List<Str>, v1: Str) -> List<Str> {
    let m165 = v0;
    match m165.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a166 = v1.clone();
            let a167 = v2.clone();
            if equal(a166, a167) {
                List::cons(v2, v3)
            } else {
                let m170 = {
                    let a168 = v1.clone();
                    let a169 = v2.clone();
                    compare(a168, a169)
                };
                if match m170 {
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

pub fn f23(p173: List<Str>, p174: List<Str>) -> List<Str> {
    let m172 = (p173, p174);
    {
        let mut m172 = m172;
        loop {
            let step = {
                let (v0, v1) = m172;
                let m171 = v0;
                match m171.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f31(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m172 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f24(p177: List<Str>, p178: List<Str>) -> List<Str> {
    let m176 = (p177, p178);
    {
        let mut m176 = m176;
        loop {
            let step = {
                let (v0, v1) = m176;
                let m175 = v0;
                match m175.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f32(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m176 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f25(v0: List<Str>, v1: Str) -> List<Str> {
    let m179 = v0;
    match m179.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a180 = v1.clone();
            let a181 = v2.clone();
            if equal(a180, a181) {
                List::cons(v2, v3)
            } else {
                let m184 = {
                    let a182 = v1.clone();
                    let a183 = v2.clone();
                    compare(a182, a183)
                };
                if match m184 {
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

pub fn f26(p187: List<Str>, p188: List<Str>) -> List<Str> {
    let m186 = (p187, p188);
    {
        let mut m186 = m186;
        loop {
            let step = {
                let (v0, v1) = m186;
                let m185 = v0;
                match m185.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f33(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m186 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f27(v0: List<Str>, v1: Str) -> List<Str> {
    let m189 = v0;
    match m189.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a190 = v1.clone();
            let a191 = v2.clone();
            if equal(a190, a191) {
                List::cons(v2, v3)
            } else {
                let m194 = {
                    let a192 = v1.clone();
                    let a193 = v2.clone();
                    compare(a192, a193)
                };
                if match m194 {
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
        let a195 = v0;
        utf8_encode(a195)
    };
    f34({
        let a197 = {
            let a196 = v2.clone();
            length_bytes(a196)
        };
        let a198 = 1u64;
        nat_add(a197, a198)?
    }, v2, {
        let a199 = v1;
        utf8_encode(a199)
    }, 0u64)
}

pub fn f29(v0: List<u64>) -> Bytes {
    let m200 = v0;
    match m200.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, v2)) => {
            let a209 = {
                let a207 = f35({
                    let a201 = v1;
                    let a202 = 16u64;
                    let a203 = 0u64;
                    nat_quot(a201, a202, a203)
                });
                let a208 = f35({
                    let a204 = v1;
                    let a205 = 16u64;
                    let a206 = 0u64;
                    nat_rem(a204, a205, a206)
                });
                append_bytes(a207, a208)
            };
            let a210 = f29(v2);
            append_bytes(a209, a210)
        }
    }
}

pub fn f30(v0: u64, v1: Bytes, v2: u64) -> R<List<u64>> {
    let m211 = v0;
    if m211 == 0 {
        Ok(List::<u64>::nil())
    } else {
        let v3 = m211 - 1;
        let m214 = {
            let a212 = v1.clone();
            let a213 = v2;
            index_bytes(a212, a213)
        };
        match m214 {
            None => {
                Ok(List::<u64>::nil())
            }
            Some(v4) => {
                Ok(List::cons({
                    let v5: u8 = v4;
                    let a259 = {
                        let a235 = {
                            let a223 = {
                                let a217 = {
                                    let a215 = v5;
                                    let a216 = 128u8;
                                    fixed_u8::bit_and(a215, a216)
                                };
                                let a218 = 128u8;
                                if equal(a217, a218) {
                                    128u64
                                } else {
                                    0u64
                                }
                            };
                            let a224 = {
                                let a221 = {
                                    let a219 = v5;
                                    let a220 = 64u8;
                                    fixed_u8::bit_and(a219, a220)
                                };
                                let a222 = 64u8;
                                if equal(a221, a222) {
                                    64u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a223, a224)?
                        };
                        let a236 = {
                            let a233 = {
                                let a227 = {
                                    let a225 = v5;
                                    let a226 = 32u8;
                                    fixed_u8::bit_and(a225, a226)
                                };
                                let a228 = 32u8;
                                if equal(a227, a228) {
                                    32u64
                                } else {
                                    0u64
                                }
                            };
                            let a234 = {
                                let a231 = {
                                    let a229 = v5;
                                    let a230 = 16u8;
                                    fixed_u8::bit_and(a229, a230)
                                };
                                let a232 = 16u8;
                                if equal(a231, a232) {
                                    16u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a233, a234)?
                        };
                        nat_add(a235, a236)?
                    };
                    let a260 = {
                        let a257 = {
                            let a245 = {
                                let a239 = {
                                    let a237 = v5;
                                    let a238 = 8u8;
                                    fixed_u8::bit_and(a237, a238)
                                };
                                let a240 = 8u8;
                                if equal(a239, a240) {
                                    8u64
                                } else {
                                    0u64
                                }
                            };
                            let a246 = {
                                let a243 = {
                                    let a241 = v5;
                                    let a242 = 4u8;
                                    fixed_u8::bit_and(a241, a242)
                                };
                                let a244 = 4u8;
                                if equal(a243, a244) {
                                    4u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a245, a246)?
                        };
                        let a258 = {
                            let a255 = {
                                let a249 = {
                                    let a247 = v5;
                                    let a248 = 2u8;
                                    fixed_u8::bit_and(a247, a248)
                                };
                                let a250 = 2u8;
                                if equal(a249, a250) {
                                    2u64
                                } else {
                                    0u64
                                }
                            };
                            let a256 = {
                                let a253 = {
                                    let a251 = v5;
                                    let a252 = 1u8;
                                    fixed_u8::bit_and(a251, a252)
                                };
                                let a254 = 1u8;
                                if equal(a253, a254) {
                                    1u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a255, a256)?
                        };
                        nat_add(a257, a258)?
                    };
                    nat_add(a259, a260)?
                }, f30(v3, v1, {
                    let a261 = v2;
                    let a262 = 1u64;
                    nat_add(a261, a262)?
                })?))
            }
        }
    }
}

pub fn f31(v0: List<Str>, v1: Str) -> List<Str> {
    let m263 = v0;
    match m263.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a264 = v1.clone();
            let a265 = v2.clone();
            if equal(a264, a265) {
                List::cons(v2, v3)
            } else {
                let m268 = {
                    let a266 = v1.clone();
                    let a267 = v2.clone();
                    compare(a266, a267)
                };
                if match m268 {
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
    let m269 = v0;
    match m269.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a270 = v1.clone();
            let a271 = v2.clone();
            if equal(a270, a271) {
                List::cons(v2, v3)
            } else {
                let m274 = {
                    let a272 = v1.clone();
                    let a273 = v2.clone();
                    compare(a272, a273)
                };
                if match m274 {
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
    let m275 = v0;
    match m275.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a276 = v1.clone();
            let a277 = v2.clone();
            if equal(a276, a277) {
                List::cons(v2, v3)
            } else {
                let m280 = {
                    let a278 = v1.clone();
                    let a279 = v2.clone();
                    compare(a278, a279)
                };
                if match m280 {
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

pub fn f34(p291: u64, v1: Bytes, v2: Bytes, p292: u64) -> R<Option<u64>> {
    let m290 = (p291, p292);
    {
        let mut m290 = m290;
        loop {
            let step = {
                let (v0, v3) = m290;
                let m281 = v0;
                if m281 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m281 - 1;
                    let a286 = {
                        let a282 = v1.clone();
                        length_bytes(a282)
                    };
                    let a287 = {
                        let a284 = v3;
                        let a285 = {
                            let a283 = v2.clone();
                            length_bytes(a283)
                        };
                        nat_add(a284, a285)?
                    };
                    if nat_lt(a286, a287) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f36(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a288 = v3;
                                let a289 = 1u64;
                                nat_add(a288, a289)?
                            }))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m290 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f35(v0: u64) -> Bytes {
    let m296 = {
        let a293 = Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]);
        let a294 = v0;
        let a295 = 1u64;
        slice_bytes(a293, a294, a295)
    };
    match m296 {
        None => {
            Bytes::lit(&[])
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f36(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m301 = {
        let a298 = v0;
        let a299 = v1;
        let a300 = {
            let a297 = v2.clone();
            length_bytes(a297)
        };
        slice_bytes(a298, a299, a300)
    };
    match m301 {
        None => {
            false
        }
        Some(v3) => {
            let a302 = v3;
            let a303 = v2;
            equal(a302, a303)
        }
    }
}

pub fn run(p0: Adt0, p1: Adt0) -> R<bool> {
    f0(p0, p1)
}
