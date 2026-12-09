//! The LexLean authoring notation, printed in the canonical layout `lexlean fmt` keeps.
//!
//! The printer only knows the declaration shapes the projection emits. A shape
//! is printed flat when the flat line fits the formatter's width and broken one
//! member per line otherwise; a `match` always breaks before each arm. The
//! layout is checked against `lexlean fmt --check` by the projection tests, so
//! a drift in the formatter shows up as a red test, never as a silent rewrite.

mod hygiene;

pub(crate) fn hygienic_declarations(decls: &mut [Decl]) {
    hygiene::declarations(decls);
}

/// The formatter's line width.
const WIDTH: usize = 100;

/// Token offsets and complete declaration blocks from the emitted module.
/// Shared by proof scoping and diagnostic attribution; neither guesses
/// a declaration from a preceding line.
struct ModuleSyntax<'a> {
    start: usize,
    finish: usize,
    tokens: Vec<(usize, usize, &'a str)>,
    blocks: Vec<(usize, usize, Option<&'a str>)>,
    names: std::collections::BTreeMap<&'a str, usize>,
    groups: std::collections::BTreeMap<&'a str, Vec<usize>>,
}

#[allow(clippy::too_many_lines)]
fn module_syntax(text: &str) -> Result<ModuleSyntax<'_>, crate::UorustError> {
    use std::collections::BTreeMap;
    let bad = |reason: &str| crate::UorustError::Tool(format!("proof closure: {reason}"));
    let begin = "\\begin{semanticmodule}";
    let end = "\\end{semanticmodule}";
    let start = text
        .find(begin)
        .ok_or_else(|| bad("missing semantic module"))?
        + begin.len();
    // The footer is recognized only outside quoted tokens, below.
    let finish;
    // Token offsets refer to the original UTF-8 bytes. Quoted content cannot
    // introduce declarations, references, braces or mutual-group fields.
    let mut tokens = Vec::new();
    let bytes = text.as_bytes();
    let mut i = start;
    loop {
        if text[i..].starts_with(end) {
            finish = i;
            break;
        }
        if i >= bytes.len() {
            return Err(bad("missing module end"));
        }
        if bytes[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let at = i;
        if bytes[i] == b'"' {
            i += 1;
            let mut closed = false;
            while i < bytes.len() {
                match bytes[i] {
                    b'\\' => i += 2,
                    b'"' => {
                        i += 1;
                        closed = true;
                        break;
                    }
                    _ => i += 1,
                }
            }
            if !closed {
                return Err(bad("unterminated string"));
            }
            tokens.push((at, i, ""));
        } else if text[i..]
            .chars()
            .next()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
        {
            for ch in text[i..].chars() {
                if !ch.is_alphanumeric() && ch != '_' {
                    break;
                }
                i += ch.len_utf8();
            }
            tokens.push((at, i, &text[at..i]));
        } else {
            let ch = text[i..]
                .chars()
                .next()
                .ok_or_else(|| bad("invalid token"))?;
            i += ch.len_utf8();
            tokens.push((at, i, &text[at..i]));
        }
    }
    let mut blocks = Vec::new();
    let mut names = BTreeMap::new();
    let mut groups: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let mut pos = 0;
    while pos < tokens.len() {
        let first = pos;
        if !matches!(
            tokens[pos].2,
            "structure" | "inductive" | "definition" | "theorem"
        ) || tokens.get(pos + 1).map(|t| t.2) != Some("{")
        {
            return Err(bad(&format!(
                "unsupported trial declaration at byte {}",
                tokens[pos].0
            )));
        }
        pos += 1;
        let mut stack = Vec::new();
        let mut name = None;
        let mut group = None;
        loop {
            let token = tokens
                .get(pos)
                .ok_or_else(|| bad("unclosed declaration"))?
                .2;
            if stack.len() == 1
                && matches!(token, "name" | "mutual")
                && tokens.get(pos + 1).map(|t| t.2) == Some(":")
            {
                let value = tokens
                    .get(pos + 2)
                    .ok_or_else(|| bad("missing field value"))?
                    .2;
                if value.is_empty()
                    || !value.chars().all(|c| c.is_alphanumeric() || c == '_')
                    || !matches!(tokens.get(pos + 3).map(|t| t.2), Some("," | "}"))
                {
                    return Err(bad("invalid declaration identity"));
                }
                if token == "name" {
                    if name.replace(value).is_some() {
                        return Err(bad("duplicate name field"));
                    }
                } else if group.replace(value).is_some() {
                    return Err(bad("duplicate mutual field"));
                }
            }
            match token {
                "{" => stack.push("}"),
                "[" => stack.push("]"),
                "(" => stack.push(")"),
                "}" | "]" | ")" if stack.pop() != Some(token) => {
                    return Err(bad("unbalanced declaration delimiters"));
                }
                _ => {}
            }
            pos += 1;
            if stack.is_empty() {
                break;
            }
        }
        let name = name.ok_or_else(|| bad("declaration has no name"))?;
        let index = blocks.len();
        if names.insert(name, index).is_some() {
            return Err(bad(&format!("duplicate declaration {name}")));
        }
        if let Some(group) = group {
            groups.entry(group).or_default().push(index);
        }
        blocks.push((first, pos, group));
    }
    Ok(ModuleSyntax {
        start,
        finish,
        tokens,
        blocks,
        names,
        groups,
    })
}

/// Only actual outer type declarations establish nominal type authority.
pub(crate) fn type_names(
    text: &str,
) -> Result<std::collections::BTreeSet<String>, crate::UorustError> {
    let module = module_syntax(text)?;
    Ok(module
        .names
        .iter()
        .filter(|(_, index)| {
            matches!(
                module.tokens[module.blocks[**index].0].2,
                "structure" | "inductive"
            )
        })
        .map(|(name, _)| (*name).to_string())
        .collect())
}

/// A diagnostic's line must be within a complete, unique declaration.
/// Blank lines and module-level metadata never belong to a function.
pub(crate) fn declaration_at_line(text: &str, line: usize) -> Option<String> {
    if line == 0 {
        return None;
    }
    let syntax = module_syntax(text).ok()?;
    let mut found = None;
    for (name, index) in syntax.names {
        let (first, last, _) = syntax.blocks[index];
        let start = text[..syntax.tokens[first].0]
            .bytes()
            .filter(|b| *b == b'\n')
            .count()
            + 1;
        let end = text[..syntax.tokens[last - 1].1]
            .bytes()
            .filter(|b| *b == b'\n')
            .count()
            + 1;
        if (start..=end).contains(&line) {
            if found.is_some() {
                return None;
            }
            found = Some(name.to_string());
        }
    }
    found
}

/// Change only the outer policy field of exact named term declarations.
pub(crate) fn with_axiom_policies(
    text: &str,
    policies: &std::collections::BTreeMap<String, Vec<String>>,
) -> Result<String, crate::UorustError> {
    let bad = |why: &str| crate::UorustError::Tool(format!("proof policy: {why}"));
    let module = module_syntax(text)?;
    let mut edits = Vec::new();
    for (name, axioms) in policies {
        let index = *module
            .names
            .get(name.as_str())
            .ok_or_else(|| bad("missing declaration"))?;
        let (first, last, _) = module.blocks[index];
        if !matches!(module.tokens[first].2, "definition" | "theorem") {
            return Err(bad("policy does not name a term declaration"));
        }
        if axioms.iter().any(|axiom| {
            axiom.split('.').any(|part| {
                let mut chars = part.chars();
                !chars
                    .next()
                    .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                    || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
            })
        }) {
            return Err(bad("invalid observed axiom identity"));
        }
        let policy = format!("[{}]", axioms.join(", "));
        let mut depth = 0;
        let mut found = None;
        for pos in first + 1..last {
            let token = module.tokens[pos].2;
            if depth == 1
                && token == "axioms"
                && module.tokens.get(pos + 1).map(|t| t.2) == Some(":")
            {
                if found.is_some() {
                    return Err(bad("duplicate policy field"));
                }
                let start = pos + 2;
                if module.tokens.get(start).map(|t| t.2) != Some("[") {
                    return Err(bad("policy is not a list"));
                }
                let end = (start + 1..last)
                    .find(|i| module.tokens[*i].2 == "]")
                    .ok_or_else(|| bad("unclosed policy list"))?;
                if module.tokens[start + 1..end]
                    .iter()
                    .any(|t| matches!(t.2, "[" | "{" | "("))
                {
                    return Err(bad("nested policy value"));
                }
                found = Some((module.tokens[start].0, module.tokens[end].1));
            }
            match token {
                "{" | "[" | "(" => depth += 1,
                "}" | "]" | ")" => depth -= 1,
                _ => {}
            }
        }
        if let Some((start, end)) = found {
            edits.push((start, end, policy));
        } else if !axioms.is_empty() {
            let at = module.tokens[last - 1].0;
            let comma = if module.tokens[last - 2].2 == "," {
                ""
            } else {
                ","
            };
            edits.push((at, at, format!("{comma} axioms: {policy}")));
        }
    }
    edits.sort_by_key(|edit| edit.0);
    let mut result = text.to_string();
    for (start, end, replacement) in edits.into_iter().rev() {
        result.replace_range(start..end, &replacement);
    }
    module_syntax(&result)?;
    Ok(result)
}

/// Keep complete emitted declarations reachable from every proof obligation.
/// Strings are opaque and mutual groups are indivisible. The retained bytes
/// are unchanged; this only scopes native trials, never full-project output.
pub(crate) fn proof_closure(text: &str, roots: &[String]) -> Result<String, crate::UorustError> {
    let closure = rooted_proof_closure(text, roots)?;
    if !roots.iter().all(|root| closure.names.contains(root)) {
        return Err(crate::UorustError::Tool(
            "proof closure: omitted root declaration".into(),
        ));
    }
    Ok(closure.text)
}

/// Exact retained proof bytes and declaration identities from one parse.
pub(crate) struct ProofClosure {
    pub(crate) text: String,
    pub(crate) names: std::collections::BTreeSet<String>,
}

pub(crate) fn rooted_proof_closure(
    text: &str,
    roots: &[String],
) -> Result<ProofClosure, crate::UorustError> {
    ProofModule::parse(text)?.closure(roots)
}

/// Parse a proof module once, then select independent rooted closures from
/// the same immutable declaration index (SB-46).
pub(crate) struct ProofModule<'a> {
    text: &'a str,
    syntax: ModuleSyntax<'a>,
    dependencies: Vec<Vec<usize>>,
}

impl<'a> ProofModule<'a> {
    pub(crate) fn parse(text: &'a str) -> Result<Self, crate::UorustError> {
        let syntax = module_syntax(text)?;
        let dependencies = syntax
            .blocks
            .iter()
            .map(|(first, last, group)| {
                let mut reached: std::collections::BTreeSet<usize> = syntax.tokens[*first..*last]
                    .iter()
                    .filter_map(|(_, _, token)| syntax.names.get(token).copied())
                    .collect();
                if let Some(group) = group {
                    reached.extend(&syntax.groups[group]);
                }
                reached.into_iter().collect()
            })
            .collect();
        Ok(Self {
            text,
            syntax,
            dependencies,
        })
    }

    pub(crate) fn closure(&self, roots: &[String]) -> Result<ProofClosure, crate::UorustError> {
        use std::collections::BTreeSet;
        let bad = |reason: &str| crate::UorustError::Tool(format!("proof closure: {reason}"));
        let ModuleSyntax {
            start,
            finish,
            tokens,
            blocks,
            names,
            ..
        } = &self.syntax;
        let text = self.text;
        let mut pending = Vec::new();
        for root in roots {
            pending.push(
                *names
                    .get(root.as_str())
                    .ok_or_else(|| bad(&format!("missing proof obligation {root}")))?,
            );
        }
        if pending.is_empty() {
            return Err(bad("empty proof obligations"));
        }
        let mut kept = BTreeSet::new();
        while let Some(index) = pending.pop() {
            if !kept.insert(index) {
                continue;
            }
            pending.extend(&self.dependencies[index]);
        }
        let retained = names
            .iter()
            .filter(|(_, index)| kept.contains(*index))
            .map(|(name, _)| name.to_string())
            .collect();
        let mut out = text[..*start].to_string();
        for index in kept {
            out.push('\n');
            let (first, last, _) = blocks[index];
            out.push_str(&text[tokens[first].0..tokens[last - 1].1]);
            out.push('\n');
        }
        out.push_str(&text[*finish..]);
        Ok(ProofClosure {
            text: out,
            names: retained,
        })
    }
}

/// An expression: a flat term, or a form whose `match` may break its arms
/// onto lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Expr {
    /// A term printed on one line.
    Flat(String),
    /// `(match scrutinee | pattern => expr ...)`.
    Match { scrutinee: String, arms: Vec<Arm> },
    /// `(if condition then a else b)` where a branch may hold a match.
    If {
        condition: Box<Expr>,
        then: Box<Expr>,
        otherwise: Box<Expr>,
    },
    /// `(let name : type := value; body)`.
    Let {
        name: String,
        ty: String,
        value: Box<Expr>,
        body: Box<Expr>,
    },
}

/// One arm of a `match`: its pattern and its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Arm {
    pub(crate) pattern: String,
    pub(crate) body: Expr,
}

impl Expr {
    /// The structured form of a term held as text: a top-level `(match
    /// scrutinee | pattern => body ...)` as a [`Expr::Match`] (its arms'
    /// bodies read the same way), so the printer lays it out as `lexlean
    /// fmt` does; any other term flat.
    pub(crate) fn read(text: &str) -> Self {
        let flat = || Self::Flat(text.to_string());
        let Some(inner) = text
            .strip_prefix("(match ")
            .and_then(|t| t.strip_suffix(')'))
        else {
            return flat();
        };
        // The pieces of `inner` between its ` | ` at depth 0, outside strings;
        // `None` when its parentheses do not close inside it.
        let mut pieces = Vec::new();
        let (mut depth, mut start, mut quoted, mut escaped) = (0i32, 0, false, false);
        let bytes = inner.as_bytes();
        for (i, &b) in bytes.iter().enumerate() {
            if quoted {
                match b {
                    _ if escaped => escaped = false,
                    b'\\' => escaped = true,
                    b'"' => quoted = false,
                    _ => {}
                }
                continue;
            }
            match b {
                b'"' => quoted = true,
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => {
                    depth -= 1;
                    if depth < 0 {
                        return flat();
                    }
                }
                b'|' if depth == 0
                    && inner[..i].ends_with(' ')
                    && inner[i + 1..].starts_with(' ') =>
                {
                    pieces.push(&inner[start..i - 1]);
                    start = i + 2;
                }
                _ => {}
            }
        }
        if depth != 0 || quoted || pieces.is_empty() {
            return flat();
        }
        pieces.push(&inner[start..]);
        let scrutinee = pieces[0].to_string();
        let mut arms = Vec::new();
        for piece in &pieces[1..] {
            let Some((pattern, body)) = piece.split_once(" => ") else {
                return flat();
            };
            arms.push(Arm {
                pattern: pattern.to_string(),
                body: Self::read(body),
            });
        }
        Self::Match { scrutinee, arms }
    }
}

/// A piece of a compound expression: fixed text or a sub-expression.
enum Piece<'a> {
    Text(String),
    Sub(&'a Expr),
}

impl Expr {
    /// No `match` or `let` anywhere: a definition holding it may print flat.
    fn is_flat(&self) -> bool {
        match self {
            Self::Flat(_) => true,
            Self::Match { .. } | Self::Let { .. } => false,
            Self::If {
                condition,
                then,
                otherwise,
            } => condition.is_flat() && then.is_flat() && otherwise.is_flat(),
        }
    }

    /// The whole expression on one line.
    pub(crate) fn flat(&self) -> String {
        match self {
            Self::Flat(text) => text.clone(),
            Self::Match { scrutinee, arms } => {
                let mut out = format!("(match {scrutinee}");
                for arm in arms {
                    out.push_str(&format!(" | {} => {}", arm.pattern, arm.body.flat()));
                }
                out.push(')');
                out
            }
            _ => self
                .pieces()
                .iter()
                .map(|p| match p {
                    Piece::Text(t) => t.clone(),
                    Piece::Sub(e) => e.flat(),
                })
                .collect(),
        }
    }

    fn pieces(&self) -> Vec<Piece<'_>> {
        match self {
            Self::If {
                condition,
                then,
                otherwise,
            } => vec![
                Piece::Text("(if ".into()),
                Piece::Sub(condition),
                Piece::Text(" then ".into()),
                Piece::Sub(then),
                Piece::Text(" else ".into()),
                Piece::Sub(otherwise),
                Piece::Text(")".into()),
            ],
            Self::Let {
                name,
                ty,
                value,
                body,
            } => vec![
                Piece::Text(format!("(let {name} : {ty} := ")),
                Piece::Sub(value),
                Piece::Text("; ".into()),
                Piece::Sub(body),
                Piece::Text(")".into()),
            ],
            _ => Vec::new(),
        }
    }

    /// The text of the expression at nesting `depth`, starting at column
    /// `col` with `trail` characters after it on its last line. A `match`
    /// stays on one line when that line fits the width; otherwise each arm
    /// starts a line indented by `4 + 2 * depth`.
    pub(crate) fn render_at(&self, depth: usize, col: usize, trail: usize) -> String {
        let flat = self.flat();
        if col + flat.len() + trail <= WIDTH {
            return flat;
        }
        match self {
            // Text too wide for its line: each `(match ...)` inside it laid
            // out as a match is above, as `lexlean fmt` lays out every match
            // whatever term holds it; text that holds none, unchanged. The
            // text after each match continues on the column the match ends.
            Self::Flat(text) => {
                let mut out = String::new();
                let (mut text, mut col) = (text.as_str(), col);
                loop {
                    // Where the first `(match ...)` of `text` outside a
                    // string starts and ends.
                    let found = 'scan: {
                        let (mut quoted, mut escaped, mut start, mut nesting) =
                            (false, false, None, 0usize);
                        for (i, &b) in text.as_bytes().iter().enumerate() {
                            if quoted {
                                match b {
                                    _ if escaped => escaped = false,
                                    b'\\' => escaped = true,
                                    b'"' => quoted = false,
                                    _ => {}
                                }
                                continue;
                            }
                            match b {
                                b'"' => quoted = true,
                                b'(' if start.is_none() && text[i..].starts_with("(match ") => {
                                    start = Some(i);
                                    nesting = 1;
                                }
                                b'(' | b'[' | b'{' if start.is_some() => nesting += 1,
                                b')' | b']' | b'}' if start.is_some() => {
                                    nesting -= 1;
                                    if nesting == 0 {
                                        break 'scan start.map(|s| (s, i + 1));
                                    }
                                }
                                _ => {}
                            }
                        }
                        None
                    };
                    let Some((start, end)) = found else {
                        out.push_str(text);
                        break out;
                    };
                    let (head, rest) = (&text[..start], &text[end..]);
                    let mut part = head.to_string();
                    let at = part.rsplit('\n').next().map_or(0, str::len);
                    let column = if part.contains('\n') { at } else { col + at };
                    part.push_str(&Self::read(&text[start..end]).render_at(
                        depth,
                        column,
                        rest.len() + trail,
                    ));
                    let at = part.rsplit('\n').next().map_or(0, str::len);
                    col = if part.contains('\n') { at } else { col + at };
                    out.push_str(&part);
                    text = rest;
                }
            }
            Self::Match { scrutinee, arms } => {
                let indent = 4 + 2 * depth;
                let mut out = format!("(match {scrutinee}");
                for (i, arm) in arms.iter().enumerate() {
                    let head = format!("{}| {} => ", " ".repeat(indent), arm.pattern);
                    let last = if i + 1 == arms.len() { trail + 1 } else { 0 };
                    out.push('\n');
                    out.push_str(&head);
                    out.push_str(&arm.body.render_at(depth + 1, head.len(), last));
                }
                out.push(')');
                out
            }
            _ => {
                let pieces = self.pieces();
                let mut out = String::new();
                for (i, piece) in pieces.iter().enumerate() {
                    match piece {
                        Piece::Text(t) => out.push_str(t),
                        Piece::Sub(e) => {
                            let after: usize = pieces[i + 1..]
                                .iter()
                                .map(|p| match p {
                                    Piece::Text(t) => t.len(),
                                    Piece::Sub(e) => e.flat().len(),
                                })
                                .sum();
                            let at = out.rsplit('\n').next().map_or(0, str::len);
                            let column = if out.contains('\n') { at } else { col + at };
                            out.push_str(&e.render_at(depth, column, after + trail));
                        }
                    }
                }
                out
            }
        }
    }
}

/// One top-level declaration.
#[derive(Clone, Debug)]
pub(crate) enum Decl {
    Structure {
        name: String,
        type_parameters: Vec<String>,
        fields: Vec<(String, String)>,
    },
    Inductive {
        name: String,
        type_parameters: Vec<String>,
        constructors: Vec<String>,
    },
    /// An inductive whose constructors carry fields: `(constructor, field
    /// types)`.
    Data {
        name: String,
        type_parameters: Vec<String>,
        constructors: Vec<(String, Vec<String>)>,
        /// The label of the mutual group the inductive is declared in.
        mutual: Option<String>,
    },
    Definition {
        name: String,
        /// Its type parameters, each a LexLean name its types write `'T`.
        type_parameters: Vec<String>,
        parameters: Vec<(String, String)>,
        result: String,
        body: Expr,
        /// The Lean axioms the definition's elaboration depends on.
        axioms: Vec<String>,
        /// The parameter a structurally recursive definition descends on.
        recursive: Option<String>,
        /// A well-founded definition's measure and, for each recursive call
        /// in pre-order, the theorem stating that the call decreases it.
        termination: Option<(String, Vec<String>)>,
        /// The label of the mutual group the definition is declared in.
        mutual: Option<String>,
    },
    Theorem {
        name: String,
        type_parameters: Vec<String>,
        parameters: Vec<(String, String)>,
        statement: String,
        proof: String,
        axioms: Vec<String>,
    },
}

impl Decl {
    pub(crate) fn name(&self) -> &str {
        match self {
            Self::Structure { name, .. }
            | Self::Inductive { name, .. }
            | Self::Data { name, .. }
            | Self::Definition { name, .. }
            | Self::Theorem { name, .. } => name,
        }
    }

    /// A record definition with no parameters.
    pub(crate) fn value(name: impl Into<String>, result: impl Into<String>, body: String) -> Self {
        Self::Definition {
            type_parameters: Vec::new(),
            name: name.into(),
            parameters: Vec::new(),
            result: result.into(),
            body: Expr::Flat(body),
            axioms: Vec::new(),
            recursive: None,
            termination: None,
            mutual: None,
        }
    }
}

/// Tokens of the emitter's own notation. Quoted content is not a reference or
/// a type variable; offsets permit binding without touching literal bytes.
fn binding_words(text: &str) -> Vec<(usize, usize, &str)> {
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i += 1;
            while i < bytes.len() {
                match bytes[i] {
                    b'\\' => i += 2,
                    b'"' => {
                        i += 1;
                        break;
                    }
                    _ => i += 1,
                }
            }
        } else if bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'_' | b'\'') {
            let start = i;
            i += 1;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'_' | b'.' | b':'))
            {
                i += 1;
            }
            out.push((start, i, &text[start..i]));
        } else {
            i += 1;
        }
    }
    out
}

/// A projection's final bare word names a record field, not a declaration.
/// Track immediate children of balanced forms; do not infer a field from a
/// substring, nested operand, quoted literal, or malformed form.
fn projection_field_offsets(text: &str) -> std::collections::BTreeSet<usize> {
    use std::collections::BTreeSet;
    struct Frame {
        close: u8,
        items: Vec<(usize, usize)>,
    }
    fn bare(word: &str) -> bool {
        let mut bytes = word.bytes();
        bytes
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
            && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
    }
    let bytes = text.as_bytes();
    let mut stack: Vec<Frame> = Vec::new();
    let mut offsets = BTreeSet::new();
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        match bytes[i] {
            b if b.is_ascii_whitespace() => i += 1,
            b'(' | b'[' | b'{' => {
                if let Some(parent) = stack.last_mut() {
                    parent.items.push((i, i + 1));
                }
                let close = match bytes[i] {
                    b'(' => b')',
                    b'[' => b']',
                    _ => b'}',
                };
                stack.push(Frame {
                    close,
                    items: Vec::new(),
                });
                i += 1;
            }
            b')' | b']' | b'}' => {
                let Some(frame) = stack.pop() else {
                    return BTreeSet::new();
                };
                if frame.close != bytes[i] {
                    return BTreeSet::new();
                }
                if frame.close == b')' {
                    if let [(head, head_end), _, (field, field_end)] = frame.items.as_slice() {
                        if &text[*head..*head_end] == "project" && bare(&text[*field..*field_end]) {
                            offsets.insert(*field);
                        }
                    }
                }
                i += 1;
            }
            b'"' => {
                i += 1;
                let mut closed = false;
                while i < bytes.len() {
                    match bytes[i] {
                        b'\\' => i += 2,
                        b'"' => {
                            i += 1;
                            closed = true;
                            break;
                        }
                        _ => i += 1,
                    }
                }
                if !closed {
                    return BTreeSet::new();
                }
                if let Some(frame) = stack.last_mut() {
                    frame.items.push((start, i));
                }
            }
            _ => {
                while i < bytes.len()
                    && !bytes[i].is_ascii_whitespace()
                    && !matches!(bytes[i], b'(' | b')' | b'[' | b']' | b'{' | b'}' | b'"')
                {
                    i += 1;
                }
                if let Some(frame) = stack.last_mut() {
                    frame.items.push((start, i));
                }
            }
        }
    }
    if stack.is_empty() {
        offsets
    } else {
        BTreeSet::new()
    }
}

/// References in the emitter's semantic fields (SB-69). Use the same word
/// boundaries and opaque strings as generic parameter binding. Metadata
/// labels, declaration names and formal binder names are not dependencies.
/// Constructor paths also name their declaring type.
pub(crate) fn declaration_references(decl: &Decl) -> std::collections::BTreeSet<String> {
    use std::collections::BTreeSet;
    fn read(text: &str, names: &mut BTreeSet<String>) {
        let fields = projection_field_offsets(text);
        for (start, _, word) in binding_words(text) {
            if fields.contains(&start) || word.starts_with('\'') || word.ends_with(':') {
                continue;
            }
            names.insert(word.to_string());
            if let Some((owner, _)) = word.split_once('.') {
                names.insert(owner.to_string());
            }
        }
    }
    let mut references = BTreeSet::new();
    match decl {
        Decl::Structure { fields, .. } => {
            for (_, ty) in fields {
                read(ty, &mut references);
            }
        }
        Decl::Inductive { .. } => {}
        Decl::Data { constructors, .. } => {
            for (_, fields) in constructors {
                for ty in fields {
                    read(ty, &mut references);
                }
            }
        }
        Decl::Definition {
            parameters,
            result,
            body,
            termination,
            ..
        } => {
            read(&body.flat(), &mut references);
            if let Some((measure, evidence)) = termination {
                read(measure, &mut references);
                for theorem in evidence {
                    read(theorem, &mut references);
                }
            }
            for (name, _) in parameters {
                references.remove(name);
            }
            for (_, ty) in parameters {
                read(ty, &mut references);
            }
            read(result, &mut references);
        }
        Decl::Theorem {
            parameters,
            statement,
            proof,
            ..
        } => {
            read(statement, &mut references);
            read(proof, &mut references);
            for (name, _) in parameters {
                references.remove(name);
            }
            for (_, ty) in parameters {
                read(ty, &mut references);
            }
        }
    }
    references.remove(decl.name());
    references
}

/// Bind generated compiler declarations by the type variables they and their
/// dependencies actually use. The SDK still checks every resulting type,
/// recursive call and proof; this pass introduces no Rust operation model.
pub(crate) fn bind_parameters(
    decls: &mut [Decl],
    aux: &mut std::collections::BTreeMap<String, Decl>,
    outer: &[String],
    main: &str,
) {
    use std::collections::{BTreeMap, BTreeSet};
    if outer.is_empty() {
        return;
    }
    let all: Vec<&Decl> = aux.values().chain(decls.iter()).collect();
    let allowed: BTreeSet<_> = outer.iter().cloned().collect();
    let texts: BTreeMap<_, _> = all
        .iter()
        .map(|d| (d.name().to_string(), render_decl(d)))
        .collect();
    let mut used: BTreeMap<String, BTreeSet<String>> = texts
        .iter()
        .map(|(n, text)| {
            let mut vars: BTreeSet<_> = binding_words(text)
                .iter()
                .filter_map(|(_, _, word)| {
                    word.strip_prefix('\'')
                        .filter(|v| allowed.contains(*v))
                        .map(str::to_string)
                })
                .collect();
            if n == main {
                vars.extend(outer.iter().cloned());
            }
            (n.clone(), vars)
        })
        .collect();
    let groups: BTreeMap<_, _> = all
        .iter()
        .filter_map(|d| match d {
            Decl::Data {
                name,
                mutual: Some(g),
                ..
            }
            | Decl::Definition {
                name,
                mutual: Some(g),
                ..
            } => Some((name.clone(), g.clone())),
            _ => None,
        })
        .collect();
    loop {
        let old = used.clone();
        for (n, text) in &texts {
            for (_, _, word) in binding_words(text) {
                let owner = word.split_once('.').map_or(word, |(n, _)| n);
                if let Some(vars) = old.get(owner) {
                    used.get_mut(n)
                        .expect("emitted declaration")
                        .extend(vars.iter().cloned());
                }
            }
            if let Some(group) = groups.get(n) {
                for (member, other) in &groups {
                    if other == group {
                        used.get_mut(n)
                            .expect("emitted declaration")
                            .extend(old[member].iter().cloned());
                    }
                }
            }
        }
        if used == old {
            break;
        }
    }
    let bindings: BTreeMap<String, Vec<String>> = used
        .into_iter()
        .map(|(n, vars)| {
            (
                n,
                outer
                    .iter()
                    .filter(|p| vars.contains(*p))
                    .cloned()
                    .collect(),
            )
        })
        .collect();
    let data: BTreeSet<_> = all
        .iter()
        .filter(|d| {
            matches!(
                d,
                Decl::Structure { .. } | Decl::Inductive { .. } | Decl::Data { .. }
            )
        })
        .map(|d| d.name().to_string())
        .collect();
    let rewrite = |text: &str, ty: bool| {
        let words = binding_words(text);
        let mut out = String::new();
        let mut at = 0;
        for (index, (start, end, word)) in words.iter().enumerate() {
            out.push_str(&text[at..*start]);
            let owner = word.split_once('.').map_or(*word, |(n, _)| n);
            let params = bindings.get(owner).filter(|p| !p.is_empty());
            let previous = index.checked_sub(1).map(|i| words[i].2);
            let after = text[*end..].trim_start();
            let head = text[..*start].trim_end().ends_with('(');
            let field = after.starts_with(":=");
            if let Some(params) = params.filter(|_| !field && !after.starts_with('[')) {
                let arguments = params.iter().map(|p| format!("'{p}")).collect::<Vec<_>>();
                if data.contains(owner)
                    && owner == *word
                    && (ty || !matches!(previous, Some("record")))
                {
                    out.push_str(&format!("({word} {})", arguments.join(" ")));
                } else if !ty
                    && (matches!(previous, Some("ctor" | "record" | "ref"))
                        || (head && !data.contains(owner)))
                {
                    out.push_str(&format!("{word} [{}]", arguments.join(", ")));
                } else {
                    out.push_str(word);
                }
            } else {
                out.push_str(word);
            }
            at = *end;
        }
        out.push_str(&text[at..]);
        out
    };
    for decl in aux.values_mut().chain(decls.iter_mut()) {
        let name = decl.name().to_string();
        let (parameters, type_parameters) = match decl {
            Decl::Structure {
                type_parameters,
                fields,
                ..
            } => {
                for (_, ty) in fields {
                    *ty = rewrite(ty, true);
                }
                (None, type_parameters)
            }
            Decl::Inductive {
                type_parameters, ..
            } => (None, type_parameters),
            Decl::Data {
                type_parameters,
                constructors,
                ..
            } => {
                for (_, fields) in constructors {
                    for ty in fields {
                        *ty = rewrite(ty, true);
                    }
                }
                (None, type_parameters)
            }
            Decl::Definition {
                type_parameters,
                parameters,
                result,
                body,
                termination,
                ..
            } => {
                *result = rewrite(result, true);
                *body = Expr::read(&rewrite(&body.flat(), false));
                if let Some((measure, _)) = termination {
                    *measure = rewrite(measure, false);
                }
                (Some(parameters), type_parameters)
            }
            Decl::Theorem {
                type_parameters,
                parameters,
                statement,
                ..
            } => {
                *statement = rewrite(statement, false);
                (Some(parameters), type_parameters)
            }
        };
        if let Some(parameters) = parameters {
            for (_, ty) in parameters {
                *ty = rewrite(ty, true);
            }
        }
        for param in &bindings[&name] {
            if !type_parameters.contains(param) {
                type_parameters.push(param.clone());
            }
        }
    }
}

/// `[a, b]` flat, or one item per line under `indent`.
fn list(key: &str, items: &[String], indent: usize, comma: bool) -> String {
    let flat = format!("{}{key}: [{}]", " ".repeat(indent), items.join(", "));
    if flat.len() + usize::from(comma) <= WIDTH || items.is_empty() {
        return flat;
    }
    let inner = " ".repeat(indent + 2);
    let mut out = format!("{}{key}: [\n", " ".repeat(indent));
    out.push_str(
        &items
            .iter()
            .map(|item| format!("{inner}{item}"))
            .collect::<Vec<_>>()
            .join(",\n"),
    );
    out.push('\n');
    out.push_str(&" ".repeat(indent));
    out.push(']');
    out
}

/// The members of a declaration, flat when the whole line fits.
fn members(
    kind: &str,
    flat_members: &[String],
    broken_members: &[String],
    flat_ok: bool,
) -> String {
    let flat = format!("{kind}{{{}}}", flat_members.join(", "));
    if flat_ok && flat.len() <= WIDTH {
        return flat;
    }
    format!("{kind}{{\n{}\n}}", broken_members.join(",\n"))
}

fn params(parameters: &[(String, String)]) -> Vec<String> {
    parameters
        .iter()
        .map(|(name, ty)| format!("{name} : {ty}"))
        .collect()
}

pub(crate) fn render_decl(decl: &Decl) -> String {
    match decl {
        Decl::Structure {
            name,
            type_parameters,
            fields,
        } => {
            let items: Vec<String> = fields
                .iter()
                .map(|(field, ty)| format!("{{name: {field}, type: {ty}}}"))
                .collect();
            let lines: Vec<String> = fields
                .iter()
                .zip(&items)
                .enumerate()
                .map(|(i, ((field, ty), item))| {
                    if 4 + item.len() + usize::from(i + 1 < items.len()) <= WIDTH {
                        item.clone()
                    } else {
                        format!("{{\n      name: {field},\n      type: {ty}\n    }}")
                    }
                })
                .collect();
            let head = [
                format!("name: {name}"),
                format!("type_parameters: [{}]", type_parameters.join(", ")),
                "parameters: []".to_string(),
            ];
            let mut flat = head.to_vec();
            flat.push(format!("fields: [{}]", items.join(", ")));
            let mut broken: Vec<String> = head.iter().map(|m| format!("  {m}")).collect();
            broken[1] = list("type_parameters", type_parameters, 2, true);
            broken.push(list("fields", &lines, 2, false));
            members("structure", &flat, &broken, true)
        }
        Decl::Inductive {
            name,
            type_parameters,
            constructors,
        } => {
            let items: Vec<String> = constructors
                .iter()
                .map(|ctor| format!("{{name: {ctor}, fields: []}}"))
                .collect();
            let head = [
                format!("name: {name}"),
                format!("type_parameters: [{}]", type_parameters.join(", ")),
                "parameters: []".to_string(),
            ];
            let mut flat = head.to_vec();
            flat.push(format!("constructors: [{}]", items.join(", ")));
            let mut broken: Vec<String> = head.iter().map(|m| format!("  {m}")).collect();
            broken[1] = list("type_parameters", type_parameters, 2, true);
            broken.push(list("constructors", &items, 2, false));
            members("inductive", &flat, &broken, true)
        }
        Decl::Data {
            name,
            type_parameters,
            constructors,
            mutual,
        } => {
            let items: Vec<String> = constructors
                .iter()
                .map(|(ctor, fields)| format!("{{name: {ctor}, fields: [{}]}}", fields.join(", ")))
                .collect();
            // A constructor too long for its line is broken one member per
            // line, its fields one per line.
            let lines: Vec<String> = constructors
                .iter()
                .zip(&items)
                .enumerate()
                .map(|(i, ((ctor, fields), item))| {
                    let comma = i + 1 < items.len();
                    if 4 + item.len() + usize::from(comma) <= WIDTH {
                        item.clone()
                    } else {
                        format!(
                            "{{\n      name: {ctor},\n{}\n    }}",
                            list("fields", fields, 6, false)
                        )
                    }
                })
                .collect();
            let head = [
                format!("name: {name}"),
                format!("type_parameters: [{}]", type_parameters.join(", ")),
                "parameters: []".to_string(),
            ];
            let mut flat = head.to_vec();
            flat.push(format!("constructors: [{}]", items.join(", ")));
            let mut broken: Vec<String> = head.iter().map(|m| format!("  {m}")).collect();
            broken[1] = list("type_parameters", type_parameters, 2, true);
            broken.push(list("constructors", &lines, 2, mutual.is_some()));
            if let Some(label) = mutual {
                flat.push(format!("mutual: {label}"));
                broken.push(format!("  mutual: {label}"));
            }
            members("inductive", &flat, &broken, true)
        }
        Decl::Definition {
            name,
            type_parameters,
            parameters,
            result,
            body,
            axioms,
            recursive,
            termination,
            mutual,
        } => {
            // A body held as text whose term is a match is laid out as one,
            // as `lexlean fmt` lays it out, whichever writer held it as text.
            let read;
            let body = match body {
                Expr::Flat(text) => {
                    read = Expr::read(text);
                    &read
                }
                other => other,
            };
            let ps = params(parameters);
            // A definition of no type parameters writes none, as `lexlean
            // fmt` leaves it.
            let generic = (!type_parameters.is_empty())
                .then(|| format!("type_parameters: [{}]", type_parameters.join(", ")));
            let mut flat = vec![format!("name: {name}")];
            flat.extend(generic.clone());
            flat.extend([
                format!("parameters: [{}]", ps.join(", ")),
                format!("result: {result}"),
                format!("body: {}", body.flat()),
            ]);
            let more = recursive.is_some() || termination.is_some() || mutual.is_some();
            let trail = usize::from(more || !axioms.is_empty());
            let mut broken = vec![format!("  name: {name}")];
            // A long type parameter list breaks one parameter a line, as
            // `lexlean fmt` writes it.
            broken.extend(generic.map(|_| list("type_parameters", type_parameters, 2, true)));
            broken.extend([
                list("parameters", &ps, 2, true),
                format!("  result: {result}"),
                format!("  body: {}", body.render_at(0, 8, trail)),
            ]);
            if !axioms.is_empty() {
                flat.push(format!("axioms: [{}]", axioms.join(", ")));
                broken.push(list("axioms", axioms, 2, more));
            }
            if let Some(label) = mutual {
                flat.push(format!("mutual: {label}"));
                broken.push(format!("  mutual: {label}"));
            }
            if let Some(arg) = recursive {
                flat.push(format!("recursive_argument: {arg}"));
                broken.push(format!("  recursive_argument: {arg}"));
            }
            if let Some((measure, evidence)) = termination {
                let clause = format!(
                    "termination: {{evidence: [{}], measure: {measure}}}",
                    evidence.join(", ")
                );
                flat.push(clause.clone());
                if 2 + clause.len() <= WIDTH {
                    broken.push(format!("  {clause}"));
                } else {
                    broken.push(format!(
                        "  termination: {{\n{},\n    measure: {measure}\n  }}",
                        list("evidence", evidence, 4, true)
                    ));
                }
            }
            members("definition", &flat, &broken, body.is_flat() && !more)
        }
        Decl::Theorem {
            name,
            type_parameters,
            parameters,
            statement,
            proof,
            axioms,
        } => {
            let ps = params(parameters);
            // A statement `(term = value)` whose term is a match breaks the
            // match's arms as a definition's body does, as `lexlean fmt`
            // lays it out (LLL1003); any other statement keeps its line.
            let stated = statement
                .strip_prefix('(')
                .and_then(|text| text.strip_suffix(')'))
                .and_then(|text| text.rsplit_once(" = "))
                .map(|(term, value)| (Expr::read(term), value))
                .filter(|(term, _)| !term.is_flat());
            let broken_statement = match &stated {
                Some((term, value)) => {
                    let rest = format!(" = {value})");
                    let term = term.render_at(0, "  statement: (".len(), rest.len() + 1);
                    format!("  statement: ({term}{rest}")
                }
                None => format!("  statement: {statement}"),
            };
            let mut broken_proof = format!("  proof: {proof}");
            if broken_proof.len() + usize::from(!axioms.is_empty()) > WIDTH {
                if let Some(definitions) = proof
                    .strip_prefix("linear_arithmetic{definitions: [")
                    .and_then(|text| text.strip_suffix("]}"))
                {
                    let definitions: Vec<String> =
                        definitions.split(", ").map(str::to_string).collect();
                    broken_proof = format!(
                        "  proof: linear_arithmetic{{\n{}\n  }}",
                        list("definitions", &definitions, 4, false)
                    );
                }
            }
            let mut flat = vec![
                format!("name: {name}"),
                format!("parameters: [{}]", ps.join(", ")),
                format!("statement: {statement}"),
                format!("proof: {proof}"),
            ];
            let mut broken = vec![
                format!("  name: {name}"),
                list("parameters", &ps, 2, true),
                broken_statement,
                broken_proof,
            ];
            if !type_parameters.is_empty() {
                flat.insert(
                    1,
                    format!("type_parameters: [{}]", type_parameters.join(", ")),
                );
                broken.insert(1, list("type_parameters", type_parameters, 2, true));
            }
            if !axioms.is_empty() {
                flat.push(format!("axioms: [{}]", axioms.join(", ")));
                broken.push(list("axioms", axioms, 2, false));
            }
            members("theorem", &flat, &broken, true)
        }
    }
}

/// A whole module.
#[derive(Clone, Debug)]
pub(crate) struct Module {
    pub(crate) name: String,
    pub(crate) glossaries: Vec<&'static str>,
    pub(crate) imports: Vec<String>,
    pub(crate) title: &'static str,
    pub(crate) decls: Vec<Decl>,
}

impl Module {
    pub(crate) fn render(&self) -> String {
        let mut out = format!("\\begin{{lexlean}}{{{}}}\n", self.name);
        for glossary in &self.glossaries {
            out.push_str(&format!("\\useglossary{{{glossary}}}\n"));
        }
        for import in &self.imports {
            out.push_str(&format!("\\importmodule{{{import}}}\n"));
        }
        out.push_str(&format!("\\title{{{}}}\n", self.title));
        out.push_str("\\begin{semanticmodule}\n");
        let decls: Vec<String> = self.decls.iter().map(render_decl).collect();
        out.push_str(&decls.join("\n\n"));
        if !decls.is_empty() {
            out.push('\n');
        }
        out.push_str("\\end{semanticmodule}\n\\end{lexlean}\n");
        out
    }

    /// The path of the module's source under `src/`.
    pub(crate) fn path(&self) -> String {
        format!("src/{}.lex.tex", self.name.replace('.', "/"))
    }
}

/// A LexLean string literal. Control characters become spaces and runs of
/// whitespace collapse, because a record name or text is one bounded line.
pub(crate) fn string(text: &str) -> String {
    format!("\"{}\"", escape(text))
}

pub(crate) fn escape(text: &str) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::with_capacity(collapsed.len());
    for c in collapsed.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// The list of the strings `items`: `(cons "a" (cons "b" (nil String)))`,
/// and a long one as balanced halves ([`crate::embed::term_list`]), since a
/// feature lists every call and acceptance row of its module and the linker
/// reads a term to a bounded depth.
pub(crate) fn string_list(items: &[String]) -> String {
    let quoted: Vec<String> = items.iter().map(|item| string(item)).collect();
    crate::embed::term_list(&quoted, "String")
}

/// `lowerCamel` from any Rust or Cargo name: `thermo-core::should_heat` ->
/// `thermoCoreShouldHeat`.
pub(crate) fn camel(parts: &[&str]) -> String {
    pascal(parts)
        .chars()
        .enumerate()
        .map(|(i, c)| if i == 0 { c.to_ascii_lowercase() } else { c })
        .collect::<String>()
}

/// `PascalCase` from any Rust or Cargo name.
pub(crate) fn pascal(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts {
        let mut upper = true;
        let mut prev_lower = false;
        for c in part.chars() {
            if !c.is_ascii_alphanumeric() {
                upper = true;
                prev_lower = false;
                continue;
            }
            if upper {
                out.push(c.to_ascii_uppercase());
                upper = false;
            } else if c.is_ascii_uppercase() && !prev_lower {
                out.push(c.to_ascii_lowercase());
            } else {
                out.push(c);
            }
            prev_lower = c.is_ascii_lowercase() || c.is_ascii_digit();
        }
    }
    if out.starts_with(|c: char| c.is_ascii_digit()) {
        format!("N{out}")
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_type_authority_uses_declarations_not_terms_sb_60() {
        let text = r#"\begin{semanticmodule}
inductive{name: Payload, constructors: [{name: Nested, fields: []}]}
structure{name: Frame, fields: [value : Payload]}
definition{name: Term, parameters: [], result: String, body: "inductive{name: Forged}"}
theorem{name: Claim, parameters: [], statement: true, proof: decide{}}
\end{semanticmodule}"#;
        assert_eq!(
            type_names(text).unwrap(),
            ["Frame".into(), "Payload".into()].into_iter().collect()
        );
        assert!(type_names(&text.replace("name: Term,", "name: Payload,")).is_err());
        assert!(type_names(&text.replace("structure{", "opaque{")).is_err());
    }

    #[test]
    fn proof_closure_keeps_transitive_types_and_mutual_groups_sb_31() {
        let text = r#"\begin{semanticmodule}
inductive{name: Shape, constructors: [{name: Item, fields: []}]}
definition{name: leaf, result: Shape, body: Shape.Item, mutual: pair}
definition{name: sibling, result: Nat, body: 0, mutual: pair}
definition{name: quoted, result: String, body: "} unrelated \" { mutual: fake"}
definition{name: root, result: Shape, body: (let note := quoted; leaf)}
definition{name: unrelated, result: Bool, body: false}
theorem{name: obligation, statement: (root = root), proof: reflexivity}
\end{semanticmodule}"#;
        let kept = proof_closure(text, &["obligation".into()]).expect("closure");
        for name in ["Shape", "leaf", "sibling", "quoted", "root", "obligation"] {
            assert!(kept.contains(&format!("name: {name},")), "{name}");
        }
        assert!(!kept.contains("definition{name: unrelated,"));
        assert!(proof_closure(text, &["missing".into()]).is_err());
        assert!(proof_closure(&text.replace("inductive{", "opaque{"), &["root".into()]).is_err());
        assert!(proof_closure(text, &[]).is_err());
    }

    #[test]
    fn policy_only_edits_preserve_quoted_terms_and_proofs_sb_62() {
        let text = r#"\begin{semanticmodule}
definition{name: root, parameters: [], result: String, body: "axioms: [Quoted]", axioms: [Old]}
theorem{name: valid, parameters: [], statement: (true = true), proof: reflexivity{}}
inductive{name: Payload, constructors: [{name: Item, fields: []}]}
\end{semanticmodule}"#;
        let policies = std::collections::BTreeMap::from([
            ("root".into(), vec!["Quot.sound".into(), "propext".into()]),
            ("valid".into(), vec!["Classical.choice".into()]),
        ]);
        let edited = with_axiom_policies(text, &policies).unwrap();
        assert!(edited.contains(r#"body: "axioms: [Quoted]""#));
        assert!(edited.contains("axioms: [Quot.sound, propext]"));
        assert!(edited.contains("proof: reflexivity{}"));
        assert!(edited.contains("axioms: [Classical.choice]"));
        assert!(with_axiom_policies(&edited, &policies).is_ok());
        for name in ["unknown", "Payload"] {
            assert!(with_axiom_policies(
                text,
                &std::collections::BTreeMap::from([(name.into(), vec![])])
            )
            .is_err());
        }
        assert!(with_axiom_policies(
            text,
            &std::collections::BTreeMap::from([("root".into(), vec!["bad]".into()])])
        )
        .is_err());
        assert!(with_axiom_policies(
            &text.replace("axioms: [Old]", "axioms: [Old], axioms: [Other]"),
            &policies
        )
        .is_err());
    }

    #[test]
    fn immutable_proof_graph_indexes_references_once_sb_89() {
        let text = r#"\begin{semanticmodule}
definition{name: leaf, result: Nat, body: 0, mutual: pair}
definition{name: sibling, result: Nat, body: 1, mutual: pair}
definition{name: root, result: Nat, body: (let note := "é🦀 hidden"; leaf)}
definition{name: hidden, result: Nat, body: 2}
\end{semanticmodule}"#;
        let index = ProofModule::parse(text).unwrap();
        assert_eq!(index.dependencies.len(), 4);
        for _ in 0..4 {
            let root = index.closure(&["root".into()]).unwrap();
            assert_eq!(
                root.names,
                std::collections::BTreeSet::from(["root".into(), "leaf".into(), "sibling".into()])
            );
            assert!(root.text.contains("é🦀 hidden"));
            assert!(!root.text.contains("definition{name: hidden,"));
            assert_eq!(index.closure(&["hidden".into()]).unwrap().names.len(), 1);
        }
        assert!(index.closure(&[]).is_err());
        assert!(index.closure(&["unknown".into()]).is_err());
    }

    #[test]
    fn rooted_membership_is_exact_and_preserves_trial_bytes_sb_46() {
        let text = r#"\begin{semanticmodule}
definition{name: αβ, result: Nat, body: 0, mutual: pair}
definition{name: sibling, result: Nat, body: 1, mutual: pair}
definition{name: root, result: Nat, body: (let note := "name: unrelated,"; αβ)}
definition{name: unrelated, result: Nat, body: 2}
\end{semanticmodule}"#;
        let roots = ["root".into()];
        let indexed = ProofModule::parse(text).unwrap();
        let closure = indexed.closure(&roots).unwrap();
        let independent = indexed.closure(&["unrelated".into()]).unwrap();
        assert_eq!(
            independent.names,
            std::collections::BTreeSet::from(["unrelated".into()])
        );
        assert_eq!(closure.text, indexed.closure(&roots).unwrap().text);
        assert_eq!(
            closure.names,
            std::collections::BTreeSet::from(["root".into(), "αβ".into(), "sibling".into()])
        );
        assert_eq!(closure.text, proof_closure(text, &roots).unwrap());
        assert!(closure.text.contains("name: unrelated,"));
        let edited = text.replace("body: 2", "body: 3");
        assert_eq!(
            closure.text,
            rooted_proof_closure(&edited, &roots).unwrap().text
        );
        let edited = text.replace("body: 0", "body: 4");
        assert_ne!(
            closure.text,
            rooted_proof_closure(&edited, &roots).unwrap().text
        );
        let malformed = text.replace("name: αβ,", "name: α β,");
        assert!(rooted_proof_closure(&malformed, &roots).is_err());
        let malformed = text.replace("name: αβ,", "name: !,");
        assert!(rooted_proof_closure(&malformed, &roots).is_err());
        assert!(rooted_proof_closure(text, &["unavailable".into()]).is_err());
    }

    #[test]
    fn proof_closure_refuses_malformed_boundaries_sb_31() {
        let text = r#"\begin{semanticmodule}
definition{name: root, result: String, body: "\end{semanticmodule} hidden"}
definition{name: hidden, result: Nat, body: 0}
\end{semanticmodule}"#;
        let kept = proof_closure(text, &["root".into()]).unwrap();
        assert!(kept.contains(r#""\end{semanticmodule} hidden""#));
        assert!(!kept.contains("definition{name: hidden,"));
        let bad = text.replace("result: Nat, body: 0}", "result: Nat, body: (0]}");
        assert!(proof_closure(&bad, &["root".into()]).is_err());
        let duplicate = text.replace("name: hidden", "name: root");
        assert!(proof_closure(&duplicate, &["root".into()]).is_err());
    }

    #[test]
    fn projection_fields_are_not_global_dependencies() {
        let refs = |body: &str| declaration_references(&Decl::value("root", "Nat", body.into()));
        assert!(!refs("(project a derives)").contains("derives"));
        assert!(refs("(project (derives a) field)").contains("derives"));
        assert!(refs("(project (project a derives) item)").contains("a"));
        assert!(!refs("(project (project a derives) item)").contains("item"));
        assert!(refs("(project (project a derives) item) derives").contains("derives"));
        assert!(refs(r#"(project "(project a derives)" field) derives"#).contains("derives"));
        assert!(refs("(project a derives extra)").contains("derives"));
        assert!(refs("(project a derives").contains("derives"));
    }

    #[test]
    fn generic_binding_follows_dependencies_and_ignores_literals_sb_45() {
        use std::collections::BTreeMap;
        let helper = Decl::Definition {
            name: "helper".into(),
            type_parameters: Vec::new(),
            parameters: vec![("x".into(), "'T".into())],
            result: "'T".into(),
            body: Expr::Flat("x".into()),
            axioms: Vec::new(),
            recursive: None,
            termination: None,
            mutual: None,
        };
        let mut aux = BTreeMap::from([("helper".into(), helper)]);
        let literal = string("'T (helper x)");
        let mut main = aux["helper"].clone();
        if let Decl::Definition { name, body, .. } = &mut main {
            *name = "main".into();
            *body = Expr::Flat("(helper x)".into());
        }
        let mut decls = vec![
            main,
            Decl::value("literal", "String", literal.clone()),
            Decl::value("independent", "Bool", "true".into()),
        ];
        bind_parameters(&mut decls, &mut aux, &["T".into()], "main");
        let Decl::Definition {
            type_parameters, ..
        } = &aux["helper"]
        else {
            panic!("helper")
        };
        assert_eq!(type_parameters, &["T"]);
        let Decl::Definition {
            type_parameters,
            body,
            ..
        } = &decls[0]
        else {
            panic!("main")
        };
        assert_eq!(type_parameters, &["T"]);
        assert_eq!(body.flat(), "(helper ['T] x)");
        let Decl::Definition {
            type_parameters,
            body,
            ..
        } = &decls[1]
        else {
            panic!("literal")
        };
        assert!(type_parameters.is_empty());
        assert_eq!(body.flat(), literal);
        let Decl::Definition {
            type_parameters, ..
        } = &decls[2]
        else {
            panic!("independent")
        };
        assert!(type_parameters.is_empty());
    }

    #[test]
    fn names_are_camel_cased_from_rust_and_cargo_names() {
        assert_eq!(
            camel(&["thermo-core", "should_heat"]),
            "thermoCoreShouldHeat"
        );
        assert_eq!(pascal(&["UorustError"]), "UorustError");
        assert_eq!(pascal(&["HTTPServer"]), "Httpserver");
        assert_eq!(pascal(&["2d"]), "N2d");
    }

    #[test]
    fn strings_are_escaped_and_collapsed() {
        assert_eq!(string("a \"b\"\n\tc\\"), "\"a \\\"b\\\" c\\\\\"");
    }

    #[test]
    fn a_match_held_as_text_is_read_into_its_arms() {
        let text = "(match (prim index xs i : (Option T)) | Option.none => (record T {a := \"|\"}) | Option.some x => (match x | T.mk y => y))";
        let Expr::Match { scrutinee, arms } = Expr::read(text) else {
            panic!("not read as a match");
        };
        assert_eq!(scrutinee, "(prim index xs i : (Option T))");
        assert_eq!(arms.len(), 2);
        assert_eq!(arms[0].pattern, "Option.none");
        assert_eq!(arms[0].body, Expr::Flat("(record T {a := \"|\"})".into()));
        assert!(matches!(arms[1].body, Expr::Match { .. }));
        assert_eq!(Expr::read(text).flat(), text);
        assert_eq!(Expr::read("(f x)"), Expr::Flat("(f x)".into()));
    }

    #[test]
    fn a_match_inside_text_too_wide_for_its_line_is_laid_out() {
        let inner = "(match xs | List.nil => xs | List.cons h t => (cons 0 t))";
        let text = format!("(record R {{a := {inner}, b := {}}})", "x".repeat(80));
        let laid = Expr::Flat(text.clone()).render_at(0, 8, 0);
        assert!(
            laid.contains(
                "{a := (match xs\n    | List.nil => xs\n    | List.cons h t => (cons 0 t)), b := "
            ),
            "{laid}"
        );
        // Text that fits, or holds no match, is unchanged.
        assert_eq!(Expr::Flat(inner.into()).render_at(0, 8, 0), inner);
        let plain = format!("(f {})", "y".repeat(120));
        assert_eq!(Expr::Flat(plain.clone()).render_at(0, 8, 0), plain);
    }

    #[test]
    fn a_short_definition_is_flat_and_a_long_one_breaks() {
        let short = Decl::value("callA", "String", string("a"));
        assert_eq!(
            render_decl(&short),
            "definition{name: callA, parameters: [], result: String, body: \"a\"}"
        );
        let long = Decl::value("callA", "String", string(&"x".repeat(80)));
        assert!(render_decl(&long).starts_with("definition{\n  name: callA,\n"));
    }

    // LLL1003 (from #11, D3 ba5379a7): a generated identity theorem states a long match inside
    // an equality. Its arms break as a definition body's do; a statement
    // that fits, or whose term is not a match, keeps its line.
    #[test]
    fn a_long_match_inside_a_stated_equality_breaks_its_arms() {
        let schema = format!("MirBoundValue{}", "a".repeat(64));
        let theorem = |statement: String| Decl::Theorem {
            type_parameters: Vec::new(),
            name: format!("{schema}Identity"),
            parameters: vec![("value".into(), "'Value".into())],
            statement,
            proof: "reflexivity{}".into(),
            axioms: Vec::new(),
        };
        let long = theorem(format!(
            "((match (ctor {schema}.Bound ['Value] value) | {schema}.Bound unbound => unbound) = value)"
        ));
        let text = render_decl(&long);
        assert!(
            text.contains(&format!(
                "\n  statement: ((match (ctor {schema}.Bound ['Value] value)\n    \
                 | {schema}.Bound unbound => unbound) = value),\n  proof: reflexivity{{}}\n}}"
            )),
            "{text}"
        );
        let short = theorem("((match v | B.Bound u => u) = v)".into());
        assert!(
            render_decl(&short).contains("\n  statement: ((match v | B.Bound u => u) = v),\n"),
            "{}",
            render_decl(&short)
        );
        let plain = format!("(({schema}Read (ctor {schema}.Bound ['Value] value)) = value)");
        assert!(render_decl(&theorem(plain.clone())).contains(&format!("  statement: {plain},")));
    }

    /// SB-13: a structure field too wide for its line, and a size-proof
    /// record whose definitions overflow it, break as `lexlean fmt` lays
    /// them out. Ported-from: adc11652
    /// (`long_type_declarations_are_canonical_without_rewriting_ue_35`);
    /// the source's `lexlean fmt --check` needs the pinned SDK and is not
    /// run here (D-1204-21).
    #[test]
    fn wide_fields_and_proof_records_break_canonically_sb_13() {
        let wide = format!("(List Behavior::Payload{})", "A".repeat(80));
        let structure = Decl::Structure {
            name: "Holder".into(),
            type_parameters: Vec::new(),
            fields: vec![
                ("overrides".into(), wide.clone()),
                ("small".into(), "Nat".into()),
            ],
        };
        let text = render_decl(&structure);
        assert!(
            text.contains(&format!(
                "    {{\n      name: overrides,\n      type: {wide}\n    }},\n    {{name: small, type: Nat}}"
            )),
            "{text}"
        );
        // Fields that fit keep their items on one line each.
        let narrow = Decl::Structure {
            name: "Holder".into(),
            type_parameters: Vec::new(),
            fields: vec![("a".into(), "Nat".into()); 12],
        };
        assert!(!render_decl(&narrow).contains("\n      name: a,"));
        let definitions: Vec<String> = (0..8)
            .map(|i| format!("sizeOfRecursiveTree{i}WithALongName"))
            .collect();
        let theorem = Decl::Theorem {
            name: "decreases".into(),
            type_parameters: Vec::new(),
            parameters: vec![("t".into(), "Tree".into())],
            statement: "(1 < 2)".into(),
            proof: format!(
                "linear_arithmetic{{definitions: [{}]}}",
                definitions.join(", ")
            ),
            axioms: vec!["propext".into()],
        };
        let text = render_decl(&theorem);
        assert!(
            text.contains("  proof: linear_arithmetic{\n    definitions: ["),
            "{text}"
        );
        assert!(text.lines().all(|line| line.len() <= WIDTH), "{text}");
    }

    // residue: `camel` and `pascal` rewritten inside the fragment the tool
    // lifts from itself; this pins what the old bodies did.

    #[test]
    fn residue_names_keep_their_case_rules_at_the_edges() {
        assert_eq!(camel(&[]), "");
        assert_eq!(camel(&["--", "_"]), "");
        assert_eq!(pascal(&[]), "");
        assert_eq!(pascal(&["--"]), "");
        // The first character only is lowered, after the digit's prefix.
        assert_eq!(camel(&["2d"]), "n2d");
        assert_eq!(camel(&["x"]), "x");
        assert_eq!(camel(&["Ab", "Cd"]), "abCd");
        assert_eq!(camel(&["r#type"]), "rType");
        // A digit after the first part is no prefix.
        assert_eq!(pascal(&["a", "2"]), "A2");
        assert_eq!(pascal(&["9", "a"]), "N9A");
        assert_eq!(camel(&["9", "a"]), "n9A");
        // Non-ASCII characters are separators.
        assert_eq!(pascal(&["é9"]), "N9");
    }
}
