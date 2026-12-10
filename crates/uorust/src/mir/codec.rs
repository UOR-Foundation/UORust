//! Width-derived boundaries between mathematical source integers and native words.
use std::collections::BTreeSet;

use crate::lex::{Decl, Expr};
use crate::lift::Ty;

pub(super) struct Converted {
    pub(super) value: String,
    /// Ordered range obligations. Later checks use the bounds established
    /// by earlier ones; every check belongs to the same native candidate.
    pub(super) valid: Vec<String>,
    pub(super) declarations: Vec<Decl>,
}

/// A stable generated binding outside the declaration namespace.
pub(super) fn binding(base: &str, reserved: &BTreeSet<String>) -> String {
    (0..)
        .map(|i| {
            if i == 0 {
                base.into()
            } else {
                format!("{base}{i}")
            }
        })
        .find(|name| !reserved.contains(name))
        .expect("a finite namespace")
}

/// Decode a native bit pattern into SDK Int64 using only total fixed-width
/// bit operations. Balanced composition keeps the semantic JSON depth bounded.
fn signed_source(value: &str, bits: u32, reserved: &BTreeSet<String>) -> Converted {
    let raw = binding("raw", reserved);
    let word = binding("codecWord", reserved);
    let modulus = super::int::pow2(bits);
    let half = super::int::pow2(bits - 1);
    let mut parts = vec![if bits < 64 {
        format!("(if ({word} <? {half}) then (0 : Int64) else (-{modulus} : Int64))")
    } else {
        "(0 : Int64)".into()
    }];
    for bit in 0..bits {
        let divisor = super::int::pow2(bit);
        let mask = if bit == 63 {
            i64::MIN.to_string()
        } else {
            (1u64 << bit).to_string()
        };
        parts.push(format!("(if ((prim remainder (prim quotient {word} {divisor} 0 : Nat) 2 0 : Nat) =? 0) then (0 : Int64) else ({mask} : Int64))"));
    }
    while parts.len() > 1 {
        parts = parts
            .chunks(2)
            .map(|pair| match pair {
                [a, b] => format!("(prim bit_or {a} {b} : Int64)"),
                [a] => a.clone(),
                _ => unreachable!(),
            })
            .collect();
    }
    let body = format!(
        "(let {word} : Nat := (prim remainder {raw} {modulus} 0 : Nat); {})",
        parts[0]
    );
    let name = format!(
        "mirSignedSource{}",
        crate::project::sha(format!("{bits}\0{body}").as_bytes())
    );
    Converted {
        value: format!("({name} {value})"),
        valid: Vec::new(),
        declarations: vec![Decl::Definition {
            name,
            type_parameters: Vec::new(),
            parameters: vec![(raw, "Nat".into())],
            result: "Int64".into(),
            body: Expr::Flat(body),
            axioms: vec!["Quot.sound".into(), "propext".into()],
            recursive: None,
            termination: None,
            mutual: None,
        }],
    }
}

/// Decode the mathematical value without adding a global prelude dependency.
/// The balanced bit fold is content-bound to this exact width and body.
fn mathematical_source(value: &str, bits: u32, reserved: &BTreeSet<String>) -> Converted {
    let raw = binding("codecRaw", reserved);
    let word = binding("codecBits", reserved);
    let modulus = super::int::pow2(bits);
    let mut parts: Vec<String> = (0..bits).map(|bit| {
        let divisor = super::int::pow2(bit);
        let weight = if bit + 1 == bits { format!("-{divisor}") } else { divisor.clone() };
        format!("(if ((prim remainder (prim quotient {word} {divisor} 0 : Nat) 2 0 : Nat) =? 0) then (0 : Int) else ({weight} : Int))")
    }).collect();
    while parts.len() > 1 {
        parts = parts
            .chunks(2)
            .map(|pair| match pair {
                [a, b] => format!("(prim subtract {a} (prim negate {b} : Int) : Int)"),
                [a] => a.clone(),
                _ => unreachable!(),
            })
            .collect();
    }
    let body = format!(
        "(let {word} : Nat := (prim remainder {raw} {modulus} 0 : Nat); {})",
        parts[0]
    );
    let name = format!(
        "mirMathematicalSource{}",
        crate::project::sha(format!("{bits}\\0{body}").as_bytes())
    );
    Converted {
        value: format!("({name} {value})"),
        valid: vec![],
        declarations: vec![Decl::Definition {
            name,
            type_parameters: vec![],
            parameters: vec![(raw, "Nat".into())],
            result: "Int".into(),
            body: Expr::Flat(body),
            axioms: vec![],
            recursive: None,
            termination: None,
            mutual: None,
        }],
    }
}

/// Normalize only matching structural families; never change collection order.
pub(super) fn structural_pair(from: &Ty, to: &Ty) -> Option<(Ty, Ty)> {
    Some(match (from, to) {
        (Ty::Map(_, _, a), Ty::Map(_, _, b)) if a == b => (
            Ty::List(Box::new(from.entry())),
            Ty::List(Box::new(to.entry())),
        ),
        (Ty::Set(a, x), Ty::Set(b, y)) if x == y => (Ty::List(a.clone()), Ty::List(b.clone())),
        (Ty::List(_), Ty::List(_))
        | (Ty::Option(_), Ty::Option(_))
        | (Ty::Outcome(..), Ty::Outcome(..))
        | (Ty::Pair(_) | Ty::Tuple(_), Ty::Pair(_) | Ty::Tuple(_)) => (from.clone(), to.clone()),
        _ => return None,
    })
}

fn source_width(ty: &Ty, widths: &[(u32, Vec<String>)]) -> Option<u32> {
    match ty {
        Ty::Integer(Some(bits)) => Some(*bits),
        Ty::Integer(None) => super::int::Int::of(&Ty::Signed(None), widths)?.width,
        _ => None,
    }
}

fn nonnegative(value: &str) -> String {
    format!("((not (prim less_than {value} (0 : Int) : Bool)) = true)")
}

fn range(value: &str, limit: &str) -> String {
    format!("(((not (prim less_than {value} (0 : Int) : Bool)) && (prim less_than {value} ({limit} : Int) : Bool)) = true)")
}

fn under(hypotheses: &[String], goal: String) -> String {
    hypotheses
        .iter()
        .rev()
        .fold(goal, |body, hyp| format!("({hyp} -> {body})"))
}

pub(super) fn scalar(
    value: &str,
    from: &Ty,
    to: &Ty,
    widths: &[(u32, Vec<String>)],
    reserved: &BTreeSet<String>,
) -> Option<Converted> {
    if from == to {
        return Some(Converted {
            value: value.into(),
            valid: Vec::new(),
            declarations: Vec::new(),
        });
    }
    if let (Ty::Signed(Some(bits)), Ty::Int(target)) = (from, to) {
        return (bits == target && [8, 16, 32, 64].contains(bits))
            .then(|| signed_source(value, *bits, reserved));
    }
    // Source fixed-width signed values share Int64 storage. Normalize
    // through the SDK's exact conversion, then reuse the same word codec
    // as mathematical source integers. The declared Rust width still binds
    // the conversion; reverse conversion uses the separate SDK bit kernel.
    if let Ty::Int(bits) = from {
        if !matches!(to, Ty::Signed(Some(target)) if target == bits) {
            return None;
        }
        // Keep the mathematical range checks on an Int binder. Expanding
        // the fixed-width to_int primitive in every arithmetic theorem makes
        // the verifier reason about its implementation rather than the range.
        let input = binding("mathematicalInput", reserved);
        let converted = scalar(&input, &Ty::Integer(Some(*bits)), to, widths, reserved)?;
        let modulus = super::int::pow2(*bits);
        let body = format!("(prim remainder {} {modulus} 0 : Nat)", converted.value);
        let name = format!(
            "mirMathematicalCarrier{}",
            crate::project::sha(
                format!(
                    "mathematical-carrier/1\0{bits}\0{input}\0{body}\0{:?}",
                    converted.valid
                )
                .as_bytes()
            )
        );
        let parameters = vec![(input, "Int".into())];
        let mut declarations = converted.declarations;
        for (i, statement) in converted.valid.into_iter().enumerate() {
            declarations.push(Decl::Theorem {
                name: format!("{name}Valid{i}"),
                type_parameters: vec![],
                parameters: parameters.clone(),
                statement,
                proof: "linear_arithmetic{}".into(),
                axioms: vec!["Quot.sound".into(), "propext".into()],
            });
        }
        // Both branches already denote a word modulo its width. Normalizing
        // once at the return boundary exposes the bound to consumers.
        declarations.push(Decl::Definition {
            name: name.clone(),
            type_parameters: vec![],
            parameters,
            result: "Nat".into(),
            body: Expr::Flat(body),
            axioms: vec!["Quot.sound".into(), "propext".into()],
            recursive: None,
            termination: None,
            mutual: None,
        });
        return Some(Converted {
            value: format!("({name} (prim to_int {value} : Int))"),
            valid: Vec::new(),
            declarations,
        });
    }
    if let Ty::Signed(_) = from {
        let word = super::int::Int::of(from, widths)?;
        if source_width(to, widths)? != word.width?
            || !matches!(word.held, 8 | 16 | 32 | 64 | 128)
            || matches!(from, Ty::Signed(None)) != matches!(to, Ty::Integer(None))
        {
            return None;
        }
        return Some(mathematical_source(value, word.held, reserved));
    }
    let Ty::Signed(_) = to else {
        return None;
    };
    let word = super::int::Int::of(to, widths)?;
    if source_width(from, widths)? != word.width?
        || !matches!(word.held, 8 | 16 | 32 | 64 | 128)
        || matches!(from, Ty::Integer(None)) != matches!(to, Ty::Signed(None))
    {
        return None;
    }
    let modulus = super::int::pow2(word.held);
    let limb = super::int::pow2(64);
    let negative = format!("((prim less_than {value} (0 : Int) : Bool) = true)");
    let mut valid = Vec::new();
    let mut branch = |magnitude: String, premise: String| {
        let positive = nonnegative(&magnitude);
        valid.push(under(std::slice::from_ref(&premise), positive.clone()));
        let residue = format!("(prim remainder {magnitude} ({modulus} : Int) (0 : Int) : Int)");
        let bounded = range(&residue, &modulus);
        valid.push(under(&[premise.clone(), positive], bounded.clone()));
        let hyps = [premise, bounded];
        let low = if word.held <= 64 {
            residue.clone()
        } else {
            format!("(prim remainder {residue} ({limb} : Int) (0 : Int) : Int)")
        };
        valid.push(under(&hyps, range(&low, &limb)));
        let low = format!("(prim checked_convert {low} : (Option UInt64))");
        if word.held <= 64 {
            format!("(match {low} | Option.none => 0 | Option.some lowWord => (prim to_nat lowWord : Nat))")
        } else {
            let high = format!("(prim quotient {residue} ({limb} : Int) (0 : Int) : Int)");
            valid.push(under(&hyps, range(&high, &limb)));
            let high = format!("(prim checked_convert {high} : (Option UInt64))");
            format!("(match {low} | Option.none => 0 | Option.some lowWord => (match {high} | Option.none => 0 | Option.some highWord => ((prim to_nat lowWord : Nat) + (prim multiply {limb} (prim to_nat highWord : Nat) : Nat))))")
        }
    };
    let positive = branch(value.into(), nonnegative(value));
    let magnitude = branch(format!("(prim negate {value} : Int)"), negative);
    Some(Converted {value:format!("(if (prim less_than {value} (0 : Int) : Bool) then (prim remainder (prim subtract {modulus} {magnitude} : Nat) {modulus} 0 : Nat) else {positive})"),valid,declarations: Vec::new()})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mathematical_word_codecs_require_exact_width_sb_34() {
        let widths = [(64, vec![])];
        for (source, native) in [
            (Ty::Integer(Some(128)), Ty::Signed(Some(128))),
            (Ty::Integer(None), Ty::Signed(None)),
        ] {
            let forward = scalar("input", &source, &native, &widths, &BTreeSet::new()).unwrap();
            assert!(!forward.valid.is_empty());
            assert!(scalar("input", &native, &source, &widths, &BTreeSet::new()).is_some());
        }
        assert!(scalar(
            "input",
            &Ty::Integer(None),
            &Ty::Signed(None),
            &[(32, vec![]), (64, vec![])],
            &BTreeSet::new()
        )
        .is_none());
        assert!(scalar(
            "input",
            &Ty::Integer(Some(128)),
            &Ty::Signed(Some(64)),
            &widths,
            &BTreeSet::new()
        )
        .is_none());
    }

    #[test]
    fn fixed_signed_source_uses_width_bound_mathematical_codec_sb_51() {
        let widths = [(64, vec![])];
        for bits in [8, 16, 32, 64] {
            let source = Ty::Int(bits);
            let native = Ty::Signed(Some(bits));
            let forward = scalar("value", &source, &native, &widths, &BTreeSet::new()).unwrap();
            assert!(forward.value.contains("prim to_int value : Int"));
            assert!(forward.valid.is_empty());
            let mathematical = scalar(
                "mathematicalInput",
                &Ty::Integer(Some(bits)),
                &native,
                &widths,
                &BTreeSet::new(),
            )
            .unwrap();
            let obligations: Vec<_> = forward
                .declarations
                .iter()
                .filter_map(|d| match d {
                    Decl::Theorem {
                        parameters,
                        statement,
                        ..
                    } => {
                        assert_eq!(parameters, &[("mathematicalInput".into(), "Int".into())]);
                        assert!(!statement.contains("prim to_int"));
                        Some(statement.clone())
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(obligations, mathematical.valid);
            assert_eq!(obligations.len(), 6);
            assert!(forward.declarations.iter().any(|d| {
                matches!(d, Decl::Definition { .. })
                    && crate::lex::render_decl(d)
                        .contains(&format!("{} 0 : Nat)", super::super::int::pow2(bits)))
            }));
        }
        assert!(scalar(
            "value",
            &Ty::Nat(Some(8)),
            &Ty::Signed(Some(8)),
            &widths,
            &BTreeSet::new()
        )
        .is_none());
        assert!(scalar(
            "value",
            &Ty::Int(8),
            &Ty::Signed(Some(16)),
            &widths,
            &BTreeSet::new()
        )
        .is_none());
    }

    #[test]
    fn native_signed_word_uses_width_bound_bit_codec_sb_53() {
        let widths = [(64, vec![])];
        for bits in [8, 16, 32, 64] {
            let source = Ty::Int(bits);
            let native = Ty::Signed(Some(bits));
            let reverse = scalar("value", &native, &source, &widths, &BTreeSet::new()).unwrap();
            assert_eq!(reverse.declarations.len(), 1);
            assert!(crate::lex::render_decl(&reverse.declarations[0]).contains("prim bit_or"));
        }
        assert!(scalar(
            "value",
            &Ty::Signed(Some(8)),
            &Ty::Int(16),
            &widths,
            &BTreeSet::new()
        )
        .is_none());
    }

    #[test]
    fn structural_carriers_preserve_container_kind_and_order_sb_54() {
        let a = Ty::Signed(Some(8));
        let b = Ty::Int(8);
        assert!(structural_pair(
            &Ty::List(Box::new(a.clone())),
            &Ty::List(Box::new(b.clone()))
        )
        .is_some());
        assert!(structural_pair(
            &Ty::Set(Box::new(a.clone()), true),
            &Ty::Set(Box::new(b.clone()), false)
        )
        .is_none());
        assert!(structural_pair(&Ty::Option(Box::new(a)), &Ty::List(Box::new(b))).is_none());
    }
}
