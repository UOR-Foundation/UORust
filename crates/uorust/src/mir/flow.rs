//! Rigid compiler type-flow facts anchored in existing source view schemas.
use std::collections::{BTreeMap, BTreeSet};

use super::ir::{IrBody, IrOperand, IrPlace, IrProjection, IrRvalue, IrStatement};
use crate::lift::{Lift, Residue, Ty, Types};
use quote::ToTokens;

fn value_type(text: &str) -> Option<String> {
    let mut parsed = syn::parse_str::<syn::Type>(text).ok()?;
    if super::views::borrows_mutably(&crate::convert::ty(&parsed)) {
        return None;
    }
    loop {
        parsed = match parsed {
            syn::Type::Reference(r) if r.mutability.is_none() => *r.elem,
            syn::Type::Reference(_) | syn::Type::Ptr(_) => return None,
            syn::Type::Paren(p) => *p.elem,
            other => return Some(other.to_token_stream().to_string()),
        };
    }
}

fn read(text: &str, types: &Types, inferred: &BTreeMap<String, Ty>) -> Option<Ty> {
    super::lower::ty(super::lower::mut_target(text).unwrap_or(text), types)
        .ok()
        .or_else(|| inferred.get(&value_type(text)?).cloned())
}

fn field(types: &Types, value: &Ty, index: usize) -> Option<Ty> {
    match value {
        Ty::Tuple(items) | Ty::Pair(items) => items.get(index).cloned(),
        Ty::Named(name) => types
            .structs
            .get(name)?
            .get(index)
            .map(|(_, ty)| ty.clone()),
        _ => None,
    }
}

fn place(
    body: &IrBody,
    at: &IrPlace,
    types: &Types,
    inferred: &BTreeMap<String, Ty>,
) -> Option<(String, Option<Ty>)> {
    let mut text = body.locals.get(at.local)?.clone();
    let mut model = read(&text, types, inferred);
    for projection in &at.projection {
        match projection {
            IrProjection::Deref => {
                let parsed = syn::parse_str::<syn::Type>(&text).ok()?;
                let syn::Type::Reference(reference) = parsed else {
                    return None;
                };
                // A known mutable container still has its declared field schema;
                // an unread mutable value cannot acquire an abstract carrier.
                text = reference.elem.to_token_stream().to_string();
            }
            IrProjection::Field(index, printed) => {
                model = model.as_ref().and_then(|ty| field(types, ty, *index));
                text.clone_from(printed);
            }
            _ => return None,
        }
    }
    Some((text, model))
}

fn constrain(
    a: &(String, Option<Ty>),
    b: &(String, Option<Ty>),
    inferred: &mut BTreeMap<String, Ty>,
) -> Lift<bool> {
    let (Some(left), Some(right)) = (value_type(&a.0), value_type(&b.0)) else {
        return Ok(false);
    };
    if left != right {
        return Ok(false);
    }
    let known = match (&a.1, &b.1) {
        (Some(a), Some(b))
            if a != b && (!a.parameters().is_empty() || !b.parameters().is_empty()) =>
        {
            return Err(Residue::Type(
                "conflicting source-bound compiler carrier identities".into(),
            ));
        }
        (Some(a), _) | (_, Some(a)) if !a.parameters().is_empty() => a,
        _ => return Ok(false),
    };
    if let Some(old) = inferred.get(&left) {
        if old != known {
            return Err(Residue::Type(
                "conflicting source-bound compiler carrier identities".into(),
            ));
        }
        return Ok(false);
    }
    inferred.insert(left, known.clone());
    Ok(true)
}

fn transported(value: &IrRvalue) -> Option<&IrPlace> {
    match value {
        IrRvalue::Use(IrOperand::Copy(p) | IrOperand::Move(p))
        | IrRvalue::CopyForDeref(p)
        | IrRvalue::Cast(_, IrOperand::Copy(p) | IrOperand::Move(p), _)
        | IrRvalue::Ref(super::spec::MirBorrowKind::Shared, p) => Some(p),
        _ => None,
    }
}

fn reachable(body: &IrBody) -> BTreeSet<usize> {
    let mut reached = BTreeSet::new();
    let mut pending = vec![0];
    while let Some(index) = pending.pop() {
        if !reached.insert(index) {
            continue;
        }
        if let Some(block) = body.blocks.get(index) {
            pending.extend(block.terminator.successors());
        }
    }
    reached
}

/// Equal resolved compiler types may specialize existing source opaque slots.
/// A conflicting identity is a refusal, never an order-dependent choice.
pub(crate) fn aliases(body: &IrBody, types: &Types) -> Lift<BTreeMap<String, Ty>> {
    let mut anchors = BTreeMap::<String, BTreeSet<Ty>>::new();
    let empty = BTreeMap::new();
    for index in reachable(body) {
        let Some(block) = body.blocks.get(index) else {
            continue;
        };
        for statement in &block.statements {
            let IrStatement::Assign(destination, value) = statement else {
                continue;
            };
            let Some(source) = transported(value) else {
                continue;
            };
            let (Some(a), Some(b)) = (
                place(body, destination, types, &empty),
                place(body, source, types, &empty),
            ) else {
                continue;
            };
            let (Some(left), Some(right)) = (value_type(&a.0), value_type(&b.0)) else {
                continue;
            };
            if left != right {
                continue;
            }
            let models = anchors.entry(left).or_default();
            models.extend(a.1);
            models.extend(b.1);
        }
    }
    let mut classes = BTreeMap::<String, String>::new();
    let mut aliases = BTreeMap::new();
    for (identity, models) in &anchors {
        let opaque: Vec<_> = models
            .iter()
            .filter_map(|model| match model {
                Ty::Param(parameter) if parameter.starts_with("OpaqueField") => Some(parameter),
                _ => None,
            })
            .collect();
        if opaque.is_empty() {
            continue;
        }
        for parameter in &opaque {
            if let Some(old) = classes.insert((*parameter).clone(), identity.clone()) {
                if old != *identity {
                    return Err(Residue::Type(
                        "one opaque source slot has unrelated compiler type identities".into(),
                    ));
                }
            }
        }
        let rigid: Vec<_> = models
            .iter()
            .filter(|model| !matches!(model, Ty::Param(p) if p.starts_with("OpaqueField")))
            .collect();
        let target = match rigid.as_slice() {
            [] => Ty::Param((*opaque[0]).clone()),
            [model] if model.parameters().is_empty() => (*model).clone(),
            _ => {
                return Err(Residue::Type(
                    "incompatible compiler readings of an opaque source slot".into(),
                ));
            }
        };
        for parameter in opaque {
            if target != Ty::Param(parameter.clone()) {
                aliases.insert(parameter.clone(), target.clone());
            }
        }
    }
    Ok(aliases)
}

/// Specialize only the existing source view and generic frame, using the
/// same substitution kernel as generic calls.
pub(crate) fn specialize(types: &Types, aliases: &BTreeMap<String, Ty>) -> Types {
    let mut frame = types.clone();
    for ty in frame
        .native_views
        .values_mut()
        .chain(frame.generic.values_mut())
    {
        *ty = crate::lift::instantiated(ty, aliases);
    }
    frame
}

/// Solve only transport constraints. An unknown operation supplies no equation
/// and an unanchored type stays unread. No opaque sort or default is invented.
pub(crate) fn infer(body: &IrBody, types: &Types) -> Lift<BTreeMap<String, Ty>> {
    let reached = reachable(body);
    let mut inferred = BTreeMap::new();
    // rustc has resolved the type of every local and field. Equal normalized
    // compiler types are already one constraint node; collecting rigid source
    // anchors once computes their transitive closure without iteration.
    let empty = BTreeMap::new();
    for index in &reached {
        let Some(block) = body.blocks.get(*index) else {
            continue;
        };
        for statement in &block.statements {
            let IrStatement::Assign(destination, value) = statement else {
                continue;
            };
            let Some(source) = transported(value) else {
                continue;
            };
            if let (Some(a), Some(b)) = (
                place(body, destination, types, &empty),
                place(body, source, types, &empty),
            ) {
                constrain(&a, &b, &mut inferred)?;
            }
        }
    }
    Ok(inferred)
}

/// Apply the inferred frame through the same native type reader used by both
/// signatures and bodies. Compiler spelling variants share one rigid reading.
pub(crate) fn bindings(
    body: &IrBody,
    types: &Types,
    inferred: &BTreeMap<String, Ty>,
) -> BTreeMap<String, Ty> {
    let mut scoped = types.generic.clone();
    let mut printed: Vec<&str> = body.locals.iter().map(String::as_str).collect();
    for block in &body.blocks {
        for statement in &block.statements {
            if let IrStatement::Assign(destination, value) = statement {
                printed.extend(destination.projection.iter().filter_map(|p| {
                    if let IrProjection::Field(_, text) = p {
                        Some(text.as_str())
                    } else {
                        None
                    }
                }));
                if let Some(source) = transported(value) {
                    printed.extend(source.projection.iter().filter_map(|p| {
                        if let IrProjection::Field(_, text) = p {
                            Some(text.as_str())
                        } else {
                            None
                        }
                    }));
                }
            }
        }
    }
    for text in printed {
        if let Some(model) = value_type(text).and_then(|key| inferred.get(&key)) {
            if super::lower::ty(text, types).is_err() {
                scoped.insert(text.trim().to_string(), model.clone());
            }
            if let Some(inner) = super::lower::referent(text) {
                if super::lower::ty(&inner, types).is_err() {
                    scoped.insert(inner, model.clone());
                }
            }
        }
    }
    scoped
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scope() -> Types {
        let mut types = Types::default();
        types.native_views.insert(
            "Holder".into(),
            Ty::Pair(vec![
                Ty::Bool,
                Ty::Param("SourceField".into()),
                Ty::Param("AnotherField".into()),
            ]),
        );
        types
    }
    fn body(text: &str) -> IrBody {
        super::super::parse::bodies(text).remove(0)
    }

    #[test]
    fn source_anchors_constrain_forward_value_flow_without_new_sorts_sb_64() {
        let body=body("fn carried(_1: &Holder) -> &dyn Service {\n let mut _0: &dyn Service;\n let mut _2: &dyn Service;\n bb0: {\n goto -> bb2;\n }\n bb1: {\n _0 = copy _2;\n return;\n }\n bb2: {\n _2 = copy ((*_1).1: &dyn Service);\n goto -> bb1;\n }\n}\n");
        let types = scope();
        let inferred = infer(&body, &types).unwrap();
        assert_eq!(
            inferred.values().cloned().collect::<Vec<_>>(),
            vec![Ty::Param("SourceField".into())]
        );
        let bindings = bindings(&body, &types, &inferred);
        let mut scoped = types.clone();
        scoped.generic = bindings;
        assert_eq!(
            super::super::lower::ty(&body.locals[0], &scoped).unwrap(),
            Ty::Param("SourceField".into())
        );
        assert!(types.generic.is_empty(), "original scope was mutated");
        assert_eq!(
            infer(&body, &types).unwrap(),
            inferred,
            "constraints are not deterministic"
        );
    }

    #[test]
    fn compiler_equalities_specialize_opaque_carriers_sb_65() {
        let mut types = scope();
        types.native_views.insert(
            "Holder".into(),
            Ty::Pair(vec![
                Ty::Bool,
                Ty::Param("OpaqueFieldLeft".into()),
                Ty::Param("OpaqueFieldRight".into()),
            ]),
        );
        let ir = body("fn carried(_1: &Holder, _2: bool) -> &dyn Service {\n let mut _0: &dyn Service;\n bb0: {\n switchInt(copy _2) -> [0: bb1, otherwise: bb2];\n }\n bb1: {\n _0 = copy ((*_1).1: &dyn Service);\n return;\n }\n bb2: {\n _0 = copy ((*_1).2: &dyn Service);\n return;\n }\n}\n");
        let frame = specialize(&types, &aliases(&ir, &types).unwrap());
        let inferred = infer(&ir, &frame).unwrap();
        assert_eq!(inferred.len(), 1);
        let Ty::Pair(fields) = &frame.native_views["Holder"] else {
            panic!()
        };
        assert_eq!(fields[1], fields[2]);
        assert_ne!(types.native_views["Holder"], frame.native_views["Holder"]);
        let unrelated = body("fn carried(_1: &Holder) -> &dyn left::Service {\n let mut _0: &dyn left::Service;\n let mut _2: &dyn right::Service;\n bb0: {\n _0 = copy ((*_1).1: &dyn left::Service);\n _2 = copy ((*_1).2: &dyn right::Service);\n return;\n }\n}\n");
        assert!(aliases(&unrelated, &types).unwrap().is_empty());
    }

    #[test]
    fn compiler_known_types_refine_existing_opaque_slots_sb_65() {
        let mut types = Types::default();
        types.native_views.insert(
            "Holder".into(),
            Ty::Pair(vec![Ty::Param("OpaqueFieldValue".into())]),
        );
        let ir = body("fn carried(_1: &Holder) -> u8 {\n let mut _0: u8;\n bb0: {\n _0 = copy ((*_1).0: u8);\n return;\n }\n}\n");
        let bindings = aliases(&ir, &types).unwrap();
        assert_eq!(bindings["OpaqueFieldValue"], Ty::Nat(Some(8)));
        let frame = specialize(&types, &bindings);
        assert_eq!(
            frame.native_views["Holder"],
            Ty::Pair(vec![Ty::Nat(Some(8))])
        );
        assert!(infer(&ir, &frame).unwrap().is_empty());
    }

    #[test]
    fn specialization_ignores_unreachable_and_refuses_incompatible_identities_sb_65() {
        let mut types = Types::default();
        types.native_views.insert(
            "Holder".into(),
            Ty::Pair(vec![Ty::Param("OpaqueFieldValue".into())]),
        );
        let unreachable = body("fn carried(_1: &Holder) -> u8 {\n let mut _0: u8;\n bb0: {\n _0 = const 0_u8;\n return;\n }\n bb1: {\n _0 = copy ((*_1).0: u8);\n return;\n }\n}\n");
        assert!(aliases(&unreachable, &types).unwrap().is_empty());
        let incompatible = body("fn carried(_1: &Holder) -> u8 {\n let mut _0: u8;\n let mut _2: bool;\n bb0: {\n _0 = copy ((*_1).0: u8);\n _2 = copy ((*_1).0: bool);\n return;\n }\n}\n");
        assert!(aliases(&incompatible, &types).is_err());
    }

    #[test]
    fn conflicting_unknown_carriers_and_unanchored_or_mutable_types_stay_open_sb_64() {
        let text="fn carried(_1: &Holder) -> &dyn Service {\n let mut _0: &dyn Service;\n bb0: {\n _0 = copy ((*_1).1: &dyn Service);\n _0 = copy ((*_1).2: &dyn Service);\n return;\n }\n}\n";
        assert!(infer(&body(text), &scope())
            .unwrap_err()
            .detail()
            .contains("conflicting"));
        let unanchored=body("fn carried(_1: &dyn Service) -> &dyn Service {\n let mut _0: &dyn Service;\n bb0: {\n _0 = copy _1;\n return;\n }\n}\n");
        assert!(infer(&unanchored, &scope()).unwrap().is_empty());
        assert!(value_type("&mut dyn Service").is_none());
        assert!(value_type("Option<&mut dyn Service>").is_none());
        assert!(value_type("*const dyn Service").is_none());
        assert_ne!(
            value_type("&dyn left::Service"),
            value_type("&dyn right::Service")
        );
    }
}
