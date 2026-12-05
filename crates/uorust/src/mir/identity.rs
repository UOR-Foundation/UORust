//! Import compiler-qualified calls through existing Rust type identities
//! (SB-57).
//!
//! A compiler-qualified trait call (`<Owner as Trait<Args>>::method`) binds a
//! registered source definition only where the owner and the trait, with
//! their closed type arguments, read as the same Rust types as the
//! definition's own impl names them, in the calling function's scope; the
//! method's spelling alone supplies no provider, and an identity two
//! definitions match is refused.
//!
//! Ported from PR #11 commit 5121f0ca (Alexander Flom, 2026-11-19), source
//! ID UE-79.
use crate::names::TypeIdentity;
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet};

/// A registered trait impl method's identity: its owner type, its trait
/// with its arguments, and its name.
#[derive(Clone, Debug)]
pub(crate) struct Method {
    owner: TypeIdentity,
    trait_identity: TypeIdentity,
    name: String,
    signature: Option<(Vec<TypeIdentity>, TypeIdentity)>,
}

impl Method {
    /// The identity of the method `name` of the impl of `trait_ref` for
    /// `owner`, each read by `read`; `None` where either is not closed.
    pub(crate) fn new(
        owner: &str,
        trait_ref: &str,
        name: &str,
        read: impl Fn(&str) -> Option<TypeIdentity>,
    ) -> Option<Self> {
        Some(Self {
            owner: read(owner)?,
            trait_identity: read(trait_ref)?,
            name: name.to_string(),
            signature: None,
        })
    }
    pub(crate) fn signature(
        mut self,
        inputs: &[String],
        result: &str,
        read: impl Fn(&str) -> Option<TypeIdentity>,
    ) -> Self {
        self.signature = inputs
            .iter()
            .map(|t| read(t))
            .collect::<Option<Vec<_>>>()
            .zip(read(result));
        self
    }
}

/// The definitions each source question's compiler-qualified calls bind,
/// by the question's frame and the call as the compiler prints it.
pub(crate) type Bindings = BTreeMap<String, BTreeMap<String, super::lower::Callee>>;

/// Whether `path` is a compiler-qualified trait path, `<T as Trait>::item`.
pub(crate) fn qualified(path: &str) -> bool {
    path.starts_with('<') && path.contains(" as ")
}

/// A qualified path's item name, its self type and its trait path, as
/// token text; `None` for any other path, or one whose item has arguments.
pub(crate) fn parts(callee: &str) -> Option<(String, String, String)> {
    let expr = syn::parse_str::<syn::ExprPath>(callee).ok()?;
    let qualified = expr.qself?;
    if qualified.position == 0 || qualified.position + 1 != expr.path.segments.len() {
        return None;
    }
    let mut path = expr.path;
    let name = path.segments.pop()?;
    if !matches!(name.arguments, syn::PathArguments::None) {
        return None;
    }
    Some((
        name.ident.to_string(),
        qualified.ty.to_token_stream().to_string(),
        path.segments
            .iter()
            .map(|s| s.to_token_stream().to_string())
            .collect::<Vec<_>>()
            .join("::"),
    ))
}

/// The shared definition index; each query still carries its own source
/// type scope.
pub(crate) struct Index<'a> {
    methods: BTreeMap<String, Vec<&'a super::lower::Callee>>,
}

impl<'a> Index<'a> {
    /// The registered trait methods among `callees`, by method name.
    pub(crate) fn new(callees: &'a BTreeMap<String, super::lower::Callee>) -> Self {
        let mut methods: BTreeMap<String, Vec<_>> = BTreeMap::new();
        for callee in callees.values() {
            if let Some(method) = &callee.method {
                methods.entry(method.name.clone()).or_default().push(callee);
            }
        }
        Self { methods }
    }

    /// The one definition the qualified call `callee` names, its owner and
    /// trait read by `read`; `None` where no definition or more than one
    /// matches.
    pub(crate) fn resolve(
        &self,
        callee: &str,
        read: impl Fn(&str) -> Option<TypeIdentity>,
    ) -> Option<&'a super::lower::Callee> {
        let (name, owner, reference) = parts(callee)?;
        let candidates = self.methods.get(&name)?;
        let owner = read(&owner)?;
        let trait_identity = read(&reference)?;
        let mut matching = candidates.iter().copied().filter(|callee| {
            callee.method.as_ref().is_some_and(|method| {
                method.owner.matches(&owner) && method.trait_identity.matches(&trait_identity)
            })
        });
        let selected = matching.next()?;
        matching.next().is_none().then_some(selected)
    }

    /// MIR can omit trait arguments that its concrete call signature determines.
    /// Source identities, including borrow ownership, supply those distinctions.
    pub(crate) fn resolve_call(
        &self,
        callee: &str,
        inputs: &[Option<String>],
        result: &str,
        read: impl Fn(&str) -> Option<TypeIdentity>,
    ) -> Option<&'a super::lower::Callee> {
        let (name, owner, reference) = parts(callee)?;
        let owner = read(&owner)?;
        let reference = read(&reference)?;
        let inputs = inputs
            .iter()
            .map(|t| read(t.as_deref()?))
            .collect::<Option<Vec<_>>>()?;
        let result = read(result)?;
        let mut matching = self.methods.get(&name)?.iter().copied().filter(|callee| {
            let method = callee.method.as_ref().expect("indexed method");
            let Some((parameters, returned)) = &method.signature else {
                return false;
            };
            method.owner.matches(&owner)
                && (method.trait_identity.matches(&reference)
                    || reference.bare_arguments() && method.trait_identity.same_head(&reference))
                && parameters.len() == inputs.len()
                && parameters.iter().zip(&inputs).all(|(a, b)| a.matches(b))
                && returned.matches(&result)
        });
        let selected = matching.next()?;
        matching.next().is_none().then_some(selected)
    }
}

/// The function paths a compiler body reaches: its calls' callees and the
/// function items it carries as values.
pub(crate) fn references(body: &super::IrBody) -> BTreeSet<String> {
    use super::ir::{IrConstant, IrOperand, IrRvalue, IrStatement, IrTerminator};
    fn operand(value: &IrOperand, out: &mut BTreeSet<String>) {
        if let IrOperand::Constant(IrConstant::Path(path)) = value {
            out.insert(path.clone());
        }
    }
    let mut out = BTreeSet::new();
    for block in &body.blocks {
        for statement in &block.statements {
            if let IrStatement::Assign(_, value) = statement {
                match value {
                    IrRvalue::Use(v) | IrRvalue::Unary(_, v) | IrRvalue::Cast(_, v, _) => {
                        operand(v, &mut out);
                    }
                    IrRvalue::Binary(_, a, b) => {
                        operand(a, &mut out);
                        operand(b, &mut out);
                    }
                    IrRvalue::Aggregate(_, values) => {
                        for (_, v) in values {
                            operand(v, &mut out);
                        }
                    }
                    _ => (),
                }
            }
        }
        match &block.terminator {
            IrTerminator::Call { callee, args, .. } => {
                out.insert(callee.clone());
                for arg in args {
                    operand(arg, &mut out);
                }
            }
            IrTerminator::Switch(v, _, _) | IrTerminator::Assert { condition: v, .. } => {
                operand(v, &mut out);
            }
            _ => (),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    /// SB-57: a body's references include the function items it carries
    /// as values, not only the callees it calls.
    #[test]
    fn compiler_reference_closures_include_function_values_sb_57() {
        let text = "fn caller(_1: u8) -> u8 {\n    let mut _0: u8;\n    let mut _2: fn(u8) -> u8;\n\n    bb0: {\n        _2 = const <Mark as Trait<u8>>::method;\n        _0 = <Mark as Other>::method(copy _1, const <Mark as Third>::function) -> [return: bb1, unwind continue];\n    }\n\n    bb1: {\n        return;\n    }\n}\n";
        let bodies = crate::mir::parse::bodies(text);
        assert_eq!(bodies.len(), 1);
        let refs = super::references(&bodies[0]);
        assert_eq!(
            refs,
            [
                "<Mark as Trait<u8>>::method",
                "<Mark as Other>::method",
                "<Mark as Third>::function"
            ]
            .into_iter()
            .map(str::to_string)
            .collect()
        );
    }

    /// SB-57: a qualified call binds the one registered trait method whose
    /// owner and trait, with closed arguments, it names: overloads of one
    /// generic trait and an alias stay distinct, an inherent method and a
    /// same-named unrelated trait are never chosen, and an identity two
    /// definitions share is refused.
    #[test]
    fn compiler_trait_calls_bind_by_owner_and_trait_identity_sb_57() {
        use super::super::lower::Callee;
        use std::collections::BTreeMap;
        let dir =
            std::env::temp_dir().join(format!("uorust-identity-index-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname=\"w\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            "pub struct Mark; type Wide = u16;\n\
             impl From<u8> for Mark { fn from(_n: u8) -> Mark { Mark } }\n\
             impl From<Wide> for Mark { fn from(_n: u16) -> Mark { Mark } }\n\
             impl Mark { pub fn from() -> u8 { 0 } }\n\
             pub mod other { pub trait From<T> { fn from(t: T) -> Self; }\n\
             impl From<u32> for super::Mark { fn from(_n: u32) -> super::Mark { super::Mark } } }\n\
             pub fn caller() {}\n",
        )
        .unwrap();
        let (ws, syntax) = crate::ingest::workspace(&dir, None).unwrap();
        let syntax = crate::names::read(&dir, &ws, syntax).unwrap();
        let resolver = crate::names::Resolver::new(&ws, &syntax);
        let mut callees = BTreeMap::new();
        let mut caller = None;
        for (file, source) in ws.packages[0].files.iter().enumerate() {
            for (idx, f) in source.fns.iter().enumerate() {
                if f.name == "caller" {
                    caller = Some((0, file, idx));
                }
                let method = f
                    .owner
                    .as_ref()
                    .zip(f.trait_ref.as_ref())
                    .and_then(|(o, t)| {
                        super::Method::new(o, t, &f.name, |text| {
                            resolver.source_type_identity((0, file, idx), text)
                        })
                    });
                if f.in_trait || f.name != "from" {
                    continue;
                }
                let name = format!("{}{}", f.trait_ref.as_deref().unwrap_or("inherent"), idx);
                callees.insert(
                    name.clone(),
                    Callee {
                        name,
                        outcomes: false,
                        method,
                        params: Vec::new(),
                        generic: None,
                        result: crate::lift::Ty::Bool,
                        threads: None,
                    },
                );
            }
        }
        let caller = caller.unwrap();
        let read = |text: &str| resolver.compiler_type_identity(caller, text);
        let index = super::Index::new(&callees);
        let bound = |call: &str| index.resolve(call, read).map(|c| c.name.clone());
        let named = |trait_ref: &str| {
            callees
                .keys()
                .find(|n| n.starts_with(trait_ref) && n[trait_ref.len()..].parse::<usize>().is_ok())
                .cloned()
        };
        assert_eq!(
            bound("<Mark as std::convert::From<u8>>::from"),
            named("From<u8>")
        );
        assert_eq!(
            bound("<Mark as std::convert::From<u16>>::from"),
            named("From<Wide>")
        );
        assert!(named("From<u8>").is_some() && named("From<Wide>").is_some());
        assert_eq!(
            bound("<Mark as other::From<u32>>::from"),
            named("From<u32>")
        );
        assert!(named("From<u32>").is_some());
        assert_eq!(bound("<Mark as std::convert::From<u32>>::from"), None);
        assert_eq!(bound("<Mark as std::convert::From<u64>>::from"), None);
        assert_eq!(bound("Mark::from"), None);
        // The same identity twice is refused rather than guessed.
        let mut twice = callees.clone();
        let mut copy = twice[&named("From<u8>").unwrap()].clone();
        copy.name = "copy".into();
        twice.insert("copy".into(), copy);
        let index = super::Index::new(&twice);
        assert!(index
            .resolve("<Mark as std::convert::From<u8>>::from", read)
            .is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// SB-57: a qualified path splits into its item, self type and trait;
    /// an unqualified path or an item with arguments has no parts.
    #[test]
    fn qualified_paths_split_into_owner_trait_and_item_sb_57() {
        assert_eq!(
            super::parts("<Mark as std::convert::From<u8>>::from"),
            Some((
                "from".into(),
                "Mark".into(),
                "std::convert::From < u8 >".into()
            ))
        );
        assert!(super::parts("Mark::from").is_none());
        assert!(super::parts("<Mark as Trait>::item::<u8>").is_none());
        assert!(super::qualified("<Mark as Trait>::item"));
        assert!(!super::qualified("<Mark>::item"));
    }
}
