//! Calls between core's own bodies, in core's scope: a call of a function
//! core defines is that function's own MIR, instantiated at the call's
//! types and lowered as one definition its callers share, as a std body is
//! on the workspace's path. Where core bottoms out in an intrinsic with no
//! body of its own, the call is the intrinsic's model, keyed by the
//! signature core declares it with: `size_of::<T>()` is `T`'s size in the
//! target data layout, and `const_eval_select` is the function it selects
//! at run time.

use std::collections::BTreeMap;

use super::core::CoreDecls;
use super::parse::{split_path, split_top};
use super::stdlib::{substitute, unify, Instance};

type InstanceQuery = (String, Vec<Option<String>>, String);

#[derive(Default)]
struct InstanceQueries {
    rows: std::sync::Mutex<BTreeMap<InstanceQuery, Option<Instance>>>,
}

impl InstanceQueries {
    fn lookup(
        &self,
        key: InstanceQuery,
        infer: impl FnOnce() -> Option<Instance>,
    ) -> Option<Instance> {
        // A poisoned acceleration cache has no semantic authority.
        let Ok(mut rows) = self.rows.lock() else {
            return infer();
        };
        if let Some(value) = rows.get(&key) {
            return value.clone();
        }
        let value = infer();
        // Bound process-lifetime memory. Saturation changes work only.
        if rows.len() < 4096 {
            rows.insert(key, value.clone());
        }
        value
    }
}

/// Core's bodies and declarations, for one census.
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct CoreLink {
    pub(crate) decls: CoreDecls,
    /// Each body's MIR text, by the path its dump names it by: a macro's
    /// impls share the path of the macro's text.
    pub(crate) bodies: BTreeMap<String, Vec<String>>,
    /// Source-bound unconditional blanket constant providers.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    constant_defaults: std::collections::BTreeSet<String>,
    /// For each last segment of a body's path, the paths that have it: MIR
    /// prints a path by its last segment where no other item has it.
    pub(crate) lasts: BTreeMap<String, Vec<String>>,
    /// Each impl MIR names `<impl at span>`, by its span: the last segment
    /// of the trait it implements (`None` for an inherent impl) and the
    /// type it implements it for, as its source states them. A derive's
    /// span is the trait's name alone, and a macro's names its type by a
    /// metavariable: either type is `_`, for the types its bodies name. A
    /// blanket impl's, for a parameter of its own, is `*`, every type.
    pub(crate) impls: BTreeMap<String, (Option<String>, String)>,
    /// For each impl whose type is `_`, the names its bodies' signatures
    /// mention: among them, the types a macro's or a derive's impls are
    /// for.
    pub(crate) wild: BTreeMap<String, std::collections::BTreeSet<String>>,
    /// For each impl, the methods its block declares `default fn`, which
    /// an impl that specializes it replaces.
    defaults: BTreeMap<String, std::collections::BTreeSet<String>>,
    /// The paths of inherent methods named by their impl's type
    /// (`time::Duration::saturating_sub`): methods, not free functions.
    methods: std::collections::BTreeSet<String>,
    /// For a macro's impls whose trait is a metavariable, each body's
    /// trait, where its expansion order tells it.
    traits: BTreeMap<String, Vec<Option<String>>>,
    /// Each body's impl's index (`{impl#N}`) for each of its texts, in
    /// the order `bodies` holds them.
    index: BTreeMap<String, Vec<Option<u64>>>,
    /// The root of core's sources (rust-src), whose `library/core/src`
    /// declares the constant items no dump holds.
    #[serde(skip)]
    root: Option<std::path::PathBuf>,
    #[serde(skip)]
    origin: Option<String>,
    /// Every type a local of any of core's bodies has, as its dump prints
    /// it: the instances a call into another module's body needs in scope.
    pub(crate) locals: std::collections::BTreeSet<String>,
}

impl CoreLink {
    pub(crate) fn library_origin(&self) -> Option<&str> {
        self.origin.as_deref()
    }

    pub(crate) fn source_callable(&self, callee: &str, module: &str) -> Option<String> {
        let origin = self.library_origin()?;
        let parts = split_path(callee);
        if parts.len() < 2
            || parts[0].starts_with('<')
            || matches!(parts[0], "std" | "core" | "alloc")
        {
            return None;
        }
        let owner = self
            .decls
            .compiler_type_in(module, &parts[..parts.len() - 1].join("::"));
        let owner = owner.strip_prefix("crate::").unwrap_or(&owner);
        let path = owner.split('<').next()?.trim_end_matches("::");
        let mut schemas = self
            .decls
            .structs
            .iter()
            .filter(|schema| schema.path == path);
        if schemas.next().is_none()
            || schemas.next().is_some()
            || !self.methods.contains(&format!("{path}::{}", parts.last()?))
        {
            return None;
        }
        Some(format!("{origin}::{owner}::{}", parts.last()?))
    }

    /// Retain preferred graph; only absence permits another exact capture.
    pub(crate) fn imported_library_instance(
        &self,
        callee: &str,
        texts: &[Option<String>],
        dest: &str,
    ) -> Option<(&CoreLink, Instance)> {
        if let Some(instance) = self.imported_instance(callee, texts, dest) {
            return Some((self, instance));
        }
        if ![
            "std::", "core::", "alloc::", "<std::", "<core::", "<alloc::",
        ]
        .iter()
        .any(|prefix| callee.starts_with(prefix))
        {
            return None;
        }
        let preferred = compiler_library()?;
        let std_owner = callee.starts_with("std::") || callee.starts_with("<std::");
        let sources = [Some(preferred), compiler_alloc_library()]
            .into_iter()
            .chain(
                std_owner
                    .then_some(())
                    .into_iter()
                    .map(|()| compiler_std_library()),
            );
        for source in sources.flatten() {
            if source.target != preferred.target
                || source.data_layout != preferred.data_layout
                || source.compiler_commit != preferred.compiler_commit
                || std::ptr::eq(self, &source.graph)
            {
                continue;
            }
            if let Some(instance) = source.graph.imported_instance(callee, texts, dest) {
                return Some((&source.graph, instance));
            }
        }
        None
    }

    /// The link of core's dumps `texts` (one body each), with core's
    /// declarations. A library-qualified span reads from `root`; a
    /// crate-relative span reads only from `own_root`, never another
    /// library's same-named source file (SB-03; source UE-23 of PR #11,
    /// Alexander Flom, 10c8ef5d).
    pub(crate) fn new<'t>(
        decls: CoreDecls,
        root: &std::path::Path,
        own_root: &std::path::Path,
        texts: impl IntoIterator<Item = (&'t str, &'t String)>,
    ) -> Self {
        let source_file = |file: &str| {
            if std::path::Path::new(file).is_absolute() || file.starts_with("library/") {
                root.join(file)
            } else {
                own_root.join(file)
            }
        };
        let mut bodies: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut lasts: BTreeMap<String, Vec<String>> = BTreeMap::new();
        // Each body's impl's index among its module's impls, `{impl#N}` in
        // the name of the file rustc dumps it to: the order the impls'
        // items are made in, a macro's in the order of its expansions.
        let mut index: BTreeMap<String, Vec<Option<u64>>> = BTreeMap::new();
        for (name, text) in texts {
            // A dump names its body `// MIR for `path` before ..`.
            let Some(path) = text
                .lines()
                .next()
                .and_then(|l| l.strip_prefix("// MIR for `"))
                .and_then(|r| Some(&r[..r.find("` ")?]))
            else {
                continue;
            };
            if path.contains("{closure") || path.contains("promoted[") {
                continue;
            }
            let last = split_path(path).last().copied().unwrap_or(path).to_string();
            let same = bodies.entry(path.to_string()).or_default();
            if same.is_empty() {
                lasts.entry(last).or_default().push(path.to_string());
            }
            same.push(text.clone());
            let n = name.rfind("{impl#").and_then(|at| {
                let r = &name[at + "{impl#".len()..];
                r[..r.find('}')?].parse().ok()
            });
            index.entry(path.to_string()).or_default().push(n);
        }
        // A method of an inherent impl, as MIR prints its calls: by the
        // impl's type (`fmt::Formatter::write_str`), where its dump names it
        // by the impl's span. A trait's impl keeps its span alone: its calls
        // name the trait.
        let mut sources: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut aliases: Vec<(String, Vec<String>)> = Vec::new();
        for (path, texts) in &bodies {
            let mut inherent = path.contains("<impl at ");
            let mut rest = path.as_str();
            while let Some(at) = rest.find("<impl at ") {
                let after = &rest[at + "<impl at ".len()..];
                let Some(end) = after.find('>') else {
                    inherent = false;
                    break;
                };
                let span = &after[..end];
                rest = &after[end + 1..];
                let header = span.split_once(':').and_then(|(file, range)| {
                    let (from, to) = range.split_once(": ")?;
                    let (l1, c1) = from.split_once(':')?;
                    let (l2, c2) = to.split_once(':')?;
                    let (l1, c1, l2, c2): (usize, usize, usize, usize) = (
                        l1.parse().ok()?,
                        c1.parse().ok()?,
                        l2.parse().ok()?,
                        c2.parse().ok()?,
                    );
                    let lines = sources.entry(file.to_string()).or_insert_with(|| {
                        std::fs::read_to_string(source_file(file))
                            .map(|t| t.lines().map(str::to_string).collect())
                            .unwrap_or_default()
                    });
                    let mut text = String::new();
                    for l in l1..=l2 {
                        let chars: Vec<char> = lines.get(l.checked_sub(1)?)?.chars().collect();
                        let from = if l == l1 { c1.saturating_sub(1) } else { 0 };
                        let to = if l == l2 {
                            c2.saturating_sub(1).min(chars.len())
                        } else {
                            chars.len()
                        };
                        text.extend(chars.get(from..to)?);
                        text.push(' ');
                    }
                    Some(text)
                });
                match header {
                    Some(h) if h.trim_start().starts_with("impl") && !h.contains(" for ") => {}
                    _ => inherent = false,
                }
            }
            if inherent {
                if let Some(resolved) = super::resolve_impls(root, own_root, path) {
                    aliases.push((resolved, texts.clone()));
                }
            }
        }
        let mut methods = std::collections::BTreeSet::new();
        for (resolved, texts) in aliases {
            methods.insert(resolved.clone());
            bodies.entry(resolved).or_insert(texts);
        }
        // Each impl's header, read from the source its span names.
        let mut impls = BTreeMap::new();
        let mut defaults: BTreeMap<String, std::collections::BTreeSet<String>> = BTreeMap::new();
        for path in bodies.keys() {
            let mut rest = path.as_str();
            while let Some(at) = rest.find("<impl at ") {
                let after = &rest[at + "<impl at ".len()..];
                let Some(end) = after.find('>') else {
                    break;
                };
                let span = &after[..end];
                rest = &after[end + 1..];
                if impls.contains_key(span) {
                    continue;
                }
                // `file:l1:c1: l2:c2`, lines and columns from one.
                let Some((file, range)) = span.split_once(':') else {
                    continue;
                };
                let nums: Vec<usize> = range
                    .split([':', ' '])
                    .filter(|n| !n.is_empty())
                    .filter_map(|n| n.parse().ok())
                    .collect();
                let [l1, c1, l2, c2] = nums.as_slice() else {
                    continue;
                };
                let lines = sources.entry(file.to_string()).or_insert_with(|| {
                    std::fs::read_to_string(source_file(file))
                        .unwrap_or_default()
                        .lines()
                        .map(str::to_string)
                        .collect()
                });
                let mut src = String::new();
                for l in *l1..=*l2 {
                    let chars: Vec<char> =
                        lines.get(l - 1).map_or(Vec::new(), |t| t.chars().collect());
                    let from = if l == *l1 { c1 - 1 } else { 0 };
                    let to = if l == *l2 {
                        (c2 - 1).min(chars.len())
                    } else {
                        chars.len()
                    };
                    src.extend(chars.get(from.min(to)..to).into_iter().flatten());
                    src.push(' ');
                }
                // The methods the impl's block declares `default`: an impl
                // another specializes.
                let mut block = String::new();
                let mut depth = 0i64;
                'scan: for (n, line) in lines.iter().enumerate().skip(l2 - 1) {
                    let from = if n + 1 == *l2 { c2 - 1 } else { 0 };
                    for c in line.chars().skip(from) {
                        match c {
                            '{' => depth += 1,
                            '}' => {
                                depth -= 1;
                                if depth == 0 {
                                    break 'scan;
                                }
                            }
                            _ => {}
                        }
                        if depth > 0 {
                            block.push(c);
                        }
                    }
                    block.push(' ');
                }
                let words: Vec<&str> = block.split_whitespace().collect();
                for (i, w) in words.iter().enumerate() {
                    if *w == "default" {
                        let rest = &words[i + 1..];
                        let at = rest.iter().position(|w| *w == "fn").filter(|at| *at <= 2);
                        if let Some(name) = at.and_then(|at| rest.get(at + 1)) {
                            let name = name.split(['(', '<']).next().unwrap_or(name);
                            defaults
                                .entry(span.to_string())
                                .or_default()
                                .insert(name.to_string());
                        }
                    }
                }
                let head = src.trim();
                let head = head.strip_prefix("unsafe ").unwrap_or(head);
                let entry = match head.strip_prefix("impl") {
                    Some(h) if !h.starts_with(|c: char| c.is_alphanumeric() || c == '_') => {
                        // `impl<'a, T: X>`: the impl's own generics skipped.
                        let mut depth = 0i64;
                        let mut start = 0;
                        if h.trim_start().starts_with('<') {
                            for (i, c) in h.char_indices() {
                                match c {
                                    '<' => depth += 1,
                                    '>' if depth > 0 && !h[..i].ends_with('-') => {
                                        depth -= 1;
                                        if depth == 0 {
                                            start = i + 1;
                                            break;
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        let params = &h[..start];
                        let h = h[start..].split(" where").next().unwrap_or("").trim();
                        let h = h.strip_prefix("const ").unwrap_or(h).trim();
                        match h.split_once(" for ") {
                            Some((tr, ty)) => {
                                let tr = tr.trim().trim_start_matches('!');
                                let tr = tr.split('<').next().unwrap_or(tr);
                                let tr = tr.rsplit("::").next().unwrap_or(tr).trim();
                                // A macro's trait named by a metavariable is
                                // any trait.
                                let tr = if tr.contains('$') { "_" } else { tr };
                                let ty = ty.trim();
                                // A blanket impl, for a parameter of its
                                // own, is for every type: `*`.
                                let blanket = params
                                    .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                                    .any(|w| !w.is_empty() && w == ty);
                                // A macro's type is `_` where its head is a
                                // metavariable; `NonZero<$Int>` keeps its own.
                                let meta = ty.split('<').next().unwrap_or(ty).contains('$');
                                let ty = if meta {
                                    "_"
                                } else if blanket {
                                    "*"
                                } else {
                                    ty
                                };
                                (Some(tr.to_string()), ty.to_string())
                            }
                            None if h.split('<').next().unwrap_or(h).contains('$') => {
                                (None, "_".to_string())
                            }
                            None => (None, h.to_string()),
                        }
                    }
                    // A derive's span: the trait's name.
                    _ => (
                        Some(head.rsplit("::").next().unwrap_or(head).to_string()),
                        "_".to_string(),
                    ),
                };
                impls.insert(span.to_string(), entry);
            }
        }
        let mut wild: BTreeMap<String, std::collections::BTreeSet<String>> = BTreeMap::new();
        for (path, texts) in &bodies {
            let Some(at) = path.rfind("<impl at ") else {
                continue;
            };
            let after = &path[at + "<impl at ".len()..];
            let Some(span) = after.find('>').map(|e| &after[..e]) else {
                continue;
            };
            if impls.get(span).is_none_or(|(_, ty)| ty != "_") {
                continue;
            }
            for text in texts {
                let Some(head) = text.lines().find_map(|l| l.strip_prefix("fn ")) else {
                    continue;
                };
                // Every name its signature's types mention: a body that
                // takes no `self` may name its type only inside another
                // (`Result<Self, E>`).
                let types = head.get(head.find('(').unwrap_or(0)..).unwrap_or("");
                let types = types.split(|c: char| !(c.is_alphanumeric() || c == '_'));
                wild.entry(span.to_string())
                    .or_default()
                    .extend(types.filter(|w| !w.is_empty()).map(str::to_string));
            }
        }
        // The trait of each of the impls a macro writes with its trait a
        // metavariable (`impl fmt::$Trait for $Unsigned`), which MIR names
        // by the one span: the macro's invocations in its file, in order,
        // bind the metavariable; for one type, its impls' indices, in
        // order, are those invocations' that are for it.
        let mut traits: BTreeMap<String, Vec<Option<String>>> = BTreeMap::new();
        // A text's tokens: a word, a literal, `$name` (its fragment kind
        // dropped), or one punctuation character.
        let tokens = |t: &str| -> Vec<String> {
            let cs: Vec<char> = t.chars().collect();
            let word = |c: char| c.is_alphanumeric() || c == '_';
            let mut out = Vec::new();
            let mut i = 0;
            while i < cs.len() {
                let c = cs[i];
                if c.is_whitespace() {
                    i += 1;
                } else if c == '"' || (c == 'b' && cs.get(i + 1) == Some(&'"')) {
                    let start = i;
                    i += if c == 'b' { 2 } else { 1 };
                    while i < cs.len() && cs[i] != '"' {
                        i += if cs[i] == '\\' { 2 } else { 1 };
                    }
                    i += 1;
                    out.push(cs[start..i.min(cs.len())].iter().collect());
                } else if word(c) || (c == '$' && cs.get(i + 1).is_some_and(|c| word(*c))) {
                    let start = i;
                    i += 1;
                    while i < cs.len() && word(cs[i]) {
                        i += 1;
                    }
                    out.push(cs[start..i].iter().collect());
                    // `$name:kind`: the kind is the matcher's, not a token.
                    if c == '$'
                        && cs.get(i) == Some(&':')
                        && cs.get(i + 1).is_some_and(|c| word(*c))
                    {
                        i += 1;
                        while i < cs.len() && word(cs[i]) {
                            i += 1;
                        }
                    }
                } else {
                    out.push(c.to_string());
                    i += 1;
                }
            }
            out
        };
        for (path, texts) in &bodies {
            let Some(at) = path.rfind("<impl at ") else {
                continue;
            };
            let after = &path[at + "<impl at ".len()..];
            let Some(span) = after.find('>').map(|e| &after[..e]) else {
                continue;
            };
            let (Some((Some(tr), _)), Some(idx)) = (impls.get(span), index.get(path)) else {
                continue;
            };
            if tr != "_" || texts.len() < 2 {
                continue;
            }
            let Some((file, range)) = span.split_once(':') else {
                continue;
            };
            let Some(l1) = range
                .split(':')
                .next()
                .and_then(|n| n.parse::<usize>().ok())
            else {
                continue;
            };
            let Some(lines) = sources.get(file) else {
                continue;
            };
            let Some(header) = lines.get(l1.saturating_sub(1)) else {
                continue;
            };
            // The impl's trait and type, as metavariables or tokens.
            let head = tokens(header);
            let Some(for_at) = head.iter().position(|t| t == "for") else {
                continue;
            };
            let Some(trait_var) = head[..for_at].iter().find(|t| t.starts_with('$')).cloned()
            else {
                continue;
            };
            let type_var = head.get(for_at + 1).filter(|t| t.starts_with('$')).cloned();
            // The macro it is in, and the matcher of the arm before it.
            let Some(def) = (0..l1).rev().find(|n| lines[*n].contains("macro_rules!")) else {
                continue;
            };
            let name = tokens(&lines[def]).get(2).cloned().unwrap_or_default();
            let Some(arm) = (def..l1)
                .rev()
                .find(|n| lines[*n].trim_start().starts_with('(') && lines[*n].contains("=>"))
            else {
                continue;
            };
            let matcher = tokens(&lines[arm]);
            let matcher = &matcher[1..matcher.iter().rposition(|t| t == ")").unwrap_or(1)];
            let Some(ti) = matcher.iter().position(|t| *t == trait_var) else {
                continue;
            };
            let yi = type_var.and_then(|v| matcher.iter().position(|t| *t == v));
            // Each invocation's trait, and its type where it names one.
            let mut calls: Vec<(String, Option<String>)> = Vec::new();
            for (n, line) in lines.iter().enumerate() {
                let ts = tokens(line);
                let Some(bang) = ts.windows(2).position(|w| w[0] == name && w[1] == "!") else {
                    continue;
                };
                if n == def
                    || !matches!(ts.get(bang + 2).map(String::as_str), Some("{" | "(" | "["))
                {
                    continue;
                }
                let args = &ts[bang + 3..];
                // A matcher that is one repetition, `$($tr:ident),*`: each
                // of the invocation's items, split at the separator outside
                // brackets, binds the metavariable once, in order.
                let close = (matcher.first().map(String::as_str) == Some("$")
                    && matcher.get(1).map(String::as_str) == Some("("))
                .then(|| {
                    let mut depth = 0i64;
                    matcher.iter().enumerate().skip(1).find_map(|(j, t)| {
                        depth += match t.as_str() {
                            "(" | "[" | "{" => 1,
                            ")" | "]" | "}" => -1,
                            _ => 0,
                        };
                        (depth == 0).then_some(j)
                    })
                })
                .flatten()
                .filter(|c| ti > 1 && ti < *c);
                let items: Vec<&[String]> = match close {
                    Some(c) => {
                        let sep = matcher
                            .get(c + 1)
                            .filter(|t| !matches!(t.as_str(), "*" | "+" | "?"));
                        let mut depth = 0i64;
                        let mut out = Vec::new();
                        let mut from = 0;
                        for (j, a) in args.iter().enumerate() {
                            match a.as_str() {
                                "(" | "[" | "{" => depth += 1,
                                ")" | "]" | "}" if depth == 0 => {
                                    out.push(&args[from..j]);
                                    from = args.len();
                                    break;
                                }
                                ")" | "]" | "}" => depth -= 1,
                                _ if depth == 0 && Some(a) == sep => {
                                    out.push(&args[from..j]);
                                    from = j + 1;
                                }
                                _ => {}
                            }
                        }
                        if from < args.len() {
                            out.push(&args[from..]);
                        }
                        out.into_iter().filter(|i| !i.is_empty()).collect()
                    }
                    None => vec![args],
                };
                // Within a repetition, the metavariables' places in it.
                let (skip, ti) = close.map_or((0, ti), |_| (2, ti - 2));
                let yi = yi.and_then(|i| i.checked_sub(skip));
                for args in items {
                    // The tokens before the trait's are the matcher's literals.
                    let literal = matcher[skip..skip + ti]
                        .iter()
                        .zip(args)
                        .all(|(m, a)| m.starts_with('$') || m == a);
                    if let (true, Some(t)) = (literal, args.get(ti)) {
                        let ty = yi.and_then(|i| args.get(i)).filter(|t| !t.starts_with('$'));
                        calls.push((t.clone(), ty.cloned()));
                    }
                }
            }
            // Each body's type: its first parameter's, `&` dropped.
            let ty_of = |text: &String| -> Option<String> {
                let head = text.lines().find_map(|l| l.strip_prefix("fn "))?;
                let first = head[head.find('(')? + 1..].split([',', ')']).next()?;
                let t = first
                    .split_once(": ")?
                    .1
                    .trim_start_matches('&')
                    .trim_start_matches("mut ");
                Some(t.rsplit("::").next().unwrap_or(t).to_string())
            };
            let mut tags = vec![None; texts.len()];
            let types: std::collections::BTreeSet<Option<String>> =
                texts.iter().map(ty_of).collect();
            for t in types {
                let Some(t) = t else { continue };
                let mut own: Vec<(u64, usize)> = texts
                    .iter()
                    .enumerate()
                    .filter(|(_, x)| ty_of(x).as_deref() == Some(t.as_str()))
                    .filter_map(|(i, _)| Some((idx.get(i).copied().flatten()?, i)))
                    .collect();
                own.sort_unstable();
                let theirs: Vec<&String> = calls
                    .iter()
                    .filter(|(_, ty)| ty.as_ref().is_none_or(|ty| *ty == t))
                    .map(|(tr, _)| tr)
                    .collect();
                if own.len() == theirs.len() {
                    for ((_, i), tr) in own.iter().zip(theirs) {
                        tags[*i] = Some(tr.clone());
                    }
                }
            }
            traits.insert(path.clone(), tags);
        }
        let locals = bodies
            .values()
            .flatten()
            .flat_map(|t| t.lines())
            .filter_map(|l| {
                let l = l.trim().strip_prefix("let ")?;
                let l = l.strip_prefix("mut ").unwrap_or(l);
                Some(l.strip_suffix(';')?.split_once(": ")?.1.to_string())
            })
            .collect();
        CoreLink {
            decls,
            bodies,
            lasts,
            impls,
            wild,
            defaults,
            methods,
            traits,
            index,
            constant_defaults: Default::default(),
            root: Some(root.to_path_buf()),
            origin: None,
            locals,
        }
    }

    /// The path of the body a call names, as MIR prints it with its
    /// generic arguments erased.
    pub(crate) fn path(&self, erased: &str) -> Option<String> {
        if self.bodies.contains_key(erased) || self.decls.intrinsics.contains(erased) {
            return Some(erased.to_string());
        }
        let tail = format!("::{erased}");
        let last = split_path(erased).last().copied().unwrap_or(erased);
        if let Some([one]) = self.lasts.get(last).map(Vec::as_slice) {
            if one.ends_with(&tail) {
                return Some(one.clone());
            }
        }
        // A bare name, as MIR prints a free function its caller has in
        // scope: the one free function or intrinsic core declares by it,
        // where methods of the same name are not free.
        if !erased.contains("::") {
            let mut free = self.decls.generics.keys().filter(|p| {
                split_path(p).last() == Some(&erased)
                    && !self.methods.contains(*p)
                    && (self.bodies.contains_key(*p) || self.decls.intrinsics.contains(*p))
            });
            if let (Some(p), None) = (free.next(), free.next()) {
                return Some(p.clone());
            }
        }
        // A path MIR prints by its last segments, which one body's path ends.
        let mut ends = self.bodies.keys().filter(|p| p.ends_with(&tail));
        match (ends.next(), ends.next()) {
            (Some(p), None) => Some(p.clone()),
            _ => None,
        }
    }

    /// The generic parameters of `path` bound by a call `callee` with
    /// arguments and destination of the types MIR prints: the call's type
    /// arguments in the order the signature declares the parameters, then
    /// what the arguments' types bind.
    pub(crate) fn bind(
        &self,
        path: &str,
        callee: &str,
        head: Option<(&[&str], &str)>,
        arg_texts: &[Option<String>],
        dest: &str,
    ) -> Option<BTreeMap<String, String>> {
        let mut generics = BTreeMap::new();
        // The type arguments of the callee's last segment, `size_of::<u8>`
        // binding `u8`.
        let last = split_path(callee).last().copied().unwrap_or_default();
        let explicit: Vec<String> = match last.find("::<") {
            Some(at) => split_top(last[at + 3..].strip_suffix('>').unwrap_or(""), ',')
                .into_iter()
                .map(|a| a.trim().to_string())
                .filter(|a| !a.is_empty() && !a.starts_with('\''))
                .collect(),
            None => Vec::new(),
        };
        // A method's own parameters, which core's declarations do not
        // list, are bound by its arguments' types alone.
        if let (false, Some(names)) = (explicit.is_empty(), self.decls.generics.get(path)) {
            if names.len() != explicit.len() {
                return None;
            }
            generics.extend(names.iter().cloned().zip(explicit));
        }
        if let Some((params, ret)) = head {
            if params.len() != arg_texts.len() {
                return None;
            }
            for (p, a) in params.iter().zip(arg_texts) {
                let (_, pt) = p.split_once(": ")?;
                if let Some(a) = a {
                    unify(pt, a, &mut generics)?;
                }
            }
            // A destination the call does not type binds nothing.
            if !dest.is_empty() {
                unify(ret, dest, &mut generics)?;
            }
        }
        // A trait's default method: the trait's parameters, which the
        // call's `<X as Trait<A>>` binds.
        let as_trait = callee
            .strip_prefix('<')
            .and_then(|r| r.rsplit_once(">::"))
            .and_then(|(q, _)| q.split_once(" as "))
            .map(|(_, tr)| tr);
        if let (Some(names), Some(tr)) = (
            path.rsplit_once("::")
                .and_then(|(t, _)| self.decls.trait_params.get(t)),
            as_trait,
        ) {
            let last = split_path(tr).last().copied().unwrap_or(tr);
            let args: Vec<String> = last
                .find('<')
                .and_then(|at| last[at + 1..].strip_suffix('>'))
                .map(|r| {
                    split_top(r, ',')
                        .into_iter()
                        .map(|a| a.trim().to_string())
                        .filter(|a| !a.is_empty() && !a.starts_with('\''))
                        .collect()
                })
                .unwrap_or_default();
            if names.len() == args.len() {
                for (n, a) in names.iter().zip(args) {
                    generics.entry(n.clone()).or_insert(a);
                }
            }
        }
        // MIR prints a type without the trailing arguments its defaults
        // give (`ControlFlow<bool>` for `ControlFlow<bool, ()>`): a
        // parameter the signature names in their place takes the default.
        if let Some((params, ret)) = head {
            let mut work: Vec<(String, String)> = params
                .iter()
                .zip(arg_texts)
                .filter_map(|(p, a)| Some((p.split_once(": ")?.1.to_string(), a.clone()?)))
                .collect();
            if !dest.is_empty() {
                work.push((ret.to_string(), dest.to_string()));
            }
            let parts = |t: &str| -> Option<(String, Vec<String>)> {
                let t = t.trim().trim_start_matches('&').trim_start_matches("mut ");
                let last = split_path(t).last().copied()?;
                let at = last.find('<')?;
                let args = split_top(last[at + 1..].strip_suffix('>')?, ',')
                    .into_iter()
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty() && !x.starts_with('\''))
                    .collect();
                Some((last[..at].trim_end_matches("::").to_string(), args))
            };
            while let Some((p, a)) = work.pop() {
                let (Some((pn, pa)), Some((an, aa))) = (parts(&p), parts(&a)) else {
                    continue;
                };
                if pn != an {
                    continue;
                }
                work.extend(pa.iter().cloned().zip(aa.iter().cloned()));
                let Some(Some(ds)) = self.decls.defaults.get(&pn) else {
                    continue;
                };
                for (j, x) in pa.iter().enumerate().skip(aa.len()) {
                    let bare = x.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
                    if let (true, Some(Some(d))) = (bare && !generics.contains_key(x), ds.get(j)) {
                        let d = super::stdlib::substitute(d, &generics);
                        generics.insert(x.clone(), d);
                    }
                }
            }
        }
        // A type the signature names by its own name (`Argument<'_>`,
        // printed `fmt::rt::Argument<'_>` at the call) binds no parameter.
        generics.retain(|k, v| split_path(v).last().copied() != Some(k.as_str()));
        Some(generics)
    }

    /// Core's own body of `callee`, its generic parameters bound by the
    /// call's type arguments and the types of its arguments and
    /// destination; `None` when core has no body for it or a parameter its
    /// body names stays unbound.
    ///
    /// A method MIR names by its impl's type, `<X as Trait>::m` or
    /// `<impl X>::m`, is the one method `m` of an impl whose signature the
    /// call's types instantiate.
    pub(crate) fn imported_instance(
        &self,
        callee: &str,
        texts: &[Option<String>],
        dest: &str,
    ) -> Option<Instance> {
        // Only successfully validated immutable graph owners have caches.
        for source in [
            CORE_LIBRARY.get(),
            ALLOC_LIBRARY.get(),
            CAPTURED_CORE_LIBRARY.get(),
            STD_LIBRARY.get(),
        ]
        .into_iter()
        .flatten()
        .flatten()
        {
            if std::ptr::eq(self, &source.graph) {
                let key = (callee.to_string(), texts.to_vec(), dest.to_string());
                return source
                    .queries
                    .lookup(key, || self.imported_instance_uncached(callee, texts, dest));
            }
        }
        self.imported_instance_uncached(callee, texts, dest)
    }

    fn imported_instance_uncached(
        &self,
        callee: &str,
        texts: &[Option<String>],
        dest: &str,
    ) -> Option<Instance> {
        if self.library_origin() == Some("std") && !self.std_owner_matches(callee) {
            return None;
        }
        // Preserve explicit foreign namespace refusal. Only standard roots
        // or a relative call from an already bound compiler body reach here.
        let name = callee
            .strip_prefix("std::")
            .or_else(|| callee.strip_prefix("core::"))
            .or_else(|| {
                (self.library_origin() == Some("alloc"))
                    .then(|| callee.strip_prefix("alloc::"))
                    .flatten()
            })
            .unwrap_or(callee);
        let erased = super::lower::erase(name);
        if !name.starts_with('<')
            && erased.contains("::")
            && self.path(&erased).is_none()
            && !callee.starts_with("std::")
            && !callee.starts_with("core::")
        {
            return None;
        }
        let name = self.decls.compiler_type(name);
        let texts: Vec<_> = texts
            .iter()
            .map(|t| t.as_deref().map(|t| self.decls.compiler_type(t)))
            .collect();
        let dest = self.decls.compiler_type(dest);
        self.instance(&name, &texts, &dest)
    }

    /// A std capture is a last-resort provider, not a leaf-name oracle.
    /// Its internal relative calls must also bind a declaration or exact body.
    fn std_owner_matches(&self, callee: &str) -> bool {
        if ["core::", "alloc::", "<core::", "<alloc::"]
            .iter()
            .any(|p| callee.starts_with(p))
        {
            return false;
        }
        let erased = super::lower::erase(callee);
        let name = erased.strip_prefix("std::").unwrap_or(&erased);
        let canonical = self.decls.compiler_type(name);
        if !name.starts_with('<') && self.bodies.contains_key(&canonical) {
            return true;
        }
        let receiver = if let Some((_, owner, reference)) = super::identity::parts(&erased) {
            let trait_path = self.decls.compiler_type(&reference);
            if !super::core::unique_trait_leaf(&self.decls, &trait_path) {
                return false;
            }
            owner
        } else {
            let Some((owner, method)) = name.rsplit_once("::") else {
                return false;
            };
            let canonical = self.decls.compiler_type(owner);
            if !self.methods.contains(&format!("{canonical}::{method}")) {
                return false;
            }
            owner.to_string()
        };
        let canonical = self.decls.compiler_type(&receiver);
        super::core::unique_compiler_record(&self.decls, &canonical)
    }

    pub(crate) fn instance(
        &self,
        callee: &str,
        arg_texts: &[Option<String>],
        dest: &str,
    ) -> Option<Instance> {
        let erased = super::lower::erase(callee);
        // A destination typed by a projection (`<char as Pattern>::Searcher<'_>`)
        // names no type the signature's own can be read against.
        let dest = if dest.trim_start().starts_with('<') && dest.contains(" as ") {
            ""
        } else {
            dest
        };
        let signature = |text: &str| -> Option<(Vec<String>, String)> {
            let head = text.lines().find_map(|l| l.strip_prefix("fn "))?;
            let open = head.find('(')?;
            let close = head.rfind(") -> ")?;
            let params = split_top(&head[open + 1..close], ',')
                .into_iter()
                .filter(|p| !p.trim().is_empty())
                .map(str::to_string)
                .collect();
            Some((
                params,
                head[close + ") -> ".len()..]
                    .trim_end_matches(" {")
                    .trim()
                    .to_string(),
            ))
        };
        // The type an impl is for, by its head: a path's last segment, or
        // the kind of a pointer, slice or array.
        let type_head = |t: &str| -> String {
            let t = t.trim();
            for k in ["*const ", "*mut ", "&mut ", "&", "[", "("] {
                if t.starts_with(k) {
                    return k.trim().to_string();
                }
            }
            let name = t.split('<').next().unwrap_or(t).trim_end_matches("::");
            name.rsplit("::").next().unwrap_or(name).to_string()
        };
        // The impl a method's path names it in: its last `<impl at span>`.
        let impl_of = |p: &str| -> Option<(String, &(Option<String>, String))> {
            let at = p.rfind("<impl at ")?;
            let after = &p[at + "<impl at ".len()..];
            let span = &after[..after.find('>')?];
            Some((span.to_string(), self.impls.get(span)?))
        };
        // Whether the impl at `span`, for `ty`, may be for a type of head
        // `x`: a `_` impl is for the types its bodies take.
        let is_for = |span: &str, ty: &str, x: &str| {
            if ty == "*" {
                true
            } else if ty == "_" {
                self.wild.get(span).is_none_or(|w| w.contains(x))
            } else {
                type_head(ty) == x
            }
        };
        let segs = split_path(&erased);
        let method = segs.last().copied().unwrap_or_default();
        // `<X as Trait>::m`: a method of an impl of `Trait`, never an
        // inherent one; `X::m` or `<impl X>::m`: a method of an inherent impl
        // of `X`'s type.
        let qualified = erased
            .strip_prefix('<')
            .and_then(|r| r.rsplit_once(">::"))
            .and_then(|(q, _)| q.split_once(" as "))
            .map(|(x, tr)| {
                let tr = tr.split('<').next().unwrap_or(tr);
                (
                    x.to_string(),
                    tr.rsplit("::").next().unwrap_or(tr).to_string(),
                )
            });
        let inherent: Option<String> = match segs.as_slice() {
            [.., x, _] if qualified.is_none() => Some(
                x.strip_prefix("<impl ")
                    .and_then(|r| r.strip_suffix('>'))
                    .map_or_else(|| type_head(x), type_head),
            ),
            _ => None,
        };
        let candidates = || -> Vec<String> {
            self.lasts
                .get(method)
                .into_iter()
                .flatten()
                .filter(|p| match (impl_of(p), &qualified, &inherent) {
                    (Some((span, (Some(t), ty))), Some((x, tr)), _) => {
                        (t == tr || t == "_") && is_for(&span, ty, &type_head(x))
                    }
                    (Some((span, (None, ty))), None, Some(x)) => is_for(&span, ty, x),
                    _ => false,
                })
                .cloned()
                .collect()
        };
        let paths: Vec<String> = match self.path(&erased) {
            Some(p) if qualified.is_none() => vec![p],
            _ => {
                let mut found = candidates();
                // An impl of the trait the call names is chosen over one of
                // a trait a macro names by a metavariable, both for `X`'s
                // own type; a blanket impl is weighed after fitting.
                let named =
                    |p: &String| impl_of(p).is_some_and(|(_, (t, _))| t.as_deref() != Some("_"));
                let blanket = |p: &String| impl_of(p).is_some_and(|(_, (_, ty))| ty == "*");
                if found.iter().any(|p| named(p) && !blanket(p)) {
                    found.retain(|p| named(p) || blanket(p));
                }
                // A specializing impl is chosen over the impl whose
                // `default fn` it replaces.
                let general = |p: &String| {
                    impl_of(p).is_some_and(|(span, _)| {
                        self.defaults.get(&span).is_some_and(|d| d.contains(method))
                    })
                };
                if found.iter().any(|p| !general(p)) {
                    found.retain(|p| !general(p));
                }
                // An impl that does not define `m` has the trait's provided
                // body, its `Self` the impl's type.
                if let (true, Some((x, tr))) = (found.is_empty(), &qualified) {
                    let implemented = self.impls.iter().any(|(span, (t, ty))| {
                        matches!(t.as_deref(), Some(t) if t == tr || t == "_")
                            && is_for(span, ty, &type_head(x))
                    });
                    if implemented {
                        found = self
                            .lasts
                            .get(method)
                            .into_iter()
                            .flatten()
                            .filter(|p| {
                                let s = split_path(p);
                                !p.contains("<impl") && s.len() >= 2 && s[s.len() - 2] == tr
                            })
                            .cloned()
                            .collect();
                    }
                }
                found
            }
        };
        let named_trait = qualified.as_ref().map(|(_, tr)| tr.clone());
        let fits = paths.iter().flat_map(|p| {
            let tags = self.traits.get(p);
            let named_trait = named_trait.clone();
            self.bodies
                .get(p)
                .into_iter()
                .flatten()
                .enumerate()
                // A body whose trait its expansion tells is the named
                // trait's only.
                .filter(move |(i, _)| {
                    match (
                        tags.and_then(|t| t.get(*i)).cloned().flatten(),
                        &named_trait,
                    ) {
                        (Some(t), Some(n)) => t == *n,
                        _ => true,
                    }
                })
                .map(|(_, text)| text)
                .filter_map(move |text| {
                    let (params, ret) = signature(text)?;
                    let params: Vec<&str> = params.iter().map(String::as_str).collect();
                    let g = self.bind(p, callee, Some((&params, &ret)), arg_texts, dest)?;
                    // A name the signature binds is one of the body's own
                    // parameters, the bare names its locals' types mention, not
                    // a type rustc prints by its bare name, or one the source
                    // declares it with.
                    // The bare names of its signature's types too, which a
                    // body may mention nowhere else.
                    let mut sig = String::new();
                    for t in params
                        .iter()
                        .filter_map(|p| p.split_once(": "))
                        .map(|(_, t)| t)
                    {
                        sig.push_str(&format!("let _: {t};\n"));
                    }
                    sig.push_str(&format!("let _: {ret};\n"));
                    let mut own = super::core::canonical_bindings(text, &|_| false, &|_| None);
                    own.extend(super::core::canonical_bindings(&sig, &|_| false, &|_| None));
                    let declares = self.decls.generics.get(p.as_str());
                    // A default method's trait's parameters, which bind
                    // only where the body names them.
                    let traits = p
                        .rsplit_once("::")
                        .and_then(|(t, _)| self.decls.trait_params.get(t));
                    let mut g = g;
                    g.retain(|k, _| !traits.is_some_and(|d| d.contains(k)) || own.contains_key(k));
                    let param = |k: &String| {
                        own.contains_key(k)
                            || k == "Self"
                            || declares.is_some_and(|d| d.contains(k))
                    };
                    // A type rustc prints by its bare name binds itself:
                    // `ByteStr` is `bstr::ByteStr`.
                    let itself = |k: &String, v: &String| {
                        let v = v.trim_start_matches('&').trim_start_matches("mut ");
                        let v = v.split('<').next().unwrap_or(v);
                        v.rsplit("::").next() == Some(k.as_str())
                    };
                    let declared = g.iter().any(|(k, v)| {
                        !itself(k, v)
                            && (!param(k) || self.decls.structs.iter().any(|s| s.name() == k))
                    });
                    g.retain(|k, v| param(k) && !itself(k, v));
                    // A type the signature prints by its path is the type of that
                    // path: `range::RangeInclusive<T>` is not
                    // `ops::range::RangeInclusive<usize>`.
                    // With whether it is a struct core declares.
                    let head = |t: &str| -> Option<(String, bool)> {
                        let t = t
                            .trim()
                            .trim_start_matches('&')
                            .trim_start_matches("mut ")
                            .trim();
                        let name = &t[..t.find('<').unwrap_or(t.len())];
                        if !name.contains("::") {
                            return None;
                        }
                        // The struct core declares at that path, or the one
                        // whose path it ends: `alignment::Alignment` is
                        // `mem::alignment::Alignment`.
                        let tail = format!("::{name}");
                        let structs = &self.decls.structs;
                        if structs.iter().any(|s| s.path == name) {
                            return Some((name.to_string(), true));
                        }
                        let mut ends = structs.iter().filter(|s| s.path.ends_with(&tail));
                        Some(match (ends.next(), ends.next()) {
                            (Some(s), None) => (s.path.clone(), true),
                            _ => (name.to_string(), false),
                        })
                    };
                    let pairs = params
                        .iter()
                        .filter_map(|p| p.split_once(": ").map(|(_, t)| t))
                        .zip(arg_texts.iter())
                        .filter_map(|(p, a)| a.as_deref().map(|a| (p, a)))
                        .chain(std::iter::once((ret.as_str(), dest)));
                    let mut differ = false;
                    for (p, a) in pairs {
                        // A type that is no struct (a union, a type a macro
                        // declares) is the one its shorter path ends.
                        if let (Some((x, kx)), Some((y, ky))) = (head(p), head(a)) {
                            let ends =
                                x.ends_with(&format!("::{y}")) || y.ends_with(&format!("::{x}"));
                            differ |= x != y && (kx && ky || !ends);
                        }
                    }
                    (!declared && !differ).then(|| (p.clone(), text, g))
                })
        });
        let mut fits: Vec<_> = fits.collect();
        // Of the impls whose signatures take the call's arguments, one for
        // `X`'s own type is chosen over a blanket impl, whose bounds the
        // link does not check (`impl<F: FnPtr> Ord for F` is not `bool`'s).
        // A blanket impl the call's arguments alone fit is the impl: the
        // trait's arguments, which the printed callee erases, rule out the
        // others (`impl<T> From<T> for T` where `X: From<!>` is no fit).
        let blanket = |p: &String| impl_of(p).is_some_and(|(_, (_, ty))| ty == "*");
        if fits.iter().any(|(p, _, _)| !blanket(p)) {
            fits.retain(|(p, _, _)| !blanket(p));
        }
        let (path, text, generics) = match fits.len() {
            1 => fits.remove(0),
            _ => return None,
        };
        // Every parameter the signature declares is bound.
        if let Some(names) = self.decls.generics.get(&path) {
            if names.iter().any(|n| !generics.contains_key(n)) {
                return None;
            }
        }
        let mut out = String::new();
        for line in text.lines() {
            out.push_str(&substitute(line, &generics));
            out.push('\n');
        }
        let mut bound: Vec<(String, String)> = generics.into_iter().collect();
        // Impls a macro writes share its path: each is named by the types
        // its signature takes too.
        if self.bodies.get(&path).is_some_and(|b| b.len() > 1) {
            let (params, _) = signature(&out)?;
            for p in params {
                let (_, t) = p.split_once(": ")?;
                bound.push(("Self".to_string(), t.trim_start_matches('&').to_string()));
            }
        }
        Some(Instance {
            path,
            text: out,
            bound,
        })
    }

    /// The type the trait declares for its constant item `<X as Trait>::C`
    /// (`const SIG_TOTAL_BITS: u32;`), read from the trait's module file in
    /// core's source, where every declaration of that name the file holds
    /// agrees on it: whatever `X` is, the constant is of that type.
    pub(crate) fn trait_constant_type(&self, printed: &str) -> Option<String> {
        let (qualified, name) = printed.strip_prefix('<')?.rsplit_once(">::")?;
        let (_, trait_path) = qualified.split_once(" as ")?;
        let (trait_path, _) = crate::embed::generic_parts(trait_path.trim());
        let segs = split_path(trait_path);
        let (_, module) = segs.split_last()?;
        let src = self.root.as_ref()?.join("library/core/src");
        let file = (1..=module.len()).rev().find_map(|k| {
            let dir = src.join(module[..k].join("/"));
            [dir.with_extension("rs"), dir.join("mod.rs")]
                .into_iter()
                .find(|f| f.is_file())
        })?;
        let source = std::fs::read_to_string(file).ok()?;
        let prefix = format!("const {name}: ");
        let mut types = source.lines().filter_map(|l| {
            let rest = l.trim().strip_prefix(&prefix)?;
            let end = rest.find([';', '='])?;
            Some(rest[..end].trim().to_string())
        });
        let first = types.next()?;
        types.all(|t| t == first).then_some(first)
    }

    /// The body of the constant item `<X as Trait>::C` that the trait
    /// provides, with `Self` as `X`.
    pub(crate) fn constant(&self, printed: &str) -> Option<Instance> {
        // A constant item of another module, by the path its dump names.
        if !printed.starts_with('<') {
            // A primitive's inherent impl MIR prints `<impl char>`, where
            // the link names its items by the impl's type alone.
            let alias = || {
                let (head, rest) = printed.split_once("<impl ")?;
                let (x, tail) = rest.split_once('>')?;
                self.bodies.get(&format!("{head}{x}{tail}"))
            };
            // A constant item no dump holds (rustc evaluates it where
            // it is used): its declaration in core's source, where that
            // is a literal of a primitive type (`const TAG_CONT: u8 =
            // 0b1000_0000;`), as the body MIR would print for it. Its
            // module's file is the one the path's longest module
            // prefix names; an item of the module is declared at its
            // top level, one of a function or an impl (`<impl char>::
            // MAX`) inside, the file's one such declaration, or the one
            // the function the path names declares.
            let from_source = || -> Option<Instance> {
                let segs = split_path(printed);
                let (name, module) = segs.split_last()?;
                // core's sources, or std's where core has no such module
                // (`sys::path::unix::HAS_PREFIXES`).
                let (k, file) = ["core", "std"].iter().find_map(|krate| {
                    let src = self.root.as_ref()?.join(format!("library/{krate}/src"));
                    (1..=module.len()).rev().find_map(|k| {
                        let dir = src.join(module[..k].join("/"));
                        [dir.with_extension("rs"), dir.join("mod.rs")]
                            .into_iter()
                            .find(|f| f.is_file())
                            .map(|f| (k, f))
                    })
                })?;
                let top = k == module.len();
                let source = std::fs::read_to_string(file).ok()?;
                let prefix = format!("const {name}: ");
                // The function each line is in: the last one declared above
                // it, which tells apart one name two functions declare.
                let mut within = String::new();
                let decls: Vec<_> = source
                    .lines()
                    .filter_map(|l| {
                        let indented = l.starts_with(char::is_whitespace);
                        let t = l.trim();
                        if let Some((_, f)) = t.split_once("fn ") {
                            let f = f.split(|c: char| !c.is_alphanumeric() && c != '_').next();
                            within = f.unwrap_or_default().to_string();
                        }
                        let t = match t.strip_prefix("pub") {
                            Some(r) if r.starts_with('(') => r[r.find(')')? + 1..].trim_start(),
                            Some(r) => r.trim_start(),
                            None => t,
                        };
                        let (ty, value) = t.strip_prefix(&prefix)?.split_once(" = ")?;
                        let value = value.strip_suffix(';')?.trim();
                        (indented != top).then_some((within.clone(), ty.trim(), value))
                    })
                    .collect();
                let owner = module.last().copied();
                let owned: Vec<_> = decls
                    .iter()
                    .filter(|d| Some(d.0.as_str()) == owner)
                    .collect();
                let (_, ty, value) = match (decls.as_slice(), owned.as_slice()) {
                    ([d], _) => d,
                    (_, [d]) => *d,
                    _ => return None,
                };
                let (ty, value) = (*ty, *value);
                let int = ty.strip_prefix(['u', 'i']).is_some_and(|w| {
                    w == "size" || matches!(w.parse::<u32>(), Ok(8 | 16 | 32 | 64 | 128))
                });
                let literal = if int {
                    let digits: String = value.chars().filter(|c| *c != '_').collect();
                    let digits = digits.strip_suffix(ty).unwrap_or(&digits);
                    let (radix, digits) = match digits.get(..2) {
                        Some("0x") => (16, &digits[2..]),
                        Some("0o") => (8, &digits[2..]),
                        Some("0b") => (2, &digits[2..]),
                        _ => (10, digits),
                    };
                    format!("{}_{ty}", i128::from_str_radix(digits, radix).ok()?)
                } else if ty == "bool" && (value == "true" || value == "false")
                    || ty == "char" && value.starts_with('\'') && value.ends_with('\'')
                {
                    value.to_string()
                } else {
                    return None;
                };
                Some(Instance {
                    path: printed.to_string(),
                    text: format!(
                        "const {printed}: {ty} = {{\n    let mut _0: {ty};\n\n    bb0: {{\n        _0 = const {literal};\n        return;\n    }}\n}}\n"
                    ),
                    bound: Vec::new(),
                })
            };
            // A constant of the impls a macro writes for `X<A>`
            // (`NonZero::<u8>::BITS`), which share the path of the
            // macro's impl in `X`'s module: the text of the impl, by
            // its index (`{impl#N}`), whose methods' signatures take
            // `X<A>` as `self`.
            let from_macro = || -> Option<&String> {
                let (rest, name) = printed.rsplit_once("::")?;
                let (path, args) = rest.strip_suffix('>')?.rsplit_once("::<")?;
                let head = split_path(path).last().copied()?;
                // Taken as `self`, its first argument: the macro's
                // other types are in its signatures too.
                let selfs = [
                    format!("(_1: {head}<{args}>)"),
                    format!("(_1: {head}<{args}>, "),
                ];
                let module = path.strip_suffix(head)?;
                let mut found = self.bodies.iter().filter_map(|(p, texts)| {
                    let span = p.strip_prefix(module)?.strip_prefix("<impl at ")?;
                    let span = &span[..span.find('>')?];
                    let (_, ty) = self.impls.get(span)?;
                    let own = format!("{module}<impl at {span}>::");
                    (ty.split('<').next() == Some(head) && p.strip_prefix(&own) == Some(name))
                        .then_some((own, p, texts))
                });
                let (own, path, texts) = match (found.next(), found.next()) {
                    (Some(f), None) => f,
                    _ => return None,
                };
                let idx = self.index.get(path)?;
                let takes = |n: &Option<u64>| {
                    n.is_some()
                        && self.bodies.iter().any(|(q, ts)| {
                            q.starts_with(&own)
                                && self.index.get(q).is_some_and(|qi| {
                                    ts.iter().zip(qi).any(|(t, m)| {
                                        m == n
                                            && t.lines().find(|l| l.starts_with("fn ")).is_some_and(
                                                |l| selfs.iter().any(|t| l.contains(t)),
                                            )
                                    })
                                })
                        })
                };
                let mut fit = texts.iter().zip(idx).filter(|(_, n)| takes(n));
                match (fit.next(), fit.next()) {
                    (Some((t, _)), None) => Some(t),
                    _ => None,
                }
            };
            let text = match self.bodies.get(printed).or_else(alias).map(Vec::as_slice) {
                Some([text]) => text,
                None => match from_source() {
                    Some(i) => return Some(i),
                    None => from_macro()?,
                },
                _ => from_macro()?,
            };
            return text
                .lines()
                .any(|l| {
                    l.starts_with("const ") || l.contains("::{constant#") && l.ends_with(" = {")
                })
                .then(|| Instance {
                    path: printed.to_string(),
                    text: text.clone(),
                    bound: Vec::new(),
                });
        }
        let inner = printed.strip_prefix('<')?;
        let (self_ty, rest) = inner.split_once(" as ")?;
        let (tr, name) = rest.rsplit_once(">::")?;
        let tr = self.decls.compiler_type(tr);
        let tr = super::lower::erase(&tr);
        if self.library_origin().is_some() && !self.constant_defaults.contains(&tr) {
            return None;
        }
        if !self.constant_defaults.is_empty() && !self.constant_defaults.contains(&tr) {
            return None;
        }
        let path = format!("{tr}::{name}");
        let [text] = self.bodies.get(&path)?.as_slice() else {
            return None;
        };
        let generics = BTreeMap::from([("Self".to_string(), self_ty.to_string())]);
        let mut out = String::new();
        for line in text.lines() {
            out.push_str(&substitute(line, &generics));
            out.push('\n');
        }
        Some(Instance {
            path: printed.to_string(),
            text: out,
            bound: generics.into_iter().collect(),
        })
    }
}

#[cfg(test)]
mod link_tests {
    use super::*;

    /// SB-03 (source UE-23 of PR #11, Alexander Flom, 10c8ef5d): a
    /// crate-relative impl span reads the defining crate's own sources; a
    /// library-qualified span reads the library tree; a crate whose sources
    /// are not mounted borrows no same-named file of another crate.
    #[test]
    fn crate_relative_impl_spans_use_only_the_defining_crate_sb_03() {
        let root = std::env::temp_dir().join(format!("uorust-impl-context-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (folder, ty) in [
            ("src", "Bad"),
            ("library/one/src", "One"),
            ("library/two/src", "Two"),
        ] {
            std::fs::create_dir_all(root.join(folder)).expect("dir");
            std::fs::write(
                root.join(folder).join("item.rs"),
                format!("struct {ty};\nimpl {ty} {{}}\n"),
            )
            .expect("write");
        }
        let text = "// MIR for `item::<impl at src/item.rs:2:1: 2:9>::get` before ElaborateBoxDerefs\nfn item::<impl at src/item.rs:2:1: 2:9>::get() -> u8 {\n    let mut _0: u8;\n    bb0: { _0 = const 0_u8; return; }\n}\n".to_string();
        let link = |own: &std::path::Path, name: &str, text: &String| {
            CoreLink::new(CoreDecls::default(), &root, own, [(name, text)])
        };
        let one = link(
            &root.join("library/one"),
            "one.item-{impl#0}-get.mir",
            &text,
        );
        assert!(one.path("item::One::get").is_some());
        assert!(one.path("item::Bad::get").is_none());
        let two = link(
            &root.join("library/two"),
            "two.item-{impl#0}-get.mir",
            &text,
        );
        assert!(two.path("item::Two::get").is_some());
        assert!(two.path("item::One::get").is_none());
        let missing = link(
            &root.join("library/missing"),
            "missing.item-{impl#0}-get.mir",
            &text,
        );
        assert!(missing.path("item::Bad::get").is_none());
        let qualified = text.replace("src/item.rs", "library/two/src/item.rs");
        let library = link(
            &root.join("library/one"),
            "one.item-{impl#0}-get.mir",
            &qualified,
        );
        assert!(library.path("item::Two::get").is_some());
        let flat = link(&root, "flat.item-{impl#0}-get.mir", &text);
        assert!(flat.path("item::Bad::get").is_some());
        std::fs::remove_dir_all(root).expect("cleanup");
    }

    /// The link of core's `bool` dumps in `tests/fixtures/core`, read at
    /// run time, with the declarations of its `library/core/src`.
    fn bool_link() -> CoreLink {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/core");
        let dir = root.join("mir/bool");
        let mut texts: Vec<(String, String)> = std::fs::read_dir(&dir)
            .expect("reads the dumps")
            .map(|e| {
                let p = e.expect("an entry").path();
                let name = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default()
                    .to_string();
                (name, std::fs::read_to_string(&p).expect("reads a dump"))
            })
            .collect();
        texts.sort();
        CoreLink::new(
            super::super::core::core_decls(&root),
            &root,
            &root,
            texts.iter().map(|(n, t)| (n.as_str(), t)),
        )
    }

    /// The path core's `bool` dumps print `then_some` by: its impl's span.
    const THEN_SOME: &str = "bool::<impl at library/core/src/bool.rs:5:1: 5:10>::then_some";

    #[test]
    fn a_dump_is_kept_by_its_path_and_its_impl_by_its_span() {
        let link = bool_link();
        assert_eq!(link.bodies[THEN_SOME].len(), 1);
        // The inherent impl's methods also by its type, as calls name them.
        assert!(link.bodies.contains_key("bool::bool::then_some"));
        assert_eq!(link.lasts["then_some"], vec![THEN_SOME.to_string()]);
        assert_eq!(
            link.impls["library/core/src/bool.rs:5:1: 5:10"],
            (None, "bool".to_string())
        );
    }

    #[test]
    fn a_call_finds_its_body_by_its_last_segments() {
        let link = bool_link();
        assert_eq!(link.path("then_some").as_deref(), Some(THEN_SOME));
        assert_eq!(
            link.path("bool::then_some").as_deref(),
            Some("bool::bool::then_some")
        );
        assert_eq!(link.path("bool::nothing"), None);
        assert_eq!(link.path("core::bool::<impl bool>::then_some"), None);
    }

    #[test]
    fn an_instance_binds_the_calls_type_arguments() {
        let link = bool_link();
        let args = [Some("bool".to_string()), Some("u8".to_string())];
        let inst = link
            .instance(
                "core::bool::<impl bool>::then_some::<u8>",
                &args,
                "std::option::Option<u8>",
            )
            .expect("an instance");
        assert_eq!(inst.path, THEN_SOME);
        assert_eq!(inst.bound, vec![("T".to_string(), "u8".to_string())]);
        assert!(
            inst.text.contains(&format!(
                "fn {THEN_SOME}(_1: bool, _2: u8) -> Option<u8> {{"
            )),
            "{}",
            inst.text
        );
        assert!(
            inst.text.contains("_0 = Option::<u8>::Some(move _4);"),
            "{}",
            inst.text
        );
        assert_eq!(
            link.instance("bool::nothing::<u8>", &args, "u8")
                .map(|i| i.path),
            None
        );
    }
}

/// Compiler-owned library bodies with their complete source and target binding.
#[derive(serde::Serialize, serde::Deserialize)]
struct CompilerLibrary {
    spec: String,
    toolchain: String,
    compiler_commit: String,
    compiler_version: String,
    source_sha256: String,
    target: String,
    data_layout: String,
    flags: String,
    pass: String,
    graph_sha256: String,
    graph: CoreLink,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    capture: Option<String>,
    #[serde(skip)]
    queries: InstanceQueries,
}

const COMPILER_PASS: &str = "runtime-optimized.after";
const COMPILER_FLAGS: &str = "--edition=2024 --crate-type=lib --emit=mir -Coverflow-checks=on -Cdebug-assertions=off -Zmir-include-spans=on -Zmir-opt-level=4 -Zalways-encode-mir";

static CORE_LIBRARY: std::sync::OnceLock<Option<CompilerLibrary>> = std::sync::OnceLock::new();
static ALLOC_LIBRARY: std::sync::OnceLock<Option<CompilerLibrary>> = std::sync::OnceLock::new();
static CAPTURED_CORE_LIBRARY: std::sync::OnceLock<Option<CompilerLibrary>> =
    std::sync::OnceLock::new();
static STD_LIBRARY: std::sync::OnceLock<Option<CompilerLibrary>> = std::sync::OnceLock::new();
const STD_CAPTURE_SHA256: &str = "dae0b721f611faf5bf0b8cc0b43e49075539928d511c95c001189e2ad1de28f1";
const CORE_CAPTURE_SHA256: &str =
    "334119c018e6e84ea3440e8170dedb1cd6f7ce75fa66353beea64d30d6d988a0";

fn compiler_library() -> Option<&'static CompilerLibrary> {
    CORE_LIBRARY
        .get_or_init(|| {
            let decoder =
                flate2::read::GzDecoder::new(&include_bytes!("../../mir/std-library.json.gz")[..]);
            let source: CompilerLibrary = serde_json::from_reader(decoder).ok()?;
            (source.capture.is_none() && source.valid()).then_some(source)
        })
        .as_ref()
}

const ALLOC_CAPTURE_SHA256: &str =
    "ef74837fc93f97b02b3f53cf0fa3f30655d95557ba6ead6c1f8e3f04d6c933f7";

fn compiler_alloc_library() -> Option<&'static CompilerLibrary> {
    ALLOC_LIBRARY
        .get_or_init(|| {
            let preferred = compiler_library()?;
            let decoder = flate2::read::GzDecoder::new(
                &include_bytes!("../../mir/std-alloc-library.json.gz")[..],
            );
            let mut source: CompilerLibrary = serde_json::from_reader(decoder).ok()?;
            if source
                .capture
                .as_ref()
                .is_none_or(|record| crate::project::sha(record.as_bytes()) != ALLOC_CAPTURE_SHA256)
                || !source.valid()
                || source.compiler_commit != preferred.compiler_commit
                || source.target != preferred.target
                || source.data_layout != preferred.data_layout
            {
                return None;
            }
            source.graph.origin = Some("alloc".into());
            Some(source)
        })
        .as_ref()
}

fn compiler_core_library() -> Option<&'static CompilerLibrary> {
    CAPTURED_CORE_LIBRARY
        .get_or_init(|| {
            let preferred = compiler_library()?;
            let decoder = flate2::read::GzDecoder::new(
                &include_bytes!("../../mir/std-core-library.json.gz")[..],
            );
            let mut source: CompilerLibrary = serde_json::from_reader(decoder).ok()?;
            if source
                .capture
                .as_ref()
                .is_none_or(|record| crate::project::sha(record.as_bytes()) != CORE_CAPTURE_SHA256)
                || !source.valid()
                || source.compiler_commit != preferred.compiler_commit
                || source.target != preferred.target
                || source.data_layout != preferred.data_layout
            {
                return None;
            }
            source.graph.origin = Some("core".into());
            Some(source)
        })
        .as_ref()
}

fn compiler_std_library() -> Option<&'static CompilerLibrary> {
    STD_LIBRARY
        .get_or_init(|| {
            let preferred = compiler_library()?;
            let decoder = flate2::read::GzDecoder::new(
                &include_bytes!("../../mir/std-std-library.json.gz")[..],
            );
            let mut source: CompilerLibrary = serde_json::from_reader(decoder).ok()?;
            if source
                .capture
                .as_ref()
                .is_none_or(|record| crate::project::sha(record.as_bytes()) != STD_CAPTURE_SHA256)
                || !source.valid()
                || source.compiler_commit != preferred.compiler_commit
                || source.target != preferred.target
                || source.data_layout != preferred.data_layout
            {
                return None;
            }
            source.graph.origin = Some("std".into());
            Some(source)
        })
        .as_ref()
}

impl CompilerLibrary {
    fn provenance_valid(&self) -> bool {
        let Some(record) = &self.capture else {
            return self.flags == COMPILER_FLAGS && self.pass == COMPILER_PASS;
        };
        let identity = crate::project::sha(record.as_bytes());
        let krate = match identity.as_str() {
            ALLOC_CAPTURE_SHA256 => "alloc",
            CORE_CAPTURE_SHA256 => "core",
            STD_CAPTURE_SHA256 => "std",
            _ => return false,
        };
        let Ok(record) = toml::from_str::<toml::Table>(record) else {
            return false;
        };
        let field = |key: &str| record.get(key).and_then(toml::Value::as_str);
        self.flags == "uorust/library-mir/2"
            && self.pass == "ElaborateBoxDerefs.before"
            && field("crate") == Some(krate)
            && field("toolchain") == Some(self.toolchain.as_str())
            && field("source_sha256") == Some(self.source_sha256.as_str())
            && field("triple") == Some(self.target.as_str())
            && field("data_layout") == Some(self.data_layout.as_str())
            && ["digest", "source_tree"]
                .iter()
                .all(|key| field(key).is_some_and(super::verdict::valid_sha256))
    }

    fn valid(&self) -> bool {
        let registry: toml::Value =
            toml::from_str(include_str!("../../mir/std.toml")).expect("pinned source registry");
        self.spec == "uorust/compiler-library-graph/1"
            && self.toolchain == super::spec::TOOLCHAIN
            && self.source_sha256 == registry["rust_src_xz_sha256"].as_str().expect("source pin")
            && self.compiler_commit.len() == 40
            && self.compiler_commit.bytes().all(|c| c.is_ascii_hexdigit())
            && self
                .compiler_version
                .lines()
                .find_map(|line| line.strip_prefix("commit-hash: "))
                == Some(self.compiler_commit.as_str())
            && self
                .compiler_version
                .lines()
                .any(|line| line == format!("release: {}", self.toolchain))
            && self.provenance_valid()
            && self.target == "x86_64-unknown-linux-gnu"
            && super::layout::DataLayout::parse(&self.target, &self.data_layout).is_ok()
            && self.graph.root.is_none()
            && self.graph.bodies.len() > 1000
            && crate::project::sha(&serde_json::to_vec(&self.graph).expect("graph identity"))
                == self.graph_sha256
    }

    fn matches(&self, layouts: &[super::layout::DataLayout]) -> bool {
        let doc: toml::Table = toml::from_str(&format!(
            "triple = {:?}\ndata_layout = {:?}\n",
            self.target, self.data_layout
        ))
        .expect("target binding");
        let expected = super::layout::from_target_toml(&doc).expect("compiler target layout");
        !layouts.is_empty()
            && layouts
                .iter()
                .all(|actual| expected.as_slice() == std::slice::from_ref(actual))
    }
}

/// The exact producer binding of an immutable imported graph.
pub(crate) fn compiler_library_identity(link: &CoreLink) -> Option<&'static str> {
    if let Some(source) = compiler_library() {
        if std::ptr::eq(&source.graph, link) {
            return Some(source.graph_sha256.as_str());
        }
    }
    if let Some(source) = compiler_alloc_library() {
        if std::ptr::eq(&source.graph, link) {
            return Some(source.graph_sha256.as_str());
        }
    }
    if let Some(source) = compiler_core_library() {
        if std::ptr::eq(&source.graph, link) {
            return Some(source.graph_sha256.as_str());
        }
    }
    let source = compiler_std_library()?;
    std::ptr::eq(&source.graph, link).then_some(source.graph_sha256.as_str())
}

/// The complete source-owned graph only at its captured target layout.
pub(crate) fn compiler_library_for(
    layouts: &[super::layout::DataLayout],
) -> Option<&'static CoreLink> {
    if layouts.is_empty() {
        return None;
    }
    let source = compiler_library()?;
    source.matches(layouts).then_some(&source.graph)
}

/// Resolve only a source-verified constant slot in its exact retained core graph.
pub(crate) fn compiler_constant_for(
    printed: &str,
    layouts: &[super::layout::DataLayout],
    from: Option<&CoreLink>,
) -> Option<(&'static CoreLink, Instance)> {
    let (_, _, reference) = super::identity::parts(printed)?;
    let qualified = reference.starts_with("std::") || reference.starts_with("core::");
    let owned = from.is_some_and(|graph| compiler_library_identity(graph).is_some());
    if !qualified && !owned {
        return None;
    }
    let source = compiler_core_library()?;
    if !source.matches(layouts) {
        return None;
    }
    let (_, _, canonical) = source.graph.decls.dispatch_reference("", printed)?;
    let trait_path = canonical.strip_prefix("core::")?;
    if trait_path.contains('<') || !source.graph.constant_defaults.contains(trait_path) {
        return None;
    }
    let instance = source.graph.constant(printed)?;
    Some((&source.graph, instance))
}

/// Select a concrete primitive implementation only from the validated target graph.
/// A macro's wildcard owner needs an independently recorded Self result witness.
pub(crate) fn primitive_trait_query(callee: &str) -> bool {
    super::identity::parts(callee).is_some_and(|(_, owner, reference)| {
        crate::lift::PRIMITIVE_TYPES.contains(&owner.as_str())
            && (reference.starts_with("std::") || reference.starts_with("core::"))
    })
}

pub(crate) fn primitive_trait_instance(
    callee: &str,
    texts: &[Option<String>],
    dest: &str,
    layouts: &[super::layout::DataLayout],
) -> Option<(&'static CoreLink, Instance)> {
    if !primitive_trait_query(callee) {
        return None;
    }
    let link = compiler_library_for(layouts)?;
    let (method, owner, reference) = link.decls.dispatch_reference("", callee)?;
    let path = reference.strip_prefix("core::")?;
    if path.contains('<') || !super::core::unique_trait_leaf(&link.decls, path) {
        return None;
    }
    let leaf = path.rsplit("::").next()?;
    let instance = link.imported_instance(callee, texts, dest)?;
    let (_, span) = instance.path.rsplit_once("<impl at ")?;
    let (span, _) = span.split_once('>')?;
    let (trait_name, ty) = link.impls.get(span)?;
    if trait_name.as_deref() != Some(leaf) {
        return None;
    }
    if ty != &owner {
        let result = instance.text.lines().find_map(|line| {
            line.strip_prefix("fn ")?
                .rsplit_once(") -> ")?
                .1
                .strip_suffix(" {")
        })?;
        if ty != "_"
            || dest != owner
            || result != owner
            || !link
                .wild
                .get(span)
                .is_some_and(|owners| owners.contains(&owner))
            || !super::core::standard_self_result(path, &method)
        {
            return None;
        }
    }
    Some((link, instance))
}

#[cfg(test)]
mod compiler_library_tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn complete_compiler_queries_are_inferred_once_sb_92() {
        let cache = InstanceQueries::default();
        let calls = std::cell::Cell::new(0);
        let positive = (
            "core::example".into(),
            vec![Some("u32".into())],
            "u32".into(),
        );
        let negative = (
            "core::absent".into(),
            vec![Some("u32".into())],
            "u32".into(),
        );
        for _ in 0..2 {
            let value = cache
                .lookup(positive.clone(), || {
                    calls.set(calls.get() + 1);
                    Some(Instance {
                        path: "example".into(),
                        text: "exact body".into(),
                        bound: vec![("T".into(), "u32".into())],
                    })
                })
                .unwrap();
            assert_eq!(
                (
                    value.path.as_str(),
                    value.text.as_str(),
                    value.bound.as_slice()
                ),
                (
                    "example",
                    "exact body",
                    [("T".into(), "u32".into())].as_slice()
                )
            );
            assert!(cache
                .lookup(negative.clone(), || {
                    calls.set(calls.get() + 1);
                    None
                })
                .is_none());
        }
        assert_eq!(
            calls.get(),
            2,
            "identical immutable graph queries repeated inference"
        );
        for key in [
            (
                "core::changed".into(),
                positive.1.clone(),
                positive.2.clone(),
            ),
            (
                positive.0.clone(),
                vec![Some("u64".into())],
                positive.2.clone(),
            ),
            (positive.0.clone(), vec![None], positive.2.clone()),
            (positive.0.clone(), positive.1.clone(), "u64".into()),
        ] {
            assert!(cache
                .lookup(key, || {
                    calls.set(calls.get() + 1);
                    None
                })
                .is_none());
        }
        assert_eq!(calls.get(), 6);
        let other = InstanceQueries::default();
        assert!(other
            .lookup(positive, || {
                calls.set(calls.get() + 1);
                None
            })
            .is_none());
        assert_eq!(calls.get(), 7, "another graph reused a foreign result");
    }

    #[test]
    fn query_memo_is_outside_the_compiler_authority_bytes_sb_92() {
        let source = compiler_library().expect("valid preferred graph");
        let before = serde_json::to_vec(source).unwrap();
        let texts = [Some("&mut u64".into()), Some("u64".into())];
        let callee = "std::mem::replace::<u64>";
        let original = source
            .graph
            .imported_instance_uncached(callee, &texts, "u64")
            .unwrap();
        for _ in 0..2 {
            let cached = source
                .graph
                .imported_instance(callee, &texts, "u64")
                .unwrap();
            assert_eq!(cached.path, original.path);
            assert_eq!(cached.text, original.text);
            assert_eq!(cached.bound, original.bound);
            assert!(source
                .graph
                .imported_instance("consumer::absent", &texts, "u64")
                .is_none());
        }
        assert_eq!(before, serde_json::to_vec(source).unwrap());
        assert!(source.valid());
    }

    #[test]
    fn bounded_query_cache_saturation_changes_work_only_sb_92() {
        let cache = InstanceQueries::default();
        for i in 0..4096 {
            assert!(cache
                .lookup((format!("callee{i}"), vec![], "u8".into()), || None)
                .is_none());
        }
        let key = ("overflow".into(), vec![], "u8".into());
        let count = std::cell::Cell::new(0);
        for _ in 0..2 {
            assert!(cache
                .lookup(key.clone(), || {
                    count.set(count.get() + 1);
                    None
                })
                .is_none());
        }
        assert_eq!(count.get(), 2);
        assert_eq!(cache.rows.lock().unwrap().len(), 4096);
    }

    #[test]
    fn compiler_library_graph_reproduces_pinned_bodies_sb_84() {
        if std::env::var_os("UORUST_CORE_SOURCE_ROOT").is_none() {
            assert!(compiler_library().expect("valid pinned graph").valid());
        }
        if let Some(root) = std::env::var_os("UORUST_CORE_SOURCE_ROOT") {
            let raw = std::env::var_os("UORUST_COMPILER_LIBRARY_MIR")
                .expect("captured compiler-library MIR required");
            let archive = std::env::var_os("UORUST_CORE_SOURCE_ARCHIVE")
                .expect("exact source archive required");
            let registry: toml::Value = toml::from_str(include_str!("../../mir/std.toml")).unwrap();
            let source_pin = registry["rust_src_xz_sha256"].as_str().unwrap();
            assert_eq!(
                crate::project::sha(&std::fs::read(&archive).unwrap()),
                source_pin
            );
            let checked=std::process::Command::new("python3").args(["-c",r#"
import pathlib,sys,tarfile,hashlib
root=pathlib.Path(sys.argv[1]);expected=set()
with tarfile.open(sys.argv[2], 'r:xz') as archive:
 for entry in archive:
  marker='/src/rust/library/'
  if entry.isfile() and marker in entry.name:
   relative=entry.name.split(marker,1)[1]
   expected.add(relative)
   actual=root/'library'/relative
   assert actual.is_file(),relative
   assert hashlib.sha256(actual.read_bytes()).digest()==hashlib.sha256(archive.extractfile(entry).read()).digest(),relative
actual={str(p.relative_to(root/'library')) for p in (root/'library').rglob('*') if p.is_file()}
assert actual==expected, 'unregistered or missing source'
"#]).arg(&root).arg(&archive).status().unwrap();
            assert!(
                checked.success(),
                "library source differs from its pinned archive"
            );
            let root = Path::new(&root);
            let library = root.join("library");
            let prefix = format!("{}/", library.display());
            let mut texts = Vec::new();
            for path in crate::embed::dir_paths(Path::new(&raw)).unwrap() {
                if path.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                    n.starts_with("core.") && n.ends_with(&format!("{COMPILER_PASS}.mir"))
                }) {
                    let text = crate::embed::read_plain_dump(&path)
                        .unwrap()
                        .replace(&prefix, "library/");
                    assert!(!text.contains(&root.to_string_lossy().to_string()));
                    texts.push((
                        path.file_name().unwrap().to_string_lossy().to_string(),
                        text,
                    ));
                }
            }
            assert!(texts.len() > 10000);
            let graph = CoreLink::new(
                super::super::core::core_decls(root),
                root,
                root,
                texts.iter().map(|(n, t)| (n.as_str(), t)),
            );
            let version = std::process::Command::new("rustc")
                .args([&format!("+{}", super::super::spec::TOOLCHAIN), "-vV"])
                .output()
                .unwrap();
            assert!(version.status.success());
            let version = String::from_utf8(version.stdout).unwrap();
            let commit = version
                .lines()
                .find_map(|l| l.strip_prefix("commit-hash: "))
                .unwrap();
            let sysroot = std::process::Command::new("rustc")
                .args([
                    &format!("+{}", super::super::spec::TOOLCHAIN),
                    "--print",
                    "sysroot",
                ])
                .output()
                .unwrap();
            assert!(sysroot.status.success());
            let sysroot = String::from_utf8(sysroot.stdout).unwrap();
            let manifest =
                Path::new(sysroot.trim()).join("lib/rustlib/multirust-channel-manifest.toml");
            let manifest: toml::Value =
                toml::from_str(&std::fs::read_to_string(manifest).unwrap()).unwrap();
            assert!(manifest["pkg"]["rustc"]["version"]
                .as_str()
                .unwrap()
                .contains(&commit[..9]));
            assert_eq!(
                manifest["pkg"]["rust-src"]["target"]["*"]["xz_hash"]
                    .as_str()
                    .unwrap(),
                source_pin
            );
            assert!(version
                .lines()
                .any(|l| l == format!("release: {}", super::super::spec::TOOLCHAIN)));
            let target = "x86_64-unknown-linux-gnu";
            let layout = std::process::Command::new("rustc")
                .args([
                    &format!("+{}", super::super::spec::TOOLCHAIN),
                    "-Zunstable-options",
                    "--print",
                    "target-spec-json",
                    "--target",
                    target,
                ])
                .env("RUSTC_BOOTSTRAP", "1")
                .output()
                .unwrap();
            assert!(layout.status.success());
            let layout: serde_json::Value = serde_json::from_slice(&layout.stdout).unwrap();
            let source = CompilerLibrary {
                spec: "uorust/compiler-library-graph/1".into(),
                toolchain: super::super::spec::TOOLCHAIN.into(),
                compiler_commit: commit.into(),
                compiler_version: version.clone(),
                source_sha256: source_pin.into(),
                target: target.into(),
                data_layout: layout["data-layout"].as_str().unwrap().into(),
                flags: COMPILER_FLAGS.into(),
                pass: COMPILER_PASS.into(),
                graph_sha256: crate::project::sha(&serde_json::to_vec(&graph).unwrap()),
                graph,
                capture: None,
                queries: InstanceQueries::default(),
            };
            let bytes = serde_json::to_vec(&source).unwrap();
            let destination = Path::new(env!("CARGO_MANIFEST_DIR")).join("mir/std-library.json.gz");
            if std::env::var_os("UORUST_WRITE_SPEC").is_some() {
                use std::io::Write;
                let mut encoder = flate2::GzBuilder::new()
                    .mtime(0)
                    .write(Vec::new(), flate2::Compression::best());
                encoder.write_all(&bytes).unwrap();
                std::fs::write(&destination, encoder.finish().unwrap()).unwrap();
            }
            let decoder = flate2::read::GzDecoder::new(std::fs::File::open(destination).unwrap());
            let actual: serde_json::Value = serde_json::from_reader(decoder).unwrap();
            assert_eq!(
                actual,
                serde_json::from_slice::<serde_json::Value>(&bytes).unwrap()
            );
            println!("{} compiler bodies, {} bytes", texts.len(), bytes.len());
        }
    }

    #[test]
    fn compiler_library_binding_rejects_changed_authority_sb_84() {
        let decoder =
            flate2::read::GzDecoder::new(&include_bytes!("../../mir/std-library.json.gz")[..]);
        let mut source: CompilerLibrary = serde_json::from_reader(decoder).unwrap();
        assert!(source.valid());
        let commit = source.compiler_commit.clone();
        source.compiler_commit = "0".repeat(40);
        assert!(!source.valid());
        source.compiler_commit = commit;
        let hash = source.graph_sha256.clone();
        source.graph_sha256 = "0".repeat(64);
        assert!(!source.valid());
        source.graph_sha256 = hash;
        let pin = source.source_sha256.clone();
        source.source_sha256 = "0".repeat(64);
        assert!(!source.valid());
        source.source_sha256 = pin;
        source.flags.push_str(" -Cdebug-assertions=on");
        assert!(!source.valid());
        source.flags = COMPILER_FLAGS.into();
        source.pass = "ElaborateBoxDerefs.before".into();
        assert!(!source.valid());
        source.pass = COMPILER_PASS.into();
        source.target = "aarch64-unknown-linux-gnu".into();
        assert!(!source.valid());
        source.target = "x86_64-unknown-linux-gnu".into();
        let exact =
            super::super::layout::DataLayout::parse(&source.target, &source.data_layout).unwrap();
        assert!(source.matches(std::slice::from_ref(&exact)));
        let mut wrong = exact.clone();
        wrong.target = "aarch64-unknown-linux-gnu".into();
        assert!(!source.matches(&[wrong]));
        assert!(compiler_library_for(&[]).is_none());
        assert!(compiler_library()
            .expect("valid pinned graph")
            .graph
            .root
            .is_none());
    }
}

#[cfg(test)]
mod compiler_dependency_resolution_tests {
    use super::*;

    #[test]
    fn primitive_trait_binding_checks_path_owner_result_and_target_sc_08() {
        let source = compiler_library().expect("validated compiler graph");
        let layout =
            super::super::layout::DataLayout::parse(&source.target, &source.data_layout).unwrap();
        let query = "<u64 as std::default::Default>::default";
        let pick =
            |call, dest| primitive_trait_instance(call, &[], dest, std::slice::from_ref(&layout));
        let (_, instance) = pick(query, "u64").expect("scalar impl with Self result");
        assert!(instance
            .text
            .lines()
            .any(|line| line.starts_with("fn ") && line.ends_with(") -> u64 {")));
        assert!(pick(query, "u32").is_none());
        for name in [
            "<u64 as local::default::Default>::default",
            "<u64 as core::foreign::Default>::default",
            "<Consumer as std::default::Default>::default",
            "<u64 as std::default::Default<u32>>::default",
        ] {
            assert!(pick(name, "u64").is_none(), "{name}");
        }
        assert!(primitive_trait_instance(query, &[], "u64", &[]).is_none());
        let other =
            super::super::layout::DataLayout::parse("other-target", &source.data_layout).unwrap();
        assert!(primitive_trait_instance(query, &[], "u64", &[other]).is_none());
        assert!(super::super::core::standard_self_result(
            "default::Default",
            "default"
        ));
        assert!(!super::super::core::standard_self_result(
            "default::Default",
            "other"
        ));
    }

    #[test]
    fn compiler_library_reexports_bind_closed_interfaces_sb_84() {
        let graph = &compiler_library().expect("valid pinned graph").graph;
        let args = [Some("&mut i32".into()), Some("i32".into())];
        assert!(graph
            .imported_instance("std::mem::replace::<i32>", &args, "i32")
            .is_some());
        assert!(graph
            .imported_instance("consumer::mem::replace::<i32>", &args, "i32")
            .is_none());
        let text = graph.decls.compiler_type("&std::ops::Range<i32>");
        assert_eq!(text, "&ops::range::Range<i32>");
        assert!(graph
            .instance("std::ops::Range::is_empty", &[Some(text)], "bool")
            .is_some());
        assert!(graph
            .instance(
                "core::num::<impl i32>::midpoint",
                &[Some("i32".into()), Some("i32".into())],
                "i32",
            )
            .is_some());
        assert_eq!(
            graph.decls.compiler_type("consumer::Range<i32>"),
            "consumer::Range<i32>"
        );
        assert!(graph
            .instance(
                "std::ops::Range::is_empty",
                &[Some("&consumer::Range<i32>".into())],
                "bool"
            )
            .is_none());
    }
}

#[cfg(test)]
mod captured_library_tests {
    use super::*;

    #[test]
    fn captured_constants_reject_foreign_override_and_changed_bindings_sc_02() {
        let source = compiler_core_library().expect("retained core capture");
        assert!(source.valid());
        let layouts =
            super::super::layout::DataLayout::parse(&source.target, &source.data_layout).unwrap();
        let query = "<f64 as core::mem::SizedTypeProperties>::IS_ZST";
        let (owner, instance) =
            compiler_constant_for(query, std::slice::from_ref(&layouts), None).unwrap();
        assert_eq!(owner.library_origin(), Some("core"));
        assert!(instance
            .text
            .contains("<f64 as mem::SizedTypeProperties>::SIZE"));
        for path in [
            "<f64 as foreign::mem::SizedTypeProperties>::IS_ZST",
            "<f64 as SizedTypeProperties>::IS_ZST",
            "<f64 as core::foreign::SizedTypeProperties>::IS_ZST",
            "<f64 as core::iter::Iterator>::IS_ZST",
        ] {
            assert!(
                compiler_constant_for(path, std::slice::from_ref(&layouts), None).is_none(),
                "{path}"
            );
        }
        let other =
            super::super::layout::DataLayout::parse("other-target", &source.data_layout).unwrap();
        assert!(compiler_constant_for(query, &[other], None).is_none());
        let load = || -> CompilerLibrary {
            serde_json::from_reader(flate2::read::GzDecoder::new(
                &include_bytes!("../../mir/std-core-library.json.gz")[..],
            ))
            .unwrap()
        };
        let mut changed = load();
        changed.capture.as_mut().unwrap().push_str("\n# changed");
        assert!(!changed.valid());
        let mut changed = load();
        changed
            .graph
            .constant_defaults
            .insert("foreign::Trait".into());
        assert!(!changed.valid());
        let mut changed = load();
        changed.graph.bodies.values_mut().next().unwrap()[0].push_str("\n// changed");
        assert!(!changed.valid());
    }

    #[test]
    fn unconditional_defaults_do_not_admit_overrides_or_conditional_impls_sc_02() {
        let root =
            std::env::temp_dir().join(format!("uorust-constant-providers-{}", std::process::id()));
        let dir = root.join("library/core/src");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("lib.rs"),
            r#"
trait Fixed {const FLAG:bool=true;} impl<T> Fixed for T {}
trait Override {const FLAG:bool=true;} impl Override for u8 {const FLAG:bool=false;}
trait Bounded {const FLAG:bool=true;} impl<T:Copy> Bounded for T {}
trait Replaced {const FLAG:bool=true;} impl<T> Replaced for T {const FLAG:bool=false;}
trait Conditional {const FLAG:bool=true;} #[cfg(feature="x")] impl<T> Conditional for T {}
trait Specialized {const FLAG:bool=true;} default impl<T> Specialized for T {}
"#,
        )
        .unwrap();
        assert_eq!(
            super::super::core::unconditional_constant_defaults(&root),
            std::collections::BTreeSet::from(["Fixed".into()])
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn captured_call_owners_transport_source_bindings_sb_95() {
        let graph = &compiler_alloc_library().expect("retained capture").graph;
        let call = graph.source_callable("Vec::<u8>::new", "vec");
        eprintln!("captured source owner: {call:?}");
        let call = call.expect("resolved library owner");
        // Model the isolated compiler-library scope used by the caller.
        // Resolving a path alone does not authorize source-model imports.
        let types = crate::lift::Types {
            std_paths: true,
            ..Default::default()
        };
        let output = crate::lift::Ty::List(Box::new(crate::lift::Ty::Nat(Some(8))));
        assert!(super::super::source::apply(
            &call,
            &[],
            &[],
            &output,
            &crate::lift::Types::default(),
            &[(64, vec![])],
            &std::collections::BTreeSet::new(),
            "unownedEmpty",
        )
        .is_none());
        assert!(
            super::super::source::apply(
                &call,
                &[],
                &[],
                &output,
                &types,
                &[(64, vec![])],
                &std::collections::BTreeSet::new(),
                "capturedEmpty"
            )
            .is_some(),
            "{call}"
        );
        assert!(graph
            .source_callable("foreign::Vec::<u8>::new", "vec")
            .is_none());
        assert!(graph
            .source_callable("core::option::Option::<u8>::unwrap", "vec")
            .is_none());
    }

    #[test]
    fn retained_library_bindings_reject_changes_and_foreign_owners_sb_95() {
        let load = || -> CompilerLibrary {
            serde_json::from_reader(flate2::read::GzDecoder::new(
                &include_bytes!("../../mir/std-alloc-library.json.gz")[..],
            ))
            .unwrap()
        };
        let source = load();
        assert!(source.valid());
        let callee = "<std::vec::Vec as std::default::Default>::default";
        let (owner, instance) = compiler_library()
            .expect("preferred capture")
            .graph
            .imported_library_instance(callee, &[], "std::vec::Vec<u8>")
            .expect("captured alloc dependency");
        assert_eq!(owner.library_origin(), Some("alloc"));
        assert!(!instance.text.is_empty());
        assert!(compiler_library()
            .expect("preferred capture")
            .graph
            .imported_library_instance("foreign::vec::Vec::default", &[], "std::vec::Vec<u8>")
            .is_none());
        let mut changed = load();
        changed.capture.as_mut().unwrap().push_str("\n# changed");
        assert!(!changed.valid());
        let mut changed = load();
        changed.graph.bodies.values_mut().next().unwrap()[0].push_str("\n// changed");
        assert!(!changed.valid());
        let mut changed = load();
        changed.target = "other-target".into();
        assert!(!changed.valid());
        let mut changed = load();
        changed.pass = COMPILER_PASS.into();
        assert!(!changed.valid());
        let target =
            super::super::layout::DataLayout::parse("other-target", &source.data_layout).unwrap();
        assert!(!source.matches(&[target]));
    }

    #[test]
    fn retained_std_dependency_preserves_ownership_sc_12() {
        let preferred = compiler_library().expect("preferred compiler capture");
        let source = compiler_std_library().expect("retained std capture");
        let layout =
            super::super::layout::DataLayout::parse(&source.target, &source.data_layout).unwrap();
        assert!(source.valid() && source.matches(std::slice::from_ref(&layout)));
        assert!(!source.matches(&[]));
        let other =
            super::super::layout::DataLayout::parse("other-target", &source.data_layout).unwrap();
        assert!(!source.matches(&[other]));
        let (owner, instance) = preferred
            .graph
            .imported_library_instance("std::process::id", &[], "u32")
            .expect("the pinned std process body");
        assert_eq!(owner.library_origin(), Some("std"));
        assert_eq!(
            compiler_library_identity(owner),
            Some(source.graph_sha256.as_str())
        );
        assert!(instance.text.contains("sys::process::") || instance.text.contains("getpid"));
        // The body can be selected, but an external effect is not thereby admitted.
        for path in [
            "core::process::id",
            "foreign::process::id",
            "std::other::process::id",
            "std::process::id_extra",
        ] {
            assert!(
                source.graph.imported_instance(path, &[], "u32").is_none(),
                "{path}"
            );
        }
        let (owner, _) = preferred
            .graph
            .imported_library_instance(
                "std::mem::replace::<i32>",
                &[Some("&mut i32".into()), Some("i32".into())],
                "i32",
            )
            .expect("preferred provider");
        assert!(std::ptr::eq(owner, &preferred.graph));
        let load = || -> CompilerLibrary {
            serde_json::from_reader(flate2::read::GzDecoder::new(
                &include_bytes!("../../mir/std-std-library.json.gz")[..],
            ))
            .unwrap()
        };
        let mut changed = load();
        changed.capture.as_mut().unwrap().push_str("\n# changed");
        assert!(!changed.valid());
        let mut changed = load();
        changed.graph.bodies.values_mut().next().unwrap()[0].push_str("\n// changed");
        assert!(!changed.valid());
    }

    #[test]
    fn captured_library_graph_reproduces_factory_input_sb_95() {
        let Some(dumps) = std::env::var_os("UORUST_CAPTURED_LIBRARY_MIR") else {
            assert!(compiler_alloc_library().expect("retained capture").valid());
            assert!(compiler_core_library()
                .expect("retained core capture")
                .valid());
            assert!(compiler_std_library()
                .expect("retained std capture")
                .valid());
            return;
        };
        let root = std::env::var_os("UORUST_CAPTURED_LIBRARY_SOURCE").expect("pinned source root");
        let root = std::path::Path::new(&root);
        let dumps = std::path::Path::new(&dumps);
        let capture =
            std::fs::read_to_string(dumps.join(crate::registry::library::RECORD)).unwrap();
        let record: toml::Table = toml::from_str(&capture).unwrap();
        let krate = record["crate"].as_str().unwrap();
        let expected = match krate {
            "core" => CORE_CAPTURE_SHA256,
            "alloc" => ALLOC_CAPTURE_SHA256,
            "std" => STD_CAPTURE_SHA256,
            _ => panic!("unregistered capture"),
        };
        assert_eq!(crate::project::sha(capture.as_bytes()), expected);
        assert_eq!(
            crate::registry::library::digest(dumps).unwrap(),
            record["digest"].as_str().unwrap()
        );
        assert_eq!(
            crate::registry::library::digest(&root.join("library")).unwrap(),
            record["source_tree"].as_str().unwrap()
        );
        let base = compiler_library().expect("preferred capture");
        assert_eq!(
            record["source_sha256"].as_str(),
            Some(base.source_sha256.as_str())
        );
        assert_eq!(record["toolchain"].as_str(), Some(base.toolchain.as_str()));
        let mut pending = vec![dumps.to_path_buf()];
        let mut texts = Vec::new();
        while let Some(dir) = pending.pop() {
            for path in crate::embed::dir_paths(&dir).unwrap() {
                if path.is_dir() {
                    pending.push(path);
                } else if path.extension().is_some_and(|s| s == "mir") {
                    texts.push((
                        path.file_name().unwrap().to_str().unwrap().to_string(),
                        crate::embed::read_plain_dump(&path).unwrap(),
                    ));
                }
            }
        }
        assert_eq!(texts.len() as i64, record["files"].as_integer().unwrap());
        let mut graph = CoreLink::new(
            super::super::core::library_decls(
                root,
                match krate {
                    "core" => &["core"],
                    "alloc" => &["core", "alloc"],
                    "std" => &["core", "alloc", "std"],
                    _ => panic!("unregistered capture"),
                },
            ),
            root,
            &root.join(format!("library/{krate}/src")),
            texts.iter().map(|(n, t)| (n.as_str(), t)),
        );
        graph.root = None;
        if krate == "core" {
            graph.constant_defaults = super::super::core::unconditional_constant_defaults(root);
            assert!(graph.constant_defaults.contains("mem::SizedTypeProperties"));
        }
        let source = CompilerLibrary {
            spec: base.spec.clone(),
            toolchain: base.toolchain.clone(),
            compiler_commit: base.compiler_commit.clone(),
            compiler_version: base.compiler_version.clone(),
            source_sha256: base.source_sha256.clone(),
            target: record["triple"].as_str().unwrap().into(),
            data_layout: record["data_layout"].as_str().unwrap().into(),
            flags: "uorust/library-mir/2".into(),
            pass: "ElaborateBoxDerefs.before".into(),
            graph_sha256: crate::project::sha(&serde_json::to_vec(&graph).unwrap()),
            graph,
            capture: Some(capture),
            queries: InstanceQueries::default(),
        };
        assert!(source.valid());
        let bytes = serde_json::to_vec(&source).unwrap();
        let destination = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("mir/std-{krate}-library.json.gz"));
        if std::env::var_os("UORUST_WRITE_SPEC").is_some() {
            use std::io::Write;
            let mut encoder = flate2::GzBuilder::new()
                .mtime(0)
                .write(Vec::new(), flate2::Compression::best());
            encoder.write_all(&bytes).unwrap();
            std::fs::write(&destination, encoder.finish().unwrap()).unwrap();
        }
        let actual: serde_json::Value = serde_json::from_reader(flate2::read::GzDecoder::new(
            std::fs::File::open(destination).unwrap(),
        ))
        .unwrap();
        assert_eq!(
            actual,
            serde_json::from_slice::<serde_json::Value>(&bytes).unwrap()
        );
        println!(
            "{} retained library bodies, {} normalized graph bytes",
            texts.len(),
            bytes.len()
        );
    }
}
