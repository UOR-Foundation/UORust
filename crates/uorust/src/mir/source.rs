//! A typed import of source semantic models, with compiler-owned call identity.
//!
//! Source and native carriers must agree exactly, rather than merely rendering
//! to the same Lean type. Signed words and Unicode scalars can be transported
//! as abstract parameters, never interpreted as source integers or characters.
//! Mutable inputs and trait dispatch require separate state/dictionary interfaces.
//!
//! Ported-from: 87f18c4b (#11, SB-42 / source UE-64). The source checks a
//! nominal type's shared-cell fields (`Types::cells`, #11 ed44e4e2); this
//! staging reader reads no `Cell`/`RefCell` field at all (a struct holding one
//! is outside the lift), so such a type never reaches this interface.
use std::collections::{BTreeMap, BTreeSet};

use crate::lex::Decl;
use crate::lift::{self, Candidate, Ty, Types};

pub(super) struct Imported {
    pub(super) term: String,
    pub(super) decls: Vec<Decl>,
    pub(super) types: BTreeSet<Ty>,
}

fn source_type(text: &str, types: &Types) -> Option<Ty> {
    let ty: syn::Type = syn::parse_str(&text.replace("::<", "<")).ok()?;
    types.ty(&crate::convert::ty(&ty)).ok()
}

/// A constant may use a closed nominal source schema where both translators
/// agree exactly. Unlike a general type-model fallback this does not admit
/// unknown nominal types, mutable borrows or unbound callable carriers.
pub(super) fn constant_type(text: &str, types: &Types) -> Option<Ty> {
    let syntax = syn::parse_str::<syn::Type>(&text.replace("::<", "<")).ok()?;
    if super::views::borrows_mutably(&crate::convert::ty(&syntax)) {
        return None;
    }
    let reading = source_type(text, types)?;
    if !reading.parameters().is_empty() || matches!(reading, Ty::Fn(..)) {
        return None;
    }
    value_interface(&reading, types).then_some(reading)
}

/// Reuse closed source readings only after the native ABI has declined them.
/// Imported SDK identities are not snapshots of the allocation they identify.
pub(super) fn type_model(text: &str, types: &Types) -> Option<Ty> {
    fn compatible(ty: &Ty) -> bool {
        match ty {
            // These carriers differ from native words/scalars, or require
            // the separately signature-bound callable interface.
            Ty::Int(_)
            | Ty::Integer(_)
            | Ty::Char
            | Ty::Signed(_)
            | Ty::Scalar
            | Ty::Fn(..)
            | Ty::Param(_) => false,
            Ty::Named(name) => name.starts_with("Prelude::"),
            Ty::Option(t) | Ty::List(t) | Ty::Set(t, _) => compatible(t),
            Ty::Map(a, b, _) | Ty::Outcome(a, b) => compatible(a) && compatible(b),
            Ty::Pair(ts) | Ty::Tuple(ts) => ts.iter().all(compatible),
            // Explicitly enumerate the remaining current carrier variants.
            // New source types require a deliberate ABI-boundary decision.
            Ty::Unit
            | Ty::Bool
            | Ty::Nat(_)
            | Ty::Float(_)
            | Ty::Unbounded
            | Ty::Ratio
            | Ty::Str
            | Ty::ParseError
            | Ty::Path => true,
        }
    }
    let reading = source_type(text, types)?;
    (compatible(&reading) && types.model_declared(&reading)).then_some(reading)
}

/// The source ABI is immutable and closed. The shared native codec
/// must independently establish the conversion at each boundary.
pub(super) fn representation(text: &str, types: &Types) -> Option<Ty> {
    let syntax: syn::Type = syn::parse_str(&text.replace("::<", "<")).ok()?;
    if super::views::borrows_mutably(&crate::convert::ty(&syntax)) {
        return None;
    }
    let reading = source_type(text, types)?;
    (value_interface(&reading, types) && reading.parameters().is_empty()).then_some(reading)
}

fn primitive_trait(callee: &str) -> Option<(String, String)> {
    let (q, method) = callee.strip_prefix('<')?.rsplit_once(">::")?;
    let (owner, path) = q.split_once(" as ")?;
    if !lift::PRIMITIVE_TYPES.contains(&owner) {
        return None;
    }
    let allowed = match path {
        "std::cmp::Ord" | "core::cmp::Ord" => matches!(method, "min" | "max" | "clamp"),
        "std::clone::Clone" | "core::clone::Clone" => method == "clone",
        _ => false,
    };
    allowed.then(|| (owner.into(), method.into()))
}

fn registry_operator(callee: &str, types: &Types) -> Option<(String, &'static str)> {
    let (q, method) = callee.strip_prefix('<')?.rsplit_once(">::")?;
    let (owner, path) = q.split_once(" as ")?;
    let (namespace, trait_name) = path.rsplit_once("::")?;
    if !matches!(namespace, "std::ops" | "core::ops" | "core::ops::arith") {
        return None;
    }
    let operator = match (trait_name, method) {
        ("Add", "add") => "+",
        ("Sub", "sub") => "-",
        ("Mul", "mul") => "*",
        _ => return None,
    };
    let mut syntax: syn::Type = syn::parse_str(owner).ok()?;
    while let syn::Type::Reference(reference) = syntax {
        if reference.mutability.is_some() {
            return None;
        }
        syntax = *reference.elem;
    }
    let owner = quote::quote!(#syntax).to_string().replace(' ', "");
    if !matches!(types.registered(&owner)?, Ty::Unbounded | Ty::Ratio) {
        return None;
    }
    Some((owner, operator))
}

/// A standard inherent owner, never a workspace trait or lookalike type.
fn inherent(callee: &str) -> Option<(String, String)> {
    let parts = super::parse::split_path(callee);
    let method = super::lower::erase(parts.last()?);
    if parts.len() < 2 || syn::parse_str::<syn::Ident>(&method).is_err() {
        return None;
    }
    if !matches!(parts[0], "std" | "core" | "alloc")
        && !(parts.len() == 2 && lift::PRIMITIVE_TYPES.contains(&parts[0]))
    {
        return None;
    }
    let owner = parts[parts.len() - 2];
    let owner = match owner
        .strip_prefix("<impl ")
        .and_then(|s| s.strip_suffix('>'))
    {
        Some(ty) => ty.to_string(),
        None => parts[..parts.len() - 1].join("::"),
    };
    Some((owner, method))
}

/// The structural parts of a type the value interface reads: whether it
/// holds no signed word or Unicode scalar, and the named types it mentions.
fn interface_parts(ty: &Ty) -> (bool, BTreeSet<String>) {
    match ty {
        Ty::Signed(_) | Ty::Scalar | Ty::Param(_) => (false, BTreeSet::new()),
        Ty::Named(name) => (true, BTreeSet::from([name.clone()])),
        Ty::Option(t) | Ty::List(t) | Ty::Set(t, _) => interface_parts(t),
        Ty::Outcome(a, b) | Ty::Map(a, b, _) => {
            let (left, mut names) = interface_parts(a);
            let (right, more) = interface_parts(b);
            names.extend(more);
            (left && right, names)
        }
        Ty::Tuple(ts) | Ty::Pair(ts) => {
            let mut ok = true;
            let mut names = BTreeSet::new();
            for t in ts {
                let (each, more) = interface_parts(t);
                ok = ok && each;
                names.extend(more);
            }
            (ok, names)
        }
        Ty::Fn(ins, out) => {
            let (mut ok, mut names) = interface_parts(out);
            for t in ins {
                let (each, more) = interface_parts(t);
                ok = ok && each;
                names.extend(more);
            }
            (ok, names)
        }
        _ => (true, BTreeSet::new()),
    }
}

/// Nominal values retain their source schema at the MIR boundary. Inspect the
/// dependency closure so a recursive container neither hides a mutable cell
/// nor loses coverage merely because its immutable payload has a name.
///
/// The closure is walked in rounds, each reading the fields of the names the
/// last one reached; a path of distinct known names is at most as long as
/// there are known names, so that many rounds and one more reach every part
/// (and an unknown name refuses at once).
fn value_interface(ty: &Ty, types: &Types) -> bool {
    let (mut ok, mut pending) = interface_parts(ty);
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let known: Vec<&String> = types
        .structs
        .keys()
        .chain(types.datas.keys())
        .chain(types.enums.keys())
        .collect();
    for _ in 0..known.len() + 1 {
        let mut next: BTreeSet<String> = BTreeSet::new();
        for name in &pending {
            if !seen.contains(name) {
                seen.insert(name.clone());
                if let Some(fields) = types.structs.get(name) {
                    for (_, t) in fields {
                        let (each, more) = interface_parts(t);
                        ok = ok && each;
                        next.extend(more);
                    }
                } else if let Some(variants) = types.datas.get(name) {
                    for (_, fields) in variants {
                        for (_, t) in fields {
                            let (each, more) = interface_parts(t);
                            ok = ok && each;
                            next.extend(more);
                        }
                    }
                } else if name.starts_with("Prelude::")
                    && types.model_declared(&Ty::Named(name.clone()))
                {
                    // The source reader admits SDK-owned value schemas;
                    // allocation references carry identity rather than
                    // mutable contents.
                } else if !types.enums.contains_key(name) {
                    ok = false;
                }
            }
        }
        pending = next;
    }
    ok
}

/// Captured values must have an immutable schema in this shared interface.
pub(super) fn callable_environment(ty: &Ty, types: &Types) -> bool {
    value_interface(ty, types)
}

/// A generic type parameter can transport a native word without
/// interpreting it as a source integer, so a generic dependency's
/// interface admits signed words, scalars and type parameters; its schema
/// must still expose no mutable contents (SB-44). Kept apart from
/// `value_interface`, whose stricter reading the source model import uses.
pub(super) fn generic_environment(ty: &Ty, types: &Types) -> bool {
    generic_interface(ty, types, &mut BTreeSet::new())
}

fn generic_interface(ty: &Ty, types: &Types, seen: &mut BTreeSet<String>) -> bool {
    match ty {
        Ty::Signed(_) | Ty::Scalar | Ty::Param(_) => true,
        Ty::Named(name) => {
            if !seen.insert(name.clone()) {
                return true;
            }
            if let Some(fields) = types.structs.get(name) {
                fields
                    .iter()
                    .all(|(_, t)| generic_interface(t, types, seen))
            } else if let Some(variants) = types.datas.get(name) {
                variants.iter().all(|(_, fields)| {
                    fields
                        .iter()
                        .all(|(_, t)| generic_interface(t, types, seen))
                })
            } else {
                types.enums.contains_key(name)
            }
        }
        Ty::Option(t) | Ty::List(t) | Ty::Set(t, _) => generic_interface(t, types, seen),
        Ty::Outcome(a, b) | Ty::Map(a, b, _) => {
            generic_interface(a, types, seen) && generic_interface(b, types, seen)
        }
        Ty::Tuple(ts) | Ty::Pair(ts) => ts.iter().all(|t| generic_interface(t, types, seen)),
        Ty::Fn(ins, out) => {
            ins.iter().all(|t| generic_interface(t, types, seen))
                && generic_interface(out, types, seen)
        }
        _ => true,
    }
}

/// Check the entire reachable value schema, including nested nominal fields.
pub(super) fn pointer_sized(ty: &Ty, types: &Types) -> bool {
    let mut pending = vec![ty.clone()];
    let mut seen = BTreeSet::new();
    while let Some(ty) = pending.pop() {
        if !seen.insert(ty.clone()) {
            continue;
        }
        match ty {
            Ty::Nat(None) | Ty::Signed(None) | Ty::Integer(None) => return true,
            Ty::Option(t) | Ty::List(t) | Ty::Set(t, _) => pending.push(*t),
            Ty::Outcome(a, b) | Ty::Map(a, b, _) => {
                pending.push(*a);
                pending.push(*b);
            }
            Ty::Tuple(ts) | Ty::Pair(ts) => pending.extend(ts),
            Ty::Fn(ins, out) => {
                pending.extend(ins);
                pending.push(*out);
            }
            Ty::Named(name) => {
                if let Some(fields) = types.structs.get(&name) {
                    pending.extend(fields.iter().map(|(_, t)| t.clone()));
                }
                if let Some(variants) = types.datas.get(&name) {
                    pending.extend(
                        variants
                            .iter()
                            .flat_map(|(_, fields)| fields.iter().map(|(_, t)| t.clone())),
                    );
                }
            }
            _ => {}
        }
    }
    false
}

/// Do not reinterpret a captured narrow word as a wider portable word.
/// The active capture must agree with the entire native width contract.
pub(super) fn source_widths(
    target: Option<u32>,
    native: &[(u32, Vec<String>)],
) -> Option<Vec<(u32, Vec<String>)>> {
    let width = target?;
    if !matches!(width, 16 | 32 | 64)
        || native.is_empty()
        || native.iter().any(|(bits, _)| *bits != width)
    {
        return None;
    }
    Some(vec![(
        width,
        native
            .iter()
            .flat_map(|(_, targets)| targets.iter().cloned())
            .collect(),
    )])
}

/// Source semantics may transport a native word or source-bound abstract value
/// without interpreting it as a source integer. Equal native carriers share one
/// parameter, and the existing generic binder supplies its actual type at use.
fn parameterize(ty: &Ty, bindings: &mut BTreeMap<Ty, String>) -> Ty {
    let mut boxed = |t: &Ty| Box::new(parameterize(t, bindings));
    match ty {
        Ty::Signed(_) | Ty::Scalar | Ty::Param(_) => {
            let index = bindings.len();
            let parameter = bindings
                .entry(ty.clone())
                .or_insert_with(|| format!("NativeCarrier{index}"));
            Ty::Param(parameter.clone())
        }
        Ty::Option(t) => Ty::Option(boxed(t)),
        Ty::List(t) => Ty::List(boxed(t)),
        Ty::Set(t, order) => Ty::Set(boxed(t), *order),
        Ty::Outcome(a, b) => Ty::Outcome(boxed(a), boxed(b)),
        Ty::Map(a, b, order) => Ty::Map(boxed(a), boxed(b), *order),
        Ty::Tuple(ts) => Ty::Tuple(ts.iter().map(|t| parameterize(t, bindings)).collect()),
        Ty::Pair(ts) => Ty::Pair(ts.iter().map(|t| parameterize(t, bindings)).collect()),
        Ty::Fn(ins, out) => Ty::Fn(
            ins.iter().map(|t| parameterize(t, bindings)).collect(),
            Box::new(parameterize(out, bindings)),
        ),
        _ => ty.clone(),
    }
}

/// Only the emitted, typed, literal empty container can bypass the
/// ordinary payload interface. An operation name is never evidence.
fn literal_empty_kernel(decls: &[Decl], name: &str, result: &Ty) -> bool {
    let element = match result {
        Ty::List(element) | Ty::Set(element, _) => element.render(),
        Ty::Map(..) => result.entry().render(),
        _ => return false,
    };
    let empty = format!("(nil {element})");
    let mut matching = decls.iter().filter(|decl| decl.name() == name);
    let Some(Decl::Definition {
        parameters,
        result: returned,
        body: crate::lex::Expr::Flat(body),
        ..
    }) = matching.next()
    else {
        return false;
    };
    matching.next().is_none()
        && parameters.is_empty()
        && *returned == result.render()
        && *body == empty
}

#[allow(clippy::too_many_arguments)]
pub(super) fn apply(
    callee: &str,
    args: &[(String, Ty)],
    texts: &[Option<String>],
    result: &Ty,
    types: &Types,
    widths: &[(u32, Vec<String>)],
    taken: &BTreeSet<String>,
    name: &str,
) -> Option<Imported> {
    if !types.std_paths && !types.core {
        return None;
    }
    let registry = registry_operator(callee, types);
    let (owner, method) = if let Some((owner, _)) = &registry {
        (owner.clone(), String::new())
    } else {
        primitive_trait(callee).or_else(|| inherent(callee))?
    };
    if args.len() != texts.len() {
        return None;
    }
    let carriers = || args.iter().map(|(_, t)| t).chain(std::iter::once(result));
    // Preserve existing closed source imports exactly. The parametric route
    // may abstract structural leaves but cannot reinterpret a nominal schema.
    let closed = carriers().all(|t| value_interface(t, types));
    let admissible = |t: &Ty| {
        generic_environment(t, types)
            && interface_parts(t)
                .1
                .iter()
                .all(|name| value_interface(&Ty::Named(name.clone()), types))
    };
    let ordinary_result = closed || admissible(result);
    if !closed && args.iter().any(|(_, t)| !admissible(t)) {
        return None;
    }
    if !ordinary_result
        && (!args.is_empty() || !matches!(result, Ty::List(_) | Ty::Set(..) | Ty::Map(..)))
    {
        return None;
    }
    let reading = |text: &str| {
        if closed {
            source_type(text, types)
        } else {
            super::lower::ty(&text.replace("::<", "<"), types).ok()
        }
    };
    let owner_type = reading(&format!("&{owner}"))?;
    if !ordinary_result && owner_type != *result {
        return None;
    }
    for ((_, native), text) in args.iter().zip(texts) {
        if let Some(text) = text {
            let syntax = syn::parse_str::<syn::Type>(&text.replace("::<", "<")).ok()?;
            if super::views::borrows_mutably(&crate::convert::ty(&syntax)) {
                return None;
            }
        }
        if !matches!(native, Ty::Fn(..)) && reading(text.as_deref()?)? != *native {
            return None;
        }
    }
    let mut bindings = BTreeMap::new();
    let modeled: Vec<Ty> = args
        .iter()
        .map(|(_, t)| parameterize(t, &mut bindings))
        .collect();
    let modeled_result = parameterize(result, &mut bindings);
    let generic = (!bindings.is_empty()).then(|| lift::Generic {
        types: bindings.values().cloned().collect(),
        reads: BTreeMap::new(),
        dictionary: Vec::new(),
    });
    let params: Vec<_> = modeled
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let name = format!("modelArg{i}");
            (name.clone(), name, t.clone())
        })
        .collect();
    let arguments: Vec<_> = params
        .iter()
        .enumerate()
        .map(|(position, (n, _, t))| match t {
            // A source combinator expects closure syntax. The function carrier
            // is already immutable: eta expansion preserves its value semantics.
            Ty::Fn(ins, _) => {
                let zero = texts[position]
                    .as_deref()
                    .and_then(|text| syn::parse_str::<syn::TypeFnPtr>(text).ok())
                    .is_some_and(|signature| signature.inputs.is_empty());
                if zero && ins.as_slice() == [Ty::Unit] {
                    return format!("|| {n}(())");
                }
                let vars = (0..ins.len())
                    .map(|i| format!("input{i}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("|{vars}| {n}({vars})")
            }
            _ => n.clone(),
        })
        .collect();
    let owner_syntax: syn::Type = syn::parse_str(&owner.replace("::<", "<")).ok()?;
    let syn::Type::Path(owner_path) = owner_syntax else {
        return None;
    };
    if owner_path.qself.is_some() {
        return None;
    }
    let owner_name = owner_path.path.segments.last()?.ident.to_string();
    let mut calls = Vec::new();
    if let Some((_, operator)) = registry {
        if args.len() != 2 || args.iter().any(|(_, ty)| *ty != owner_type) {
            return None;
        }
        calls.push(format!("{} {operator} {}", arguments[0], arguments[1]));
    } else {
        if args
            .first()
            .is_some_and(|(_, receiver)| *receiver == owner_type)
        {
            calls.push(format!("modelArg0.{method}({})", arguments[1..].join(", ")));
        }
        // The source binder owns the operation's semantics.
        calls.push(format!("{owner_name}::{method}({})", arguments.join(", ")));
    }
    calls.into_iter().find_map(|call| {
        let syntax: syn::Block = syn::parse_str(&format!("{{ {call} }}")).ok()?;
        let block = crate::convert::block(&syntax);
        let candidate = Candidate {
            generic: generic.clone(),
            rust: name.into(),
            name: name.into(),
            params: params.clone(),
            result: modeled_result.clone(),
            block: &block,
            threads: None,
            fallible_states: Vec::new(),
            annotation_aliases: Default::default(),
            imports: BTreeMap::from([(owner_name.clone(), owner.to_string())]),
            aliases: BTreeMap::new(),
            homonyms: BTreeMap::new(),
            called: name.into(),
            formatter: None,
        };
        let lifted = lift::lift_models(&[candidate], types, widths, taken);
        if !lifted.failed.is_empty() || !lifted.divergences.is_empty() || lifted.decls.is_empty() {
            return None;
        }
        if !ordinary_result && !literal_empty_kernel(&lifted.decls, name, &modeled_result) {
            return None;
        }
        let mut decls = crate::order::decls(&lifted.ordered, types);
        decls.extend(lifted.decls);
        let term = if generic.is_some() {
            let signature = lift::Sig {
                name: name.into(),
                params: modeled.clone(),
                result: modeled_result.clone(),
                generic: generic.clone(),
            };
            let (term, bound, _, extra) =
                lift::bind_model_call(&signature, args, types, &BTreeMap::new(), widths, taken)
                    .ok()?;
            if bound != *result {
                return None;
            }
            decls.extend(extra);
            term
        } else {
            format!(
                "({})",
                std::iter::once(name)
                    .chain(args.iter().map(|(v, _)| v.as_str()))
                    .collect::<Vec<_>>()
                    .join(" ")
            )
        };
        Some(Imported {
            term,
            decls,
            types: lifted.types,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imported_model_dependencies_require_actual_types_sb_60() {
        let mut types = Types::default();
        types.datas.insert(
            "Payload".into(),
            vec![("Wrapped".into(), vec![(None, Ty::Bool)])],
        );
        let named = |name: &str| Ty::Named(name.into());
        let nested = Ty::List(Box::new(named("Payload")));
        assert!(types.model_declared(&nested));
        assert!(types.model_declared(&named("Prelude::RcCellRef")));
        assert!(types.model_declared(&named("Prelude::JsonValue")));
        assert!(value_interface(&named("Prelude::RcCellRef"), &types));
        for name in [
            "Prelude::textCode",
            "Prelude::Missing",
            "Other::RcCellRef",
            "Missing",
        ] {
            assert!(!types.model_declared(&named(name)), "{name}");
            assert!(!value_interface(&named(name), &types), "{name}");
        }
    }

    #[test]
    fn pointer_source_boundary_requires_matching_compiler_width_sb_72() {
        let pointer = Ty::Option(Box::new(Ty::Integer(None)));
        assert!(pointer_sized(&pointer, &Types::default()));
        assert!(!pointer_sized(&Ty::Integer(Some(128)), &Types::default()));
        assert!(source_widths(Some(64), &[(64, vec![])]).is_some());
        assert!(source_widths(None, &[(64, vec![])]).is_none());
        assert!(source_widths(Some(64), &[(32, vec![]), (64, vec![])]).is_none());
        assert!(source_widths(Some(32), &[(64, vec![])]).is_none());
        assert!(source_widths(Some(64), &[]).is_none());
    }

    #[test]
    fn represented_source_abi_refuses_mutable_and_unknown_types_sb_70() {
        let types = Types {
            std_paths: true,
            ..Types::default()
        };
        assert_eq!(representation("i128", &types), Some(Ty::Integer(Some(128))));
        let args = [
            ("a".into(), Ty::Integer(Some(128))),
            ("b".into(), Ty::Integer(Some(128))),
        ];
        let texts = [Some("i128".into()), Some("i128".into())];
        let result = Ty::Option(Box::new(Ty::Integer(Some(128))));
        assert!(apply(
            "core::num::<impl i128>::checked_add",
            &args,
            &texts,
            &result,
            &types,
            &[(64, vec![])],
            &BTreeSet::new(),
            "checkedModel"
        )
        .is_some());
        for text in ["&mut i128", "Option<&mut i128>", "UnknownPayload"] {
            assert!(representation(text, &types).is_none(), "{text}");
        }
    }

    #[test]
    fn primitive_trait_selection_is_exact_sb_71() {
        assert_eq!(
            primitive_trait("<i32 as std::cmp::Ord>::max"),
            Some(("i32".into(), "max".into()))
        );
        for path in [
            "<i32 as workspace::Ord>::max",
            "<i32 as std::cmp::PartialOrd>::max",
            "<i32 as std::cmp::Ord>::clone",
            "<T as std::cmp::Ord>::max",
            "<Option<i32> as std::cmp::Ord>::max",
        ] {
            assert!(primitive_trait(path).is_none(), "{path}");
        }
    }

    #[test]
    fn registry_operator_requires_admitted_owner_and_exact_trait_sb_77() {
        let owner = "num_bigint::BigInt".to_string();
        let types = Types {
            aliases: BTreeMap::from([(owner.clone(), owner.clone())]),
            ..Types::default()
        };
        let call = "<&num_bigint::BigInt as std::ops::Mul>::mul";
        assert_eq!(registry_operator(call, &types), Some((owner, "*")));
        assert!(registry_operator(call, &Types::default()).is_none());
        for path in [
            "<&num_bigint::BigInt as workspace::Mul>::mul",
            "<&mut num_bigint::BigInt as std::ops::Mul>::mul",
            "<&num_bigint::BigInt as std::ops::Mul>::add",
            "<&workspace::BigInt as std::ops::Mul>::mul",
        ] {
            assert!(registry_operator(path, &types).is_none(), "{path}");
        }
    }

    #[test]
    fn literal_empty_results_cannot_materialize_payloads_sb_96() {
        let result = Ty::List(Box::new(Ty::Named("Payload".into())));
        let make = |body: &str| Decl::Definition {
            name: "model".into(),
            type_parameters: vec![],
            parameters: vec![],
            result: result.render(),
            body: crate::lex::Expr::Flat(body.into()),
            axioms: vec![],
            recursive: None,
            termination: None,
            mutual: None,
        };
        assert!(literal_empty_kernel(
            &[make("(nil Payload)")],
            "model",
            &result
        ));
        assert!(!literal_empty_kernel(
            &[make("(cons item (nil Payload))")],
            "model",
            &result
        ));
        assert!(!literal_empty_kernel(
            &[make("(nil Other)")],
            "model",
            &result
        ));
        assert!(!literal_empty_kernel(
            &[make("(nil Payload)")],
            "other",
            &result
        ));
        let mut input = make("(nil Payload)");
        if let Decl::Definition { parameters, .. } = &mut input {
            parameters.push(("xs".into(), result.render()));
        }
        assert!(!literal_empty_kernel(&[input], "model", &result));
        assert!(!literal_empty_kernel(
            &[make("(nil Payload)"), make("(nil Payload)")],
            "model",
            &result
        ));
    }

    /// 38956ddd's recursive check, the oracle for the rewrite (SB-42).
    /// Nominal values retain their source schema at the MIR boundary. Inspect the
    /// dependency closure so a recursive container neither hides a mutable cell
    /// nor loses coverage merely because its immutable payload has a name.
    fn reference_value_interface(ty: &Ty, types: &Types, seen: &mut BTreeSet<String>) -> bool {
        match ty {
            Ty::Signed(_) | Ty::Scalar => false,
            Ty::Named(name) => {
                if !seen.insert(name.clone()) {
                    return true;
                }
                if let Some(fields) = types.structs.get(name) {
                    fields
                        .iter()
                        .all(|(_, t)| reference_value_interface(t, types, seen))
                } else if let Some(variants) = types.datas.get(name) {
                    variants.iter().all(|(_, fields)| {
                        fields
                            .iter()
                            .all(|(_, t)| reference_value_interface(t, types, seen))
                    })
                } else {
                    types.enums.contains_key(name)
                }
            }
            Ty::Option(t) | Ty::List(t) | Ty::Set(t, _) => {
                reference_value_interface(t, types, seen)
            }
            Ty::Outcome(a, b) | Ty::Map(a, b, _) => {
                reference_value_interface(a, types, seen)
                    && reference_value_interface(b, types, seen)
            }
            Ty::Tuple(ts) | Ty::Pair(ts) => {
                ts.iter().all(|t| reference_value_interface(t, types, seen))
            }
            Ty::Fn(ins, out) => {
                ins.iter()
                    .all(|t| reference_value_interface(t, types, seen))
                    && reference_value_interface(out, types, seen)
            }
            _ => true,
        }
    }

    /// SB-43. Ported-from: 4391afe6
    /// (`source_type_readings_keep_native_abi_and_state_boundaries_ue_65`).
    #[test]
    fn source_type_readings_keep_native_abi_and_state_boundaries_sb_43() {
        let mut types = Types::default();
        let rc = "std::rc::Rc<std::cell::RefCell<u32>>";
        assert_eq!(
            type_model(rc, &types),
            Some(Ty::Named("Prelude::RcCellRef".into()))
        );
        assert_eq!(
            super::super::lower::ty(rc, &types).unwrap(),
            Ty::Named("Prelude::RcCellRef".into())
        );
        assert_eq!(
            super::super::lower::ty("i8", &types).unwrap(),
            Ty::Signed(Some(8))
        );
        assert_eq!(super::super::lower::ty("char", &types).unwrap(), Ty::Scalar);
        for text in [
            "i8",
            "i128",
            "char",
            "std::cell::RefCell<u32>",
            "&std::cell::RefCell<u32>",
            "std::sync::Arc<std::sync::Mutex<u32>>",
            "dyn Fn(bool) -> bool",
            "custom::Rc<std::cell::RefCell<u32>>",
            "Option<i8>",
            "Vec<char>",
            "(bool, i128)",
        ] {
            assert!(type_model(text, &types).is_none(), "{text}");
        }
        types
            .structs
            .insert("Local".into(), vec![("flag".into(), Ty::Bool)]);
        assert!(type_model("Local", &types).is_none());
    }

    /// The round-based check decides as 38956ddd's recursive one on
    /// pseudo-random schemas with recursion, signed words, scalars, unknown
    /// names, data variants and enums.
    #[test]
    fn value_interface_agrees_with_the_recursive_reference_sb_42() {
        let mut state: u64 = 0x2545_f491_4f6c_dd1d;
        let mut next = |bound: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % bound
        };
        let names = ["A", "B", "C", "D", "E", "Missing"];
        fn random(next: &mut dyn FnMut(u64) -> u64, names: &[&str], depth: u32) -> Ty {
            let leaf = depth == 0;
            match next(if leaf { 5 } else { 13 }) {
                0 => Ty::Bool,
                1 => Ty::Named(names[next(names.len() as u64) as usize].to_string()),
                2 => {
                    if next(6) == 0 {
                        Ty::Signed(Some(8))
                    } else {
                        Ty::Unit
                    }
                }
                3 => {
                    if next(8) == 0 {
                        Ty::Scalar
                    } else {
                        Ty::Str
                    }
                }
                4 => Ty::Named(names[next(5) as usize].to_string()),
                5 => Ty::Option(Box::new(random(next, names, depth - 1))),
                6 => Ty::List(Box::new(random(next, names, depth - 1))),
                7 => Ty::Set(Box::new(random(next, names, depth - 1)), false),
                8 => Ty::Outcome(
                    Box::new(random(next, names, depth - 1)),
                    Box::new(random(next, names, depth - 1)),
                ),
                9 => Ty::Map(
                    Box::new(random(next, names, depth - 1)),
                    Box::new(random(next, names, depth - 1)),
                    true,
                ),
                10 => Ty::Tuple(
                    (0..next(3))
                        .map(|_| random(next, names, depth - 1))
                        .collect(),
                ),
                11 => Ty::Pair(
                    (0..next(3))
                        .map(|_| random(next, names, depth - 1))
                        .collect(),
                ),
                _ => Ty::Fn(
                    (0..next(3))
                        .map(|_| random(next, names, depth - 1))
                        .collect(),
                    Box::new(random(next, names, depth - 1)),
                ),
            }
        }
        let (mut accepted, mut refused) = (0, 0);
        for _ in 0..3000 {
            let mut types = Types::default();
            for name in &names[..5] {
                match next(4) {
                    0 => {
                        let fields = (0..next(3))
                            .map(|i| (format!("f{i}"), random(&mut next, &names, 2)))
                            .collect();
                        types.structs.insert(name.to_string(), fields);
                    }
                    1 => {
                        let variants = (0..next(3))
                            .map(|i| {
                                let fields = (0..next(3))
                                    .map(|_| (None, random(&mut next, &names, 2)))
                                    .collect();
                                (format!("V{i}"), fields)
                            })
                            .collect();
                        types.datas.insert(name.to_string(), variants);
                    }
                    2 => {
                        types.enums.insert(name.to_string(), vec!["X".to_string()]);
                    }
                    _ => {}
                }
            }
            let ty = random(&mut next, &names, 3);
            let expected = reference_value_interface(&ty, &types, &mut BTreeSet::new());
            assert_eq!(
                value_interface(&ty, &types),
                expected,
                "{ty:?} in {types:?}"
            );
            if expected {
                accepted += 1;
            } else {
                refused += 1;
            }
        }
        assert!(
            accepted > 300 && refused > 300,
            "{accepted} accepted, {refused} refused"
        );
    }

    #[test]
    fn source_models_transport_native_carriers_parametrically_sb_67() {
        let word = Ty::Signed(Some(8));
        let imported = apply(
            "std::option::Option::<i8>::map",
            &[
                ("input".into(), Ty::Option(Box::new(word.clone()))),
                ("callback".into(), Ty::Fn(vec![word], Box::new(Ty::Bool))),
            ],
            &[Some("Option<i8>".into()), None],
            &Ty::Option(Box::new(Ty::Bool)),
            &Types {
                std_paths: true,
                ..Types::default()
            },
            &[(64, vec!["test".into()])],
            &BTreeSet::new(),
            "transportedModel",
        );
        assert!(
            imported.is_some(),
            "a parametric source model lost the native word ABI"
        );
    }

    #[test]
    fn parametric_import_cannot_supply_defaults_or_discard_mutation_sb_67() {
        let word = Ty::Signed(Some(8));
        let option = Ty::Option(Box::new(word.clone()));
        assert!(apply(
            "std::option::Option::<i8>::unwrap_or_default",
            &[("input".into(), option.clone())],
            &[Some("Option<i8>".into())],
            &word,
            &Types {
                std_paths: true,
                ..Types::default()
            },
            &[],
            &BTreeSet::new(),
            "unknownDefault"
        )
        .is_none());
        assert!(apply(
            "std::option::Option::<i8>::take",
            &[("input".into(), option.clone())],
            &[Some("&mut Option<i8>".into())],
            &option,
            &Types {
                std_paths: true,
                ..Types::default()
            },
            &[],
            &BTreeSet::new(),
            "lostMutation"
        )
        .is_none());
    }

    #[test]
    fn source_semantic_calls_include_associated_forms_sb_59() {
        let types = Types {
            std_paths: true,
            ..Types::default()
        };
        let list = Ty::List(Box::new(Ty::Nat(Some(8))));
        let map = Ty::Map(Box::new(Ty::Nat(Some(8))), Box::new(Ty::Nat(Some(8))), true);
        for (path, result) in [
            ("std::string::String::new", Ty::Str),
            ("std::vec::Vec::<u8>::new", list),
            ("std::collections::BTreeMap::<u8,u8>::new", map),
        ] {
            let imported = apply(
                path,
                &[],
                &[],
                &result,
                &types,
                &[],
                &BTreeSet::new(),
                "importedFactory",
            );
            assert!(
                imported.is_some(),
                "{path}: existing source meaning was not imported"
            );
        }
        assert!(apply(
            "workspace::String::new",
            &[],
            &[],
            &Ty::Str,
            &types,
            &[],
            &BTreeSet::new(),
            "fake"
        )
        .is_none());
    }

    #[test]
    fn source_model_import_checks_recursive_schema_closure_sb_42() {
        let mut types = Types {
            std_paths: true,
            ..Types::default()
        };
        types.structs.insert(
            "Payload".into(),
            vec![
                (
                    "next".into(),
                    Ty::Option(Box::new(Ty::Named("Payload".into()))),
                ),
                ("flag".into(), Ty::Bool),
            ],
        );
        assert!(value_interface(&Ty::Named("Payload".into()), &types));
        let optional = Ty::Option(Box::new(Ty::Named("Payload".into())));
        let call = |types: &Types| {
            apply(
                "std::option::Option::<Payload>::is_some",
                &[("value".into(), optional.clone())],
                &[Some("Option<Payload>".into())],
                &Ty::Bool,
                types,
                &[(64, Vec::new())],
                &BTreeSet::new(),
                "imported",
            )
        };
        assert!(call(&types).is_some());
        // A recursive payload holding a signed word is not the source's value.
        types.structs.insert(
            "Payload".into(),
            vec![
                (
                    "next".into(),
                    Ty::Option(Box::new(Ty::Named("Payload".into()))),
                ),
                ("word".into(), Ty::Signed(Some(8))),
            ],
        );
        assert!(
            call(&types).is_none(),
            "a recursive incompatible carrier is not an exact binding"
        );
    }

    #[test]
    fn source_model_import_requires_exact_compiler_bindings_sb_42() {
        let types = Types {
            std_paths: true,
            ..Types::default()
        };
        let widths = [(64, Vec::new())];
        let taken = BTreeSet::new();
        let optional = Ty::Option(Box::new(Ty::Nat(Some(8))));
        let invoke = |path: &str, text: &str, input: Ty, result: Ty| {
            apply(
                path,
                &[("value".into(), input)],
                &[Some(text.into())],
                &result,
                &types,
                &widths,
                &taken,
                "imported",
            )
        };
        assert!(invoke(
            "std::option::Option::<u8>::unwrap_or_default",
            "Option<u8>",
            optional.clone(),
            Ty::Nat(Some(8))
        )
        .is_some());
        for (path, text, input, result) in [
            (
                "std::option::Option::<u8>::unwrap",
                "Option<u8>",
                optional.clone(),
                Ty::Nat(Some(8)),
            ),
            (
                "std::option::Option::<u8>::unwrap_or_default",
                "&mut Option<u8>",
                optional.clone(),
                Ty::Nat(Some(8)),
            ),
            (
                "local::Option::<u8>::unwrap_or_default",
                "Option<u8>",
                optional.clone(),
                Ty::Nat(Some(8)),
            ),
            (
                "<Option<u8> as local::Trait>::unwrap_or_default",
                "Option<u8>",
                optional.clone(),
                Ty::Nat(Some(8)),
            ),
            (
                "std::vec::Vec::<u8>::unwrap_or_default",
                "Option<u8>",
                optional,
                Ty::Nat(Some(8)),
            ),
            (
                "std::option::Option::<i8>::unwrap_or_default",
                "Option<i8>",
                Ty::Option(Box::new(Ty::Signed(Some(8)))),
                Ty::Signed(Some(8)),
            ),
            (
                "std::str::<impl str>::to_lowercase",
                "&str",
                Ty::Str,
                Ty::Str,
            ),
            (
                "std::str::<impl str>::to_ascii_lowercase",
                "&str",
                Ty::Str,
                Ty::Nat(Some(8)),
            ),
        ] {
            assert!(invoke(path, text, input, result).is_none(), "{path} {text}");
        }
    }
}
