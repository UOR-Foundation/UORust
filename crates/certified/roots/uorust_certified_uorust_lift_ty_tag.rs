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

pub fn f0(v0: Adt0) -> R<Str> {
    let m1 = v0;
    match m1 {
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
            Ok(f1())
        }
        Adt0::C6 => {
            Ok(f1())
        }
        Adt0::C7 => {
            let a4 = {
                let a2 = List::cons(Str::lit("Pair"), List::<Str>::nil());
                let a3 = List::cons(f1(), List::cons(f1(), List::<Str>::nil()));
                append_list(a2, a3)
            };
            let a5 = Str::lit("");
            Ok(join(a4, a5))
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
            if f2(v6.clone(), Str::lit("::"))? {
                let a6 = List::cons(Str::lit("__Qualified"), List::cons(f3(f4(v6)?), List::<Str>::nil()));
                let a7 = Str::lit("");
                Ok(join(a6, a7))
            } else {
                Ok(v6)
            }
        }
        Adt0::C15(r48) => {
            let v7 = (*r48).clone();
            let a8 = List::cons(Str::lit("Option"), List::cons(f0(v7)?, List::<Str>::nil()));
            let a9 = Str::lit("");
            Ok(join(a8, a9))
        }
        Adt0::C16(r49, r50) => {
            let v8 = (*r49).clone();
            let v9 = (*r50).clone();
            let a12 = {
                let a10 = List::cons(Str::lit("Result"), List::<Str>::nil());
                let a11 = List::cons(f0(v8)?, List::cons(f0(v9)?, List::<Str>::nil()));
                append_list(a10, a11)
            };
            let a13 = Str::lit("");
            Ok(join(a12, a13))
        }
        Adt0::C17(r51) => {
            let v10 = (*r51).clone();
            let a14 = List::cons(Str::lit("List"), List::cons(f0(v10)?, List::<Str>::nil()));
            let a15 = Str::lit("");
            Ok(join(a14, a15))
        }
        Adt0::C18(v11) => {
            let a18 = List::cons(Str::lit("Tuple"), List::cons({
                let a16 = f5(v11)?;
                let a17 = Str::lit("");
                join(a16, a17)
            }, List::<Str>::nil()));
            let a19 = Str::lit("");
            Ok(join(a18, a19))
        }
        Adt0::C19(v12) => {
            let a22 = List::cons(Str::lit("Pair"), List::cons({
                let a20 = f6(v12)?;
                let a21 = Str::lit("");
                join(a20, a21)
            }, List::<Str>::nil()));
            let a23 = Str::lit("");
            Ok(join(a22, a23))
        }
        Adt0::C20(r52, r53, _) => {
            let v13 = (*r52).clone();
            let v14 = (*r53).clone();
            let a27 = {
                let a25 = {
                    let a24 = f7(v13.clone());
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
                        let a28 = f7(v14.clone());
                        length_list(a28)
                    };
                    let a30 = 0u64;
                    nat_eq(a29, a30)
                };
                bool_not(a31)
            } {
                let a34 = {
                    let a32 = List::cons(Str::lit("ListPair"), List::<Str>::nil());
                    let a33 = List::cons(f0(v13)?, List::cons(f0(v14)?, List::<Str>::nil()));
                    append_list(a32, a33)
                };
                let a35 = Str::lit("");
                Ok(join(a34, a35))
            } else {
                let a38 = {
                    let a36 = List::cons(Str::lit("ListTuple"), List::<Str>::nil());
                    let a37 = List::cons(f0(v13)?, List::cons(f0(v14)?, List::<Str>::nil()));
                    append_list(a36, a37)
                };
                let a39 = Str::lit("");
                Ok(join(a38, a39))
            }
        }
        Adt0::C21(r54, _) => {
            let v16 = (*r54).clone();
            let a40 = List::cons(Str::lit("List"), List::cons(f0(v16)?, List::<Str>::nil()));
            let a41 = Str::lit("");
            Ok(join(a40, a41))
        }
        Adt0::C22(v18, r55) => {
            let v19 = (*r55).clone();
            let a46 = {
                let a44 = List::cons(Str::lit("Fn"), List::cons({
                    let a42 = f8(v18)?;
                    let a43 = Str::lit("");
                    join(a42, a43)
                }, List::<Str>::nil()));
                let a45 = List::cons(Str::lit("To"), List::cons(f0(v19)?, List::<Str>::nil()));
                append_list(a44, a45)
            };
            let a47 = Str::lit("");
            Ok(join(a46, a47))
        }
        Adt0::C23(v20) => {
            Ok(v20)
        }
    }
}

pub fn f1() -> Str {
    Str::lit("LexLeanInt")
}

pub fn f2(v0: Str, v1: Str) -> R<bool> {
    let m56 = f9(v0, v1)?;
    match m56 {
        None => {
            Ok(false)
        }
        Some(_) => {
            Ok(true)
        }
    }
}

pub fn f3(v0: List<u64>) -> Str {
    let m58 = {
        let a57 = f10(v0);
        utf8_decode(a57)
    };
    match m58 {
        None => {
            Str::lit("")
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f4(v0: Str) -> R<List<u64>> {
    let v1: Bytes = {
        let a59 = v0;
        utf8_encode(a59)
    };
    f11({
        let a60 = v1.clone();
        length_bytes(a60)
    }, v1, 0u64)
}

pub fn f5(v0: List<Adt0>) -> R<List<Str>> {
    let m61 = v0;
    match m61.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f0(v1)?, f5(v2)?))
        }
    }
}

pub fn f6(v0: List<Adt0>) -> R<List<Str>> {
    let m62 = v0;
    match m62.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f0(v1)?, f6(v2)?))
        }
    }
}

pub fn f7(v0: Adt0) -> List<Str> {
    let m63 = v0;
    match m63 {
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
        Adt0::C15(r64) => {
            let v7 = (*r64).clone();
            f7(v7)
        }
        Adt0::C16(r65, r66) => {
            let v8 = (*r65).clone();
            let v9 = (*r66).clone();
            let v10: List<Str> = f7(v8);
            let v11: List<Str> = f12(f7(v9), v10);
            v11
        }
        Adt0::C17(r67) => {
            let v12 = (*r67).clone();
            f7(v12)
        }
        Adt0::C18(v13) => {
            let v14: List<Str> = List::<Str>::nil();
            let v15: List<Str> = f13(v13, v14);
            v15
        }
        Adt0::C19(v16) => {
            let v17: List<Str> = List::<Str>::nil();
            let v18: List<Str> = f14(v16, v17);
            v18
        }
        Adt0::C20(r68, r69, _) => {
            let v19 = (*r68).clone();
            let v20 = (*r69).clone();
            let v22: List<Str> = f7(v19);
            let v23: List<Str> = f15(f7(v20), v22);
            v23
        }
        Adt0::C21(r70, _) => {
            let v24 = (*r70).clone();
            f7(v24)
        }
        Adt0::C22(v26, r71) => {
            let v27 = (*r71).clone();
            let v28: List<Str> = f7(v27);
            let v29: List<Str> = f16(v26, v28);
            v29
        }
        Adt0::C23(v30) => {
            f17(List::cons(v30, List::<Str>::nil()), List::<Str>::nil())
        }
    }
}

pub fn f8(v0: List<Adt0>) -> R<List<Str>> {
    let m72 = v0;
    match m72.uncons() {
        None => {
            Ok(List::<Str>::nil())
        }
        Some((v1, v2)) => {
            Ok(List::cons(f0(v1)?, f8(v2)?))
        }
    }
}

pub fn f9(v0: Str, v1: Str) -> R<Option<u64>> {
    let v2: Bytes = {
        let a73 = v0;
        utf8_encode(a73)
    };
    f18({
        let a75 = {
            let a74 = v2.clone();
            length_bytes(a74)
        };
        let a76 = 1u64;
        nat_add(a75, a76)?
    }, v2, {
        let a77 = v1;
        utf8_encode(a77)
    }, 0u64)
}

pub fn f10(v0: List<u64>) -> Bytes {
    let m78 = v0;
    match m78.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, v2)) => {
            let a87 = {
                let a85 = f19({
                    let a79 = v1;
                    let a80 = 16u64;
                    let a81 = 0u64;
                    nat_quot(a79, a80, a81)
                });
                let a86 = f19({
                    let a82 = v1;
                    let a83 = 16u64;
                    let a84 = 0u64;
                    nat_rem(a82, a83, a84)
                });
                append_bytes(a85, a86)
            };
            let a88 = f10(v2);
            append_bytes(a87, a88)
        }
    }
}

pub fn f11(v0: u64, v1: Bytes, v2: u64) -> R<List<u64>> {
    let m89 = v0;
    if m89 == 0 {
        Ok(List::<u64>::nil())
    } else {
        let v3 = m89 - 1;
        let m92 = {
            let a90 = v1.clone();
            let a91 = v2;
            index_bytes(a90, a91)
        };
        match m92 {
            None => {
                Ok(List::<u64>::nil())
            }
            Some(v4) => {
                Ok(List::cons({
                    let v5: u8 = v4;
                    let a137 = {
                        let a113 = {
                            let a101 = {
                                let a95 = {
                                    let a93 = v5;
                                    let a94 = 128u8;
                                    fixed_u8::bit_and(a93, a94)
                                };
                                let a96 = 128u8;
                                if equal(a95, a96) {
                                    128u64
                                } else {
                                    0u64
                                }
                            };
                            let a102 = {
                                let a99 = {
                                    let a97 = v5;
                                    let a98 = 64u8;
                                    fixed_u8::bit_and(a97, a98)
                                };
                                let a100 = 64u8;
                                if equal(a99, a100) {
                                    64u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a101, a102)?
                        };
                        let a114 = {
                            let a111 = {
                                let a105 = {
                                    let a103 = v5;
                                    let a104 = 32u8;
                                    fixed_u8::bit_and(a103, a104)
                                };
                                let a106 = 32u8;
                                if equal(a105, a106) {
                                    32u64
                                } else {
                                    0u64
                                }
                            };
                            let a112 = {
                                let a109 = {
                                    let a107 = v5;
                                    let a108 = 16u8;
                                    fixed_u8::bit_and(a107, a108)
                                };
                                let a110 = 16u8;
                                if equal(a109, a110) {
                                    16u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a111, a112)?
                        };
                        nat_add(a113, a114)?
                    };
                    let a138 = {
                        let a135 = {
                            let a123 = {
                                let a117 = {
                                    let a115 = v5;
                                    let a116 = 8u8;
                                    fixed_u8::bit_and(a115, a116)
                                };
                                let a118 = 8u8;
                                if equal(a117, a118) {
                                    8u64
                                } else {
                                    0u64
                                }
                            };
                            let a124 = {
                                let a121 = {
                                    let a119 = v5;
                                    let a120 = 4u8;
                                    fixed_u8::bit_and(a119, a120)
                                };
                                let a122 = 4u8;
                                if equal(a121, a122) {
                                    4u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a123, a124)?
                        };
                        let a136 = {
                            let a133 = {
                                let a127 = {
                                    let a125 = v5;
                                    let a126 = 2u8;
                                    fixed_u8::bit_and(a125, a126)
                                };
                                let a128 = 2u8;
                                if equal(a127, a128) {
                                    2u64
                                } else {
                                    0u64
                                }
                            };
                            let a134 = {
                                let a131 = {
                                    let a129 = v5;
                                    let a130 = 1u8;
                                    fixed_u8::bit_and(a129, a130)
                                };
                                let a132 = 1u8;
                                if equal(a131, a132) {
                                    1u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a133, a134)?
                        };
                        nat_add(a135, a136)?
                    };
                    nat_add(a137, a138)?
                }, f11(v3, v1, {
                    let a139 = v2;
                    let a140 = 1u64;
                    nat_add(a139, a140)?
                })?))
            }
        }
    }
}

pub fn f12(p143: List<Str>, p144: List<Str>) -> List<Str> {
    let m142 = (p143, p144);
    {
        let mut m142 = m142;
        loop {
            let step = {
                let (v0, v1) = m142;
                let m141 = v0;
                match m141.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f20(v1, v2)))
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

pub fn f13(p147: List<Adt0>, p148: List<Str>) -> List<Str> {
    let m146 = (p147, p148);
    {
        let mut m146 = m146;
        loop {
            let step = {
                let (v0, v1) = m146;
                let m145 = v0;
                match m145.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f21(f7(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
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

pub fn f14(p151: List<Adt0>, p152: List<Str>) -> List<Str> {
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
                        let v4: List<Str> = f22(f7(v2), v1);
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

pub fn f15(p155: List<Str>, p156: List<Str>) -> List<Str> {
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
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f23(v1, v2)))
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

pub fn f16(p159: List<Adt0>, p160: List<Str>) -> List<Str> {
    let m158 = (p159, p160);
    {
        let mut m158 = m158;
        loop {
            let step = {
                let (v0, v1) = m158;
                let m157 = v0;
                match m157.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        let v4: List<Str> = f24(f7(v2), v1);
                        Ok::<(List<Adt0>, List<Str>), List<Str>>((v3, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m158 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f17(p163: List<Str>, p164: List<Str>) -> List<Str> {
    let m162 = (p163, p164);
    {
        let mut m162 = m162;
        loop {
            let step = {
                let (v0, v1) = m162;
                let m161 = v0;
                match m161.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f25(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m162 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f18(p175: u64, v1: Bytes, v2: Bytes, p176: u64) -> R<Option<u64>> {
    let m174 = (p175, p176);
    {
        let mut m174 = m174;
        loop {
            let step = {
                let (v0, v3) = m174;
                let m165 = v0;
                if m165 == 0 {
                    Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                } else {
                    let v4 = m165 - 1;
                    let a170 = {
                        let a166 = v1.clone();
                        length_bytes(a166)
                    };
                    let a171 = {
                        let a168 = v3;
                        let a169 = {
                            let a167 = v2.clone();
                            length_bytes(a167)
                        };
                        nat_add(a168, a169)?
                    };
                    if nat_lt(a170, a171) {
                        Err::<(u64, u64), R<Option<u64>>>(Ok(None::<u64>))
                    } else {
                        if f26(v1.clone(), v3, v2.clone()) {
                            Err::<(u64, u64), R<Option<u64>>>(Ok(Some(v3)))
                        } else {
                            Ok::<(u64, u64), R<Option<u64>>>((v4, {
                                let a172 = v3;
                                let a173 = 1u64;
                                nat_add(a172, a173)?
                            }))
                        }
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

pub fn f19(v0: u64) -> Bytes {
    let m180 = {
        let a177 = Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]);
        let a178 = v0;
        let a179 = 1u64;
        slice_bytes(a177, a178, a179)
    };
    match m180 {
        None => {
            Bytes::lit(&[])
        }
        Some(v1) => {
            v1
        }
    }
}

pub fn f20(v0: List<Str>, v1: Str) -> List<Str> {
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
                    List::cons(v2, f20(v3, v1))
                }
            }
        }
    }
}

pub fn f21(p189: List<Str>, p190: List<Str>) -> List<Str> {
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
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f27(v1, v2)))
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

pub fn f22(p193: List<Str>, p194: List<Str>) -> List<Str> {
    let m192 = (p193, p194);
    {
        let mut m192 = m192;
        loop {
            let step = {
                let (v0, v1) = m192;
                let m191 = v0;
                match m191.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f28(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m192 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f23(v0: List<Str>, v1: Str) -> List<Str> {
    let m195 = v0;
    match m195.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a196 = v1.clone();
            let a197 = v2.clone();
            if equal(a196, a197) {
                List::cons(v2, v3)
            } else {
                let m200 = {
                    let a198 = v1.clone();
                    let a199 = v2.clone();
                    compare(a198, a199)
                };
                if match m200 {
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
                    List::cons(v2, f23(v3, v1))
                }
            }
        }
    }
}

pub fn f24(p203: List<Str>, p204: List<Str>) -> List<Str> {
    let m202 = (p203, p204);
    {
        let mut m202 = m202;
        loop {
            let step = {
                let (v0, v1) = m202;
                let m201 = v0;
                match m201.uncons() {
                    None => {
                        Err::<(List<Str>, List<Str>), List<Str>>(v1)
                    }
                    Some((v2, v3)) => {
                        Ok::<(List<Str>, List<Str>), List<Str>>((v3, f29(v1, v2)))
                    }
                }
            };
            match step {
                Ok(next) => { m202 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f25(v0: List<Str>, v1: Str) -> List<Str> {
    let m205 = v0;
    match m205.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a206 = v1.clone();
            let a207 = v2.clone();
            if equal(a206, a207) {
                List::cons(v2, v3)
            } else {
                let m210 = {
                    let a208 = v1.clone();
                    let a209 = v2.clone();
                    compare(a208, a209)
                };
                if match m210 {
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

pub fn f26(v0: Bytes, v1: u64, v2: Bytes) -> bool {
    let m215 = {
        let a212 = v0;
        let a213 = v1;
        let a214 = {
            let a211 = v2.clone();
            length_bytes(a211)
        };
        slice_bytes(a212, a213, a214)
    };
    match m215 {
        None => {
            false
        }
        Some(v3) => {
            let a216 = v3;
            let a217 = v2;
            equal(a216, a217)
        }
    }
}

pub fn f27(v0: List<Str>, v1: Str) -> List<Str> {
    let m218 = v0;
    match m218.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a219 = v1.clone();
            let a220 = v2.clone();
            if equal(a219, a220) {
                List::cons(v2, v3)
            } else {
                let m223 = {
                    let a221 = v1.clone();
                    let a222 = v2.clone();
                    compare(a221, a222)
                };
                if match m223 {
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

pub fn f28(v0: List<Str>, v1: Str) -> List<Str> {
    let m224 = v0;
    match m224.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a225 = v1.clone();
            let a226 = v2.clone();
            if equal(a225, a226) {
                List::cons(v2, v3)
            } else {
                let m229 = {
                    let a227 = v1.clone();
                    let a228 = v2.clone();
                    compare(a227, a228)
                };
                if match m229 {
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
                    List::cons(v2, f28(v3, v1))
                }
            }
        }
    }
}

pub fn f29(v0: List<Str>, v1: Str) -> List<Str> {
    let m230 = v0;
    match m230.uncons() {
        None => {
            List::cons(v1, List::<Str>::nil())
        }
        Some((v2, v3)) => {
            let a231 = v1.clone();
            let a232 = v2.clone();
            if equal(a231, a232) {
                List::cons(v2, v3)
            } else {
                let m235 = {
                    let a233 = v1.clone();
                    let a234 = v2.clone();
                    compare(a233, a234)
                };
                if match m235 {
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
                    List::cons(v2, f29(v3, v1))
                }
            }
        }
    }
}

pub fn run(p0: Adt0) -> R<Str> {
    f0(p0)
}
