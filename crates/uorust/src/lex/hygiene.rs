//! Capture-avoiding local names for the combined Behavior namespace.
//! This pass changes binders, never declaration identities or proof claims.
use super::{binding_words, render_decl, Decl, Expr};
use crate::lift::Residue;
use std::collections::{BTreeMap, BTreeSet};

type Scope = BTreeMap<String, String>;
type Edits = BTreeMap<usize, String>;
type Checked<T> = Result<T, Residue>;

/// No supported capture-avoiding reading exists for this term form.
/// The caller retains the original declaration for SDK verification.
fn unsupported(reason: &str) -> Residue {
    Residue::Form(reason.to_owned())
}

fn ident(s: &str) -> bool {
    let mut b = s.bytes();
    b.next()
        .is_some_and(|x| x.is_ascii_alphabetic() || x == b'_')
        && b.all(|x| x.is_ascii_alphanumeric() || x == b'_')
}

/// Token offsets retain exact literal and whitespace bytes. Delimiter
/// pairing identifies immediate children, not substring matches.
struct Term<'a> {
    text: &'a str,
    tokens: Vec<(usize, usize)>,
    ends: BTreeMap<usize, usize>,
}
impl<'a> Term<'a> {
    fn read(text: &'a str) -> Checked<Self> {
        let mut tokens = Vec::new();
        let mut stack = Vec::new();
        let mut ends = BTreeMap::new();
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i].is_ascii_whitespace() {
                i += 1;
                continue;
            }
            let start = i;
            let index = tokens.len();
            match bytes[i] {
                b'"' => {
                    i += 1;
                    loop {
                        match bytes.get(i) {
                            Some(b'\\') => i += 2,
                            Some(b'"') => {
                                i += 1;
                                break;
                            }
                            Some(_) => i += 1,
                            None => return Err(unsupported("unterminated literal")),
                        }
                    }
                }
                b'(' | b'[' | b'{' => {
                    stack.push((
                        index,
                        match bytes[i] {
                            b'(' => b')',
                            b'[' => b']',
                            _ => b'}',
                        },
                    ));
                    i += 1;
                }
                b')' | b']' | b'}' => {
                    let (open, close) = stack
                        .pop()
                        .ok_or_else(|| unsupported("unmatched delimiter"))?;
                    if close != bytes[i] {
                        return Err(unsupported("mismatched delimiter"));
                    }
                    ends.insert(open, index);
                    i += 1;
                }
                b if b.is_ascii_alphanumeric() || b == b'_' || b == b'\'' => {
                    i += 1;
                    while i < bytes.len() {
                        if bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' {
                            i += 1;
                        } else if bytes[i] == b':'
                            && bytes.get(i + 1) == Some(&b':')
                            && bytes
                                .get(i + 2)
                                .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
                        {
                            // Namespace separators are atomic; a single colon
                            // belongs to the surrounding ascription/binder.
                            i += 2;
                        } else if bytes[i] == b'.'
                            && bytes
                                .get(i + 1)
                                .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
                        {
                            i += 1;
                        } else {
                            break;
                        }
                    }
                }
                _ => {
                    let ch = text[i..]
                        .chars()
                        .next()
                        .ok_or_else(|| unsupported("invalid token"))?;
                    i += ch.len_utf8();
                    if let Some(op) = [
                        "<=?", "=>", ":=", "||", "&&", "<=", ">=", "<?", "=?", "->", "<->", "/\\",
                    ]
                    .iter()
                    .find(|op| text[start..].starts_with(**op))
                    {
                        i = start + op.len();
                    }
                }
            }
            tokens.push((start, i));
        }
        if !stack.is_empty() {
            return Err(unsupported("unclosed delimiter"));
        }
        Ok(Self { text, tokens, ends })
    }
    fn word(&self, i: usize) -> &str {
        let (a, b) = self.tokens[i];
        &self.text[a..b]
    }
    fn top(&self, mut a: usize, b: usize) -> Vec<usize> {
        let mut out = Vec::new();
        while a < b {
            out.push(a);
            a = self.ends.get(&a).copied().unwrap_or(a) + 1;
        }
        out
    }
    fn changed_in(&self, a: usize, b: usize, env: &Scope) -> bool {
        (a..b).any(|i| env.get(self.word(i)).is_some_and(|v| v != self.word(i)))
    }
    fn use_at(&self, i: usize, env: &Scope, edits: &mut Edits) {
        if let Some(new) = env.get(self.word(i)).filter(|v| v.as_str() != self.word(i)) {
            edits.insert(i, new.clone());
        }
    }
    fn bind_at(
        &self,
        i: usize,
        env: &mut Scope,
        edits: &mut Edits,
        h: &mut Hygiene<'_>,
    ) -> Checked<()> {
        let old = self.word(i);
        if !ident(old) {
            return Err(unsupported("unsupported binder"));
        }
        let new = h.bind(old, env);
        if new != old {
            edits.insert(i, new);
        }
        Ok(())
    }
    fn typed(
        &self,
        a: usize,
        b: usize,
        env: &mut Scope,
        edits: &mut Edits,
        h: &mut Hygiene<'_>,
    ) -> Checked<()> {
        let p = self.top(a, b);
        if p.len() < 3 || self.word(p[1]) != ":" {
            return Err(unsupported("unsupported typed binder"));
        }
        self.bind_at(p[0], env, edits, h)
    }
    fn walk(
        &self,
        mut a: usize,
        b: usize,
        env: &Scope,
        edits: &mut Edits,
        h: &mut Hygiene<'_>,
    ) -> Checked<()> {
        while a < b {
            let word = self.word(a);
            if word != "(" {
                if let Some(&end) = self.ends.get(&a) {
                    if self.changed_in(a + 1, end, env) {
                        return Err(unsupported("opaque term requires binder substitution"));
                    }
                    a = end + 1;
                } else {
                    self.use_at(a, env, edits);
                    a += 1;
                }
                continue;
            }
            let end = *self
                .ends
                .get(&a)
                .ok_or_else(|| unsupported("unclosed form"))?;
            let p = self.top(a + 1, end);
            if p.is_empty() {
                a = end + 1;
                continue;
            }
            let head = self.word(p[0]);
            let args = &p[1..];
            let find = |word: &str| {
                args.iter()
                    .position(|&i| self.word(i) == word)
                    .ok_or_else(|| unsupported("missing form delimiter"))
            };
            match head {
                "match" => {
                    let bars: Vec<_> = args
                        .iter()
                        .enumerate()
                        .filter_map(|(k, &i)| (self.word(i) == "|").then_some(k))
                        .collect();
                    let first = *bars
                        .first()
                        .ok_or_else(|| unsupported("match without branches"))?;
                    self.walk(a + 2, args[first], env, edits, h)?;
                    for (k, next) in bars.iter().copied().zip(
                        bars.iter()
                            .copied()
                            .skip(1)
                            .chain(std::iter::once(args.len())),
                    ) {
                        let arm = &args[k + 1..next];
                        let eq = arm
                            .iter()
                            .position(|&i| self.word(i) == "=>")
                            .ok_or_else(|| unsupported("match without arrow"))?;
                        if eq == 0 {
                            return Err(unsupported("match without constructor"));
                        }
                        let mut inner = env.clone();
                        for &i in &arm[1..eq] {
                            self.bind_at(i, &mut inner, edits, h)?;
                        }
                        self.walk(
                            arm[eq] + 1,
                            args.get(next).copied().unwrap_or(end),
                            &inner,
                            edits,
                            h,
                        )?;
                    }
                }
                "let" => {
                    let assign = find(":=")?;
                    let semi = find(";")?;
                    if assign < 3 || semi <= assign {
                        return Err(unsupported("unsupported let"));
                    }
                    self.walk(args[assign] + 1, args[semi], env, edits, h)?;
                    let mut inner = env.clone();
                    self.typed(args[0], args[assign], &mut inner, edits, h)?;
                    self.walk(args[semi] + 1, end, &inner, edits, h)?;
                }
                "fun" | "forall" => {
                    let arrow = find(if head == "fun" { "=>" } else { "," })?;
                    let mut inner = env.clone();
                    for &i in &args[..arrow] {
                        let close = *self
                            .ends
                            .get(&i)
                            .ok_or_else(|| unsupported("unsupported lambda binder"))?;
                        match self.word(i) {
                            "[" if head == "fun" => {
                                for q in self.top(i + 1, close) {
                                    self.use_at(q, env, edits);
                                }
                            }
                            "(" => self.typed(i + 1, close, &mut inner, edits, h)?,
                            _ => return Err(unsupported("unsupported lambda binder")),
                        }
                    }
                    self.walk(args[arrow] + 1, end, &inner, edits, h)?;
                }
                "project" => {
                    if args.len() != 2 || !ident(self.word(args[1])) {
                        return Err(unsupported("unsupported projection"));
                    }
                    self.walk(args[0], args[1], env, edits, h)?;
                }
                "record" => {
                    for &i in args.iter().skip(1) {
                        if self.word(i) == "[" {
                            continue;
                        }
                        if self.word(i) != "{" {
                            return Err(unsupported("unsupported record"));
                        }
                        let close = *self
                            .ends
                            .get(&i)
                            .ok_or_else(|| unsupported("unclosed record"))?;
                        let cols = self.top(i + 1, close);
                        let mut start = 0;
                        for stop in cols
                            .iter()
                            .enumerate()
                            .filter_map(|(k, &q)| (self.word(q) == ",").then_some(k))
                            .chain(std::iter::once(cols.len()))
                        {
                            let field = &cols[start..stop];
                            start = stop + 1;
                            if field.is_empty() {
                                continue;
                            }
                            if field.len() < 3 || self.word(field[1]) != ":=" {
                                return Err(unsupported("unsupported record field"));
                            }
                            self.walk(
                                field[1] + 1,
                                cols.get(stop).copied().unwrap_or(close),
                                env,
                                edits,
                                h,
                            )?;
                        }
                    }
                }
                "nil" | "ref" => {} // Type and explicit global reference.
                "ctor" | "checked" | "prim" => {
                    if let Some(&first) = args.first() {
                        let mut begin = first + 1;
                        if args.get(1).is_some_and(|&i| self.word(i) == "[") {
                            begin = self.ends[&args[1]] + 1;
                        }
                        let stop = if head == "prim" {
                            find(":").ok().map(|k| args[k])
                        } else if head == "checked" {
                            find("with").ok().map(|k| args[k])
                        } else {
                            None
                        };
                        self.walk(begin, stop.unwrap_or(end), env, edits, h)?;
                    }
                }
                "apply" | "if" | "cons" | "first" | "second" | "not" => {
                    self.walk(a + 2, end, env, edits, h)?
                }
                _ => {
                    let infix = args.first().map(|&i| self.word(i));
                    if infix == Some(":") {
                        if args.len() != 2 {
                            return Err(unsupported("unsupported ascription"));
                        }
                        self.walk(p[0], args[0], env, edits, h)?;
                    } else if head == "("
                        || matches!(
                            infix,
                            Some(
                                "=" | "+"
                                    | "-"
                                    | "*"
                                    | "<"
                                    | ">"
                                    | "<="
                                    | ">="
                                    | "<=?"
                                    | "&&"
                                    | "||"
                                    | ","
                                    | "->"
                                    | "<->"
                                    | "<?"
                                    | "=?"
                                    | "/"
                                    | "/\\"
                            )
                        )
                    {
                        self.walk(a + 1, end, env, edits, h)?;
                    } else {
                        // Ordinary call heads name global functions. Local function
                        // values use the explicit apply form.
                        let begin = args
                            .first()
                            .filter(|&&i| self.word(i) == "[")
                            .map_or(a + 2, |i| self.ends[i] + 1);
                        self.walk(begin, end, env, edits, h)?;
                    }
                }
            }
            a = end + 1;
        }
        Ok(())
    }
    fn finish(&self, edits: Edits) -> String {
        let mut out = self.text.to_owned();
        for (i, name) in edits.into_iter().rev() {
            let (a, b) = self.tokens[i];
            out.replace_range(a..b, &name);
        }
        out
    }
}

struct Hygiene<'a> {
    globals: &'a BTreeSet<String>,
    occupied: BTreeSet<String>,
    next: usize,
}
impl Hygiene<'_> {
    fn bind(&mut self, old: &str, env: &mut Scope) -> String {
        let new = if self.globals.contains(old) {
            loop {
                let name = format!("uorustBound{}", self.next);
                self.next += 1;
                if !self.globals.contains(&name) && self.occupied.insert(name.clone()) {
                    break name;
                }
            }
        } else {
            old.to_owned()
        };
        env.insert(old.to_owned(), new.clone());
        new
    }
    fn term(&mut self, text: &str, env: &Scope) -> Checked<String> {
        let term = Term::read(text)?;
        let mut edits = Edits::new();
        term.walk(0, term.tokens.len(), env, &mut edits, self)?;
        Ok(term.finish(edits))
    }
    fn expr(&mut self, expr: &mut Expr, env: &Scope) -> Checked<()> {
        match expr {
            Expr::Flat(text) => *text = self.term(text, env)?,
            Expr::If {
                condition,
                then,
                otherwise,
            } => {
                self.expr(condition, env)?;
                self.expr(then, env)?;
                self.expr(otherwise, env)?;
            }
            Expr::Let {
                name, value, body, ..
            } => {
                self.expr(value, env)?;
                let mut inner = env.clone();
                *name = self.bind(name, &mut inner);
                self.expr(body, &inner)?;
            }
            Expr::Match { scrutinee, arms } => {
                *scrutinee = self.term(scrutinee, env)?;
                for arm in arms {
                    let pattern = Term::read(&arm.pattern)?;
                    let mut inner = env.clone();
                    let mut edits = Edits::new();
                    let parts = pattern.top(0, pattern.tokens.len());
                    if parts.is_empty() {
                        return Err(unsupported("empty match pattern"));
                    }
                    for &i in parts.iter().skip(1) {
                        pattern.bind_at(i, &mut inner, &mut edits, self)?;
                    }
                    arm.pattern = pattern.finish(edits);
                    self.expr(&mut arm.body, &inner)?;
                }
            }
        }
        Ok(())
    }
    fn decl(&mut self, decl: &mut Decl) -> Checked<()> {
        let mut env = Scope::new();
        let parameters = match decl {
            Decl::Definition { parameters, .. } | Decl::Theorem { parameters, .. } => parameters,
            _ => return Ok(()),
        };
        for (name, _) in parameters {
            *name = self.bind(name, &mut env);
        }
        match decl {
            Decl::Definition {
                body,
                recursive,
                termination,
                ..
            } => {
                self.expr(body, &env)?;
                if let Some(arg) = recursive {
                    if let Some(new) = env.get(arg) {
                        *arg = new.clone();
                    }
                }
                if let Some((measure, _)) = termination {
                    *measure = self.term(measure, &env)?;
                }
            }
            Decl::Theorem {
                statement, proof, ..
            } => {
                *statement = self.term(statement, &env)?;
                // Proof metadata is not term syntax. Refuse an ambiguous
                // parameter substitution rather than guessing its role.
                if binding_words(proof)
                    .iter()
                    .any(|(_, _, w)| env.get(*w).is_some_and(|v| v != *w))
                {
                    return Err(unsupported("opaque proof requires binder substitution"));
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// Apply the same pass to the complete declaration set used for canonical
/// projection and proof context construction. Unsupported cases retain the
/// original declaration, including its invalid binder, for SDK refusal.
/// Never partially rewrite a declaration on failure.
pub(super) fn declarations(decls: &mut [Decl]) {
    let globals: BTreeSet<_> = decls.iter().map(|d| d.name().to_owned()).collect();
    if globals.len() != decls.len() {
        return;
    }
    for decl in decls {
        if !matches!(decl, Decl::Definition { .. } | Decl::Theorem { .. }) {
            continue;
        }
        let rendered = render_decl(decl);
        let occupied = binding_words(&rendered)
            .into_iter()
            .map(|(_, _, w)| w.to_owned())
            .collect();
        let mut h = Hygiene {
            globals: &globals,
            occupied,
            next: 0,
        };
        let mut candidate = decl.clone();
        match h.decl(&mut candidate) {
            Ok(()) => *decl = candidate,
            Err(reason) if h.next > 0 => {
                eprintln!(
                    "Behavior hygiene refused {}: {}",
                    decl.name(),
                    reason.detail()
                )
            }
            Err(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixed(body: &str, parameter: bool) -> String {
        let mut root = Decl::value("root", "Nat", body.into());
        if parameter {
            if let Decl::Definition { parameters, .. } = &mut root {
                parameters.push(("f".into(), "Nat".into()));
            }
        }
        let mut ds = vec![Decl::value("f", "Nat", "0".into()), root];
        declarations(&mut ds);
        let out = render_decl(&ds[1]);
        declarations(&mut ds);
        assert_eq!(render_decl(&ds[1]), out);
        assert_eq!(ds[0].name(), "f");
        out
    }
    #[test]
    fn unsupported_forms_retain_typed_refusal() {
        assert!(matches!(
            Term::read("("),
            Err(Residue::Form(reason)) if reason == "unclosed delimiter"
        ));
        let globals = BTreeSet::from(["f".to_owned()]);
        let mut h = Hygiene {
            globals: &globals,
            occupied: BTreeSet::new(),
            next: 0,
        };
        let mut env = Scope::new();
        h.bind("f", &mut env);
        assert!(matches!(
            h.term("[f]", &env),
            Err(Residue::Form(reason)) if reason == "opaque term requires binder substitution"
        ));
        assert_eq!(h.term("(f + 1)", &env).unwrap(), "(uorustBound0 + 1)");
    }

    #[test]
    fn scope_roles_and_freshness() {
        for (body, param, expected) in [
            (
                "(let f : Nat := (f); (f + 1))",
                false,
                "(let uorustBound0 : Nat := (f); (uorustBound0 + 1))",
            ),
            (
                "(match f | Option.some f => f | Option.none => (f))",
                false,
                "Option.some uorustBound0 => uorustBound0",
            ),
            (
                "(let f : Nat := 0; (let f : Nat := f; f))",
                false,
                "(let uorustBound1 : Nat := uorustBound0; uorustBound1)",
            ),
            ("(project f f)", true, "(project uorustBound0 f)"),
            ("(apply f (ref f))", true, "(apply uorustBound0 (ref f))"),
            (
                "(record Type {f := f})",
                true,
                "(record Type {f := uorustBound0})",
            ),
            (
                "(let f : Nat := uorustBound0; f)",
                false,
                "(let uorustBound1 : Nat := uorustBound0; uorustBound1)",
            ),
            ("(prim op f : f)", true, "(prim op uorustBound0 : f)"),
            (
                "(fun [f] (f : Nat) => f)",
                true,
                "(fun [uorustBound0] (uorustBound1 : Nat) => uorustBound1)",
            ),
            (
                "(forall (f : Nat), (f = 0))",
                false,
                "(forall (uorustBound0 : Nat), (uorustBound0 = 0))",
            ),
            (
                r#"(let f : Nat := 0; "f")"#,
                false,
                r#"(let uorustBound0 : Nat := 0; "f")"#,
            ),
        ] {
            assert!(
                fixed(body, param).contains(expected),
                "{body}: {}",
                fixed(body, param)
            );
        }
    }
    #[test]
    fn qualified_calls_and_ascription_are_distinct() {
        let term = Term::read("(Prelude::textTrim f)").unwrap();
        assert_eq!(
            (0..term.tokens.len())
                .map(|i| term.word(i))
                .collect::<Vec<_>>(),
            ["(", "Prelude::textTrim", "f", ")"]
        );
        let term = Term::read("(f:Nat)").unwrap();
        assert_eq!(
            (0..term.tokens.len())
                .map(|i| term.word(i))
                .collect::<Vec<_>>(),
            ["(", "f", ":", "Nat", ")"]
        );
        for (body, expected) in [
            ("(Prelude::textTrim f)", "(Prelude::textTrim uorustBound0)"),
            ("(Prelude::textTrim (Prelude::textTrim f))", "(Prelude::textTrim (Prelude::textTrim uorustBound0))"),
            ("(match (Prelude::textTrim f) | Option.some x => (Prelude::textTrim f) | Option.none => f)",
             "(match (Prelude::textTrim uorustBound0) | Option.some x => (Prelude::textTrim uorustBound0) | Option.none => uorustBound0)"),
            ("(record Type {f := (Prelude::textTrim f)})", "(record Type {f := (Prelude::textTrim uorustBound0)})"),
            ("(f:Nat)", "(uorustBound0:Nat)"),
            ("(Prelude::Nested::trim f)", "(Prelude::Nested::trim uorustBound0)"),
        ] {
            let globals = BTreeSet::from(["f".to_owned()]);
            let mut h = Hygiene { globals: &globals, occupied: BTreeSet::new(), next: 0 };
            let mut env = Scope::new();
            assert_eq!(h.bind("f", &mut env), "uorustBound0");
            assert_eq!(h.term(body, &env).unwrap(), expected, "{body}");
        }
    }

    #[test]
    fn retained_qualified_call_witnesses() {
        let cases = [
            ("(not (prim equal (Prelude::textTrim (project f check)) \"\" : Bool))",
             "(not (prim equal (Prelude::textTrim (project uorustBound0 check)) \"\" : Bool))"),
            ("(match (Prelude::textFirst f \"/\") | Option.none => (ctor Option.none [TupleStringString]) | Option.some at1 => (ctor Option.some [TupleStringString] (record TupleStringString {item0 := (Prelude::textSlice f 0 at1), item1 := (Prelude::textSlice f (at1 + (Prelude::textLength \"/\")) (Prelude::textLength f))})))",
             "(match (Prelude::textFirst uorustBound0 \"/\") | Option.none => (ctor Option.none [TupleStringString]) | Option.some at1 => (ctor Option.some [TupleStringString] (record TupleStringString {item0 := (Prelude::textSlice uorustBound0 0 at1), item1 := (Prelude::textSlice uorustBound0 (at1 + (Prelude::textLength \"/\")) (Prelude::textLength uorustBound0))})))"),
            ("((homedContains1 (homes) (Prelude::textTrim (project f home))) && (not (prim equal (Prelude::textTrim (project f cites)) \"\" : Bool)))",
             "((homedContains1 (homes) (Prelude::textTrim (project uorustBound0 home))) && (not (prim equal (Prelude::textTrim (project uorustBound0 cites)) \"\" : Bool)))"),
        ];
        for (body, expected) in cases {
            let mut root = Decl::value("root", "Bool", body.into());
            if let Decl::Definition { parameters, .. } = &mut root {
                parameters.push(("f".into(), "Figure".into()));
            }
            let mut ds = vec![Decl::value("f", "Nat", "0".into()), root];
            declarations(&mut ds);
            let Decl::Definition {
                parameters, body, ..
            } = &ds[1]
            else {
                panic!("definition")
            };
            assert_eq!(parameters[0].0, "uorustBound0");
            assert_eq!(body.flat(), expected);
        }
    }

    #[test]
    fn structured_expression_recursion_and_proof_refusal() {
        let mut def = Decl::value("root", "Nat", "0".into());
        if let Decl::Definition {
            parameters,
            body,
            recursive,
            termination,
            ..
        } = &mut def
        {
            parameters.push(("f".into(), "Nat".into()));
            *body = Expr::Let {
                name: "f".into(),
                ty: "Nat".into(),
                value: Box::new(Expr::Flat("f".into())),
                body: Box::new(Expr::Flat("f".into())),
            };
            *recursive = Some("f".into());
            *termination = Some(("f".into(), vec!["f".into()]));
        }
        let theorem = Decl::Theorem {
            name: "proofRoot".into(),
            type_parameters: vec![],
            parameters: vec![("f".into(), "Nat".into())],
            statement: "(f = f)".into(),
            proof: "exact{term: f}".into(),
            axioms: vec![],
        };
        let unchanged = render_decl(&theorem);
        let mut ds = vec![Decl::value("f", "Nat", "0".into()), def, theorem];
        declarations(&mut ds);
        let Decl::Definition {
            body,
            recursive,
            termination,
            ..
        } = &ds[1]
        else {
            panic!("definition")
        };
        assert_eq!(
            body.flat(),
            "(let uorustBound1 : Nat := uorustBound0; uorustBound1)"
        );
        assert_eq!(recursive.as_deref(), Some("uorustBound0"));
        assert_eq!(
            termination.as_ref().unwrap(),
            &(String::from("uorustBound0"), vec![String::from("f")])
        );
        assert_eq!(render_decl(&ds[2]), unchanged);
    }
    // The independent archived-module reader supplies these rows only in the
    // qualification harness. Exercise the real declaration pass, not a
    // second implementation of its rewriting algorithm.
    #[derive(serde::Deserialize)]
    struct CorpusRow {
        kind: String,
        name: String,
        #[serde(default)]
        type_parameters: Vec<String>,
        #[serde(default)]
        parameters: Vec<(String, String)>,
        #[serde(default)]
        axioms: Vec<String>,
        result: Option<String>,
        body: Option<String>,
        statement: Option<String>,
        proof: Option<String>,
        recursive: Option<String>,
        termination: Option<(String, Vec<String>)>,
        mutual: Option<String>,
    }

    #[test]
    #[ignore = "requires checksum-bound retained catalogue corpus"]
    fn retained_corpus_production_parity() {
        let input = std::env::var("UORUST_HYGIENE_CORPUS").expect("corpus path");
        let output = std::env::var("UORUST_HYGIENE_OUTPUT").expect("output path");
        let rows: Vec<CorpusRow> = serde_json::from_slice(&std::fs::read(input).unwrap()).unwrap();
        assert_eq!(rows.len(), 2634);
        let mut decls: Vec<Decl> = rows
            .into_iter()
            .map(|r| match r.kind.as_str() {
                "definition" => Decl::Definition {
                    name: r.name,
                    type_parameters: r.type_parameters,
                    parameters: r.parameters,
                    result: r.result.unwrap(),
                    body: Expr::Flat(r.body.unwrap()),
                    axioms: r.axioms,
                    recursive: r.recursive,
                    termination: r.termination,
                    mutual: r.mutual,
                },
                "theorem" => Decl::Theorem {
                    name: r.name,
                    type_parameters: r.type_parameters,
                    parameters: r.parameters,
                    statement: r.statement.unwrap(),
                    proof: r.proof.unwrap(),
                    axioms: r.axioms,
                },
                // Only their names participate in the hygiene pass. The harness
                // preserves every original schema byte in the replay.
                "structure" | "inductive" => Decl::Structure {
                    name: r.name,
                    type_parameters: vec![],
                    fields: vec![],
                },
                other => panic!("unexpected declaration kind {other}"),
            })
            .collect();
        declarations(&mut decls);
        let rendered: BTreeMap<String, String> = decls
            .iter()
            .filter(|d| matches!(d, Decl::Definition { .. } | Decl::Theorem { .. }))
            .map(|d| (d.name().to_owned(), render_decl(d)))
            .collect();
        declarations(&mut decls);
        for d in &decls {
            if let Some(expected) = rendered.get(d.name()) {
                assert_eq!(&render_decl(d), expected, "non-idempotent {}", d.name());
            }
        }
        std::fs::write(output, serde_json::to_vec(&rendered).unwrap()).unwrap();
    }
}
