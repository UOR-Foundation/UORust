//! The lift register: every function of product code, keyed by the κ of its
//! question, with what the lift decided for it.
//!
//! A function's κ is the SHA-256 of [`DOMAIN`], its crate path and its
//! normalized token stream (signature and body as `syn` reads them, so
//! comments, doc comments and layout do not move it). The κ names the
//! question "does this function lift?", not the answer: a function whose
//! source changes is a new question with a new κ. A call of a generated
//! figure's macro is read as the literal it expands to
//! (`figures::Reached`), so `uorust figures rewrite` asks no new question:
//! a rewritten function keeps its κ while its figure's value is the literal
//! it replaced, and the law below holds it lifted; a changed value is a new
//! κ.
//!
//! A lifted κ is a proved claim. The ratchet is monotone, not a count: a
//! candidate register is admitted against the incumbent (the committed one)
//! exactly when every κ the incumbent records as lifted is still lifted, or
//! is absent because its source changed or it was removed ([`admit`]).
//! Residue, foreign and effect rows classify what is not lifted yet; none of
//! them is a budget. Their number is the distance to the requirement that
//! every function of product code lifts, an open claim the honesty report
//! states and no gate asserts. Against a parent's register, given to
//! `uorust admit --parent`, the classification is also held per function,
//! not per cause: an unchanged kappa stays under the construct the parent stated
//! for it until it lifts or the candidate shows that this construct no
//! longer stops that function ([`admit`] with `per_function`), so a cause
//! may rise only by new questions and by functions whose blocker is shown
//! gone; UE-16 protects each function by its kappa this way, and VR-01
//! separately constrains the aggregate counts.
//!
//! The register is also the work queue. Beside its rows it carries, as data,
//! the totals ([`Totals`], the `[lift]` table) and one `[[construct]]` row
//! for each cause and detail that stops a function ([`Construct`]), the one
//! that blocks the most functions first: the order and the row shape of the
//! queue `uorust core` writes into the core register ([`ranked`],
//! [`queue_row`]). Both are derived from the rows, so a register that states
//! them otherwise is not one ([`Register::parse`]); a register written
//! before they existed carries neither and reads as it always did.

use std::collections::BTreeMap;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::UorustError;

/// The domain tag every function κ starts with.
pub const DOMAIN: &str = "uorust/function/1";

/// The schema of a register file written apart from a projection.
pub const SCHEMA: &str = "uorust/register/1";

/// The table a register's totals are written under.
pub const LIFT: &str = "lift";

/// The table of a register's queue rows, and the key that names a row's
/// construct: the core register's.
pub const CONSTRUCT: &str = "construct";

/// The key a queue row's cause is written under.
const CAUSE: &str = "cause";

/// The unit a workspace register's queue counts in: what a construct blocks
/// is functions of product code.
const UNIT: &str = "functions";

/// The cause of a residue row whose function a type outside the lift stops.
const TYPE: &str = "type";

/// The key a type construct row's definition sites are written under.
pub const DEFINED: &str = "defined";

/// The key a type construct row lists, under, the names its chain writes
/// that may be types of the workspace and whose declaration the tool
/// cannot place: a name a glob may bind, or one no declaration, `use` or
/// macro invocation of its module gives.
pub const UNSITED: &str = "unsited";

/// A name a type construct writes: a path as the chain writes it (`a::Node`,
/// `RefCell`, a LexLean name such as `CrateNode`), and whether it owns a
/// place of the chain (`Node` of `Node.c`, `Enum::Big` of `Enum::Big.0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Named<'a> {
    /// The path, `::`-joined, as written.
    pub name: &'a str,
    /// Whether a place follows it: the name is a type of the workspace (or
    /// a type and its variant) whose field the chain reads.
    pub place: bool,
}

/// The names a type construct writes, in its order: every path of the
/// chain after the residue's own words (`type outside the lift: `) except
/// the name of a field (`leaf` of `Mid.leaf`) and a word that follows a
/// digit, so the owners of the chain's places, its leaf's types
/// (`RefCell<Node>` naming `RefCell` and `Node`) and the types its words
/// name (`Outer, whose field f holds Leaf.x`) are named. A path stays whole
/// (`holder::Holder`): what it names is read where it is written, not by
/// its last identifier ([`Named`]).
pub fn named_types(construct: &str) -> Vec<Named<'_>> {
    let chain = construct
        .split_once(": ")
        .map_or(construct, |(_, chain)| chain);
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let starts = |c: char| c.is_alphabetic() || c == '_';
    let mut names = Vec::new();
    let mut rest = chain;
    while let Some(start) = rest.find(starts) {
        let mut len = rest[start..]
            .find(|c: char| !word(c))
            .unwrap_or(rest.len() - start);
        // A path goes on past `::` while an identifier follows.
        while rest[start + len..].starts_with("::") && rest[start + len + 2..].starts_with(starts) {
            len += 2;
            len += rest[start + len..]
                .find(|c: char| !word(c))
                .unwrap_or(rest.len() - start - len);
        }
        let (before, name, after) = (
            &rest[..start],
            &rest[start..start + len],
            &rest[start + len..],
        );
        let field = before.ends_with('.');
        let number = before.ends_with(|c: char| c.is_ascii_digit());
        if !(field || number) {
            names.push(Named {
                name,
                place: after.starts_with('.'),
            });
        }
        rest = after;
    }
    names
}

/// The sites of a type construct: where the workspace declares each type
/// it writes (`path:line`), and the names it writes whose declaration the
/// tool cannot place ([`UNSITED`]).
pub type Sites = (Vec<String>, Vec<String>);

/// The κ of a function: SHA-256 over [`DOMAIN`], its crate path and its
/// normalized token stream, one line each, as lowercase hex.
pub fn kappa(path: &str, tokens: &str) -> String {
    let digest = Sha256::digest(kappa_preimage(path, tokens));
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// The bytes [`kappa`] hashes: [`DOMAIN`], the path and the tokens, each
/// ended by a newline. The model decides the framing (`Kappa::kappaPreimage`
/// in app/src/Kappa.lex.tex, whose path is bytes that are never a newline):
/// the path and the tokens are each read back from the preimage
/// (`Kappa::thePathIsReadFromThePreimage`,
/// `Kappa::theTokensAreReadFromThePreimage`), so two functions with one
/// preimage are one function, and this adapter only hashes. A crate path is
/// `::`-joined identifiers and never holds a newline; one that did is the
/// one input the framing cannot tell apart
/// (`Kappa::aNewlineInThePathBreaksTheFraming`), so it is refused.
pub fn kappa_preimage(path: &str, tokens: &str) -> Vec<u8> {
    assert!(
        !path.contains('\n'),
        "a crate path holds a newline, which the κ framing cannot tell apart: {path:?}"
    );
    format!("{DOMAIN}\n{path}\n{tokens}\n").into_bytes()
}

/// What the lift decided for one function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// It lifted to this LexLean definition.
    Lifted(String),
    /// A pure function outside the lift's floor: the cause's code and detail.
    Residue(String, String),
    /// A parameter or the result is a registry crate's type: the detail names
    /// the crate and the type.
    Foreign(String),
    /// It performs or reaches an operating-system effect: the kind.
    Effect(String),
}

impl Status {
    /// The row table this status is written under.
    pub fn table(&self) -> &'static str {
        match self {
            Self::Lifted(_) => "lifted",
            Self::Residue(..) => "residue",
            Self::Foreign(_) => "foreign",
            Self::Effect(_) => "effect",
        }
    }
}

impl Status {
    /// What stops a function that is not lifted, as `(cause, construct)`:
    /// the construct is the row's own detail (a residue or foreign row's
    /// `detail`, an effect row's `effect`), so the rows a construct blocks
    /// are the rows that state it; the cause is a residue row's reason, or
    /// for a row of the MIR path the MIR kind or obligation its detail
    /// begins with, and the row's table for a foreign or an effect row. A
    /// lifted function is stopped by nothing.
    pub fn construct(&self) -> Option<(String, &str)> {
        match self {
            Self::Lifted(_) => None,
            Self::Residue(reason, detail) => Some((residue_cause(reason, detail).0, detail)),
            Self::Foreign(detail) => Some((self.table().to_string(), detail)),
            Self::Effect(effect) => Some((self.table().to_string(), effect)),
        }
    }
}

/// A residue row's cause and the rest of its detail: for a row of the MIR
/// path (`mir::Kind: rest`) the MIR kind and what follows it, for any other
/// row its reason and its whole detail.
fn residue_cause(reason: &str, detail: &str) -> (String, String) {
    match detail.strip_prefix("mir::") {
        Some(d) => match d.split_once(": ") {
            Some((kind, rest)) => (format!("mir::{kind}"), rest.to_string()),
            None => (format!("mir::{d}"), String::new()),
        },
        None => (reason.to_string(), detail.to_string()),
    }
}

/// The totals of a register: the functions of product code, and how many of
/// them each table holds. The four tables part the functions, so they sum
/// to `functions`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    /// Every function of product code.
    pub functions: usize,
    /// Those that lifted.
    pub lifted: usize,
    /// Those outside the lift's floor.
    pub residue: usize,
    /// Those at the boundary with a registry crate's type.
    pub foreign: usize,
    /// Those that perform or reach an operating-system effect.
    pub effect: usize,
}

impl Totals {
    /// The totals by the key each is written under, in the order written.
    pub fn fields(&self) -> [(&'static str, usize); 5] {
        [
            ("functions", self.functions),
            ("lifted", self.lifted),
            ("residue", self.residue),
            ("foreign", self.foreign),
            ("effect", self.effect),
        ]
    }
}

/// One row of the queue: what stops functions, and how many it stops.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Construct {
    /// The cause: see [`Status::construct`].
    pub cause: String,
    /// The construct: the detail the rows it blocks state.
    pub construct: String,
    /// The functions it blocks.
    pub functions: usize,
}

/// A queue in the order every register the tool writes ranks one: what
/// blocks the most first, and what blocks as many by its name.
pub fn ranked<K: Ord>(counts: BTreeMap<K, usize>) -> Vec<(K, usize)> {
    let mut queue: Vec<(K, usize)> = counts.into_iter().collect();
    queue.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    queue
}

/// One row of a ranked queue, in the shape of the core register's: its
/// table, the keys that name what blocks, and what it blocks counted under
/// `unit`.
pub fn queue_row(table: &str, names: &[(&str, &str)], unit: &str, count: usize) -> String {
    let mut out = format!("[[{table}]]\n");
    for (key, value) in names {
        out.push_str(&format!("{key} = {}\n", quoted(value)));
    }
    out.push_str(&format!("{unit} = {count}\n"));
    out
}

/// One function of the register.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Its crate path, `crate::module::Type::name`.
    pub function: String,
    /// What the lift decided.
    pub status: Status,
    /// Where a lifted function's definition parts from the Rust function:
    /// a cause the lift states, such as a Unicode table LexLean does not
    /// bind. A row that is not lifted has none.
    pub divergence: Option<String>,
    /// For a row that is not lifted, where the register records them: every
    /// construct the types of its signature state (cause and construct),
    /// whichever stops it first. A register an earlier tool wrote records
    /// none (`None`), and an empty list records that none does.
    pub stops: Option<Vec<(String, String)>>,
}

/// The key a row's [`Row::stops`] are written under, one `[cause,
/// construct]` pair each.
pub const STOPS: &str = "stops";

/// Every function of product code, by κ.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Register {
    /// Rows by κ.
    pub rows: BTreeMap<String, Row>,
}

impl Register {
    /// Read the function rows of a `frontier.toml` or a register file. Every
    /// row carries a κ that appears once, every function appears once, and
    /// every row that is not lifted is typed: a residue row its reason and
    /// detail, a foreign row the crate of its type, an effect row its effect.
    /// A register that is not one is [`UorustError::Malformed`] at `path`.
    /// The totals and the queue a register states are derived from these
    /// rows and are not read here: [`Register::read`] holds them to the rows.
    pub fn parse(path: &Path, text: &str) -> Result<Register, UorustError> {
        Register::rows_of(path, text).map(|(register, _)| register)
    }

    /// Read a register as its generator wrote it: its rows as
    /// [`Register::parse`] reads them, and, where it states its totals or its
    /// queue, those of its rows. A register written before either existed
    /// states neither and is read by its rows alone; one that states them
    /// otherwise was not written from its rows and is
    /// [`UorustError::Malformed`] at `path`.
    pub fn read(path: &Path, text: &str) -> Result<Register, UorustError> {
        let (register, doc) = Register::rows_of(path, text)?;
        match register.misstated(&doc) {
            Some(reason) => Err(UorustError::Malformed {
                path: path.to_path_buf(),
                reason,
            }),
            None => Ok(register),
        }
    }

    // TOML 1.2's Value::from_str parses an individual value, not a
    // top-level TOML document. Use toml::from_str for documents, including
    // commented registers, while retaining the same typed row validation.
    /// The rows of a register and the document they were read from.
    fn rows_of(path: &Path, text: &str) -> Result<(Register, toml::Value), UorustError> {
        let bad = |reason: String| UorustError::Malformed {
            path: path.to_path_buf(),
            reason,
        };
        let doc: toml::Value = toml::from_str(text).map_err(|e| bad(format!("{e}")))?;
        let mut register = Register::default();
        let mut functions = BTreeMap::new();
        for table in ["lifted", "residue", "foreign", "effect"] {
            let rows = doc.get(table).and_then(toml::Value::as_array);
            for row in rows.into_iter().flatten() {
                let field = |name: &str| {
                    row.get(name)
                        .and_then(toml::Value::as_str)
                        .filter(|v| !v.is_empty())
                        .map(str::to_string)
                        .ok_or_else(|| bad(format!("a {table} row without {name}: {row}")))
                };
                let kappa = field("kappa")?;
                let function = field("function")?;
                let status = match table {
                    "lifted" => Status::Lifted(field("definition")?),
                    "residue" => Status::Residue(field("reason")?, field("detail")?),
                    "foreign" => {
                        let detail = field("detail")?;
                        if !detail.contains(" crate with no LexLean model") {
                            return Err(bad(format!("a foreign row names no crate: {row}")));
                        }
                        Status::Foreign(detail)
                    }
                    _ => Status::Effect(field("effect")?),
                };
                if kappa.len() != 64 || !kappa.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(bad(format!("{function}: κ {kappa} is not a SHA-256")));
                }
                if functions.insert(function.clone(), ()).is_some() {
                    return Err(bad(format!("{function} has more than one row")));
                }
                let divergence = match row.get("divergence") {
                    None => None,
                    Some(_) if table != "lifted" => {
                        return Err(bad(format!("a {table} row with a divergence: {row}")));
                    }
                    Some(_) => Some(field("divergence")?),
                };
                let stops = match row.get(STOPS) {
                    None => None,
                    Some(_) if table == "lifted" => {
                        return Err(bad(format!("a lifted row with {STOPS}: {row}")));
                    }
                    Some(list) => {
                        let pair = |v: &toml::Value| match v.as_array().map(Vec::as_slice) {
                            Some([cause, construct]) => cause
                                .as_str()
                                .zip(construct.as_str())
                                .map(|(a, b)| (a.to_string(), b.to_string())),
                            _ => None,
                        };
                        let pairs: Option<Vec<(String, String)>> =
                            list.as_array().and_then(|l| l.iter().map(pair).collect());
                        Some(pairs.ok_or_else(|| {
                            bad(format!(
                                "{STOPS} is not a list of [cause, construct]: {row}"
                            ))
                        })?)
                    }
                };
                let new = Row {
                    function,
                    status,
                    divergence,
                    stops,
                };
                if register.rows.insert(kappa.clone(), new).is_some() {
                    return Err(bad(format!("κ {kappa} has more than one row")));
                }
            }
        }
        Ok((register, doc))
    }

    /// How the totals or the queue `doc` states differ from those of the
    /// rows, if they do: the totals where it has a `[lift]` table, and the
    /// queue, row for row in its ranked order, where it has that table or any
    /// `[[construct]]` row. Both are derived data, so a register that states
    /// them otherwise was not written from its rows; one that states neither
    /// is older than both and is not asked for them.
    fn misstated(&self, doc: &toml::Value) -> Option<String> {
        let totals = doc.get(LIFT);
        if let Some(stated) = totals {
            for (key, counted) in self.totals().fields() {
                let found = stated.get(key).and_then(toml::Value::as_integer);
                if found != i64::try_from(counted).ok() {
                    return Some(format!(
                        "[{LIFT}] states {key} = {} and the rows hold {counted}",
                        found.map_or_else(|| "nothing".to_string(), |n| n.to_string())
                    ));
                }
            }
        }
        let rows = doc.get(CONSTRUCT).and_then(toml::Value::as_array);
        if totals.is_none() && rows.is_none() {
            return None;
        }
        let stated: Vec<&toml::Value> = rows.into_iter().flatten().collect();
        let queue = self.queue();
        if stated.len() != queue.len() {
            return Some(format!(
                "the queue states {} [[{CONSTRUCT}]] rows and the rows give {}",
                stated.len(),
                queue.len()
            ));
        }
        for (i, (found, expected)) in stated.iter().zip(&queue).enumerate() {
            let text = |key: &str| found.get(key).and_then(toml::Value::as_str);
            let same = text(CONSTRUCT) == Some(expected.construct.as_str())
                && text(CAUSE) == Some(expected.cause.as_str())
                && found.get(UNIT).and_then(toml::Value::as_integer)
                    == i64::try_from(expected.functions).ok();
            if !same {
                return Some(format!(
                    "[[{CONSTRUCT}]] row {} of the queue is {found} and the rows give \
                     {} under {}, blocking {} {UNIT}",
                    i + 1,
                    quoted(&expected.construct),
                    quoted(&expected.cause),
                    expected.functions
                ));
            }
        }
        None
    }

    /// The totals: every function, and how many each table holds.
    pub fn totals(&self) -> Totals {
        let mut totals = Totals {
            functions: self.rows.len(),
            ..Totals::default()
        };
        for row in self.rows.values() {
            match row.status {
                Status::Lifted(_) => totals.lifted += 1,
                Status::Residue(..) => totals.residue += 1,
                Status::Foreign(_) => totals.foreign += 1,
                Status::Effect(_) => totals.effect += 1,
            }
        }
        totals
    }

    /// The work queue: each cause and detail that stops a function, with
    /// the functions it blocks, ranked ([`ranked`]). Every function that is
    /// not lifted is blocked by exactly one row, so the rows sum to the
    /// residue, foreign and effect totals.
    pub fn queue(&self) -> Vec<Construct> {
        let mut counts: BTreeMap<(String, &str), usize> = BTreeMap::new();
        for row in self.rows.values() {
            if let Some(key) = row.status.construct() {
                *counts.entry(key).or_default() += 1;
            }
        }
        ranked(counts)
            .into_iter()
            .map(|((cause, construct), functions)| Construct {
                cause,
                construct: construct.to_string(),
                functions,
            })
            .collect()
    }

    /// The totals and the queue as a register states them: the `[lift]`
    /// table, then one `[[construct]]` row per row of the queue. A register
    /// file and a projection's `frontier.toml` both carry this text.
    pub fn queue_text(&self) -> String {
        self.queue_text_with(None)
    }

    /// [`Register::queue_text`], and where the sites of the type
    /// constructs are given (by construct, [`Sites`]), each row whose cause
    /// is a type outside the lift with the sites that define the types its
    /// construct writes under [`DEFINED`] and the names it cannot place
    /// under [`UNSITED`]. A projection's `frontier.toml` carries them; a
    /// register file, written from rows alone, does not.
    pub fn queue_text_with(&self, sites: Option<&BTreeMap<String, Sites>>) -> String {
        let mut out = format!("\n[{LIFT}]\n");
        for (key, count) in self.totals().fields() {
            out.push_str(&format!("{key} = {count}\n"));
        }
        for row in self.queue() {
            out.push('\n');
            out.push_str(&queue_row(
                CONSTRUCT,
                &[(CONSTRUCT, &row.construct), (CAUSE, &row.cause)],
                UNIT,
                row.functions,
            ));
            if let Some(sites) = sites.filter(|_| row.cause == TYPE) {
                let (defined, unsited) = sites.get(&row.construct).cloned().unwrap_or_default();
                for (key, list) in [(DEFINED, defined), (UNSITED, unsited)] {
                    let quoted: Vec<String> = list.iter().map(|s| quoted(s)).collect();
                    out.push_str(&format!("{key} = [{}]\n", quoted.join(", ")));
                }
            }
        }
        out
    }

    /// How many functions lifted.
    pub fn lifted(&self) -> usize {
        self.rows
            .values()
            .filter(|r| matches!(r.status, Status::Lifted(_)))
            .count()
    }

    /// How many functions did not lift yet: the observation of the measure
    /// whose requirement is that every function of product code lifts. The
    /// rows the two counts take part the register, so they sum to its
    /// length; each is counted, so neither is a difference that could
    /// underflow.
    pub fn unlifted(&self) -> usize {
        self.rows
            .values()
            .filter(|r| !matches!(r.status, Status::Lifted(_)))
            .count()
    }

    /// The honesty report: how many functions lifted, and every row that
    /// did not by its cause (a residue row of the MIR path by the MIR kind
    /// or obligation that stopped it), as comment lines.
    pub fn honesty(&self) -> String {
        let mut by: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
        let (mut foreign, mut effect) = (0usize, 0usize);
        let mut mir = false;
        for row in self.rows.values() {
            match &row.status {
                Status::Lifted(_) => {}
                Status::Foreign(_) => foreign += 1,
                Status::Effect(_) => effect += 1,
                Status::Residue(reason, detail) => {
                    mir |= detail.starts_with("mir::");
                    let (cause, rest) = residue_cause(reason, detail);
                    *by.entry(cause).or_default().entry(rest).or_default() += 1;
                }
            }
        }
        let residue: usize = by.values().flat_map(BTreeMap::values).sum();
        let mut out = format!(
            "# Honesty report: {} of {} functions of product code are lifted; {residue}\n\
             # are residue, {foreign} foreign and {effect} effect rows.\n",
            self.lifted(),
            self.rows.len()
        );
        if residue > 0 {
            out.push_str("# Residue by cause:\n");
        }
        for (cause, details) in &by {
            let n: usize = details.values().sum();
            out.push_str(&format!("#   {cause}: {n}\n"));
            if cause.starts_with("mir::") {
                for (detail, k) in details.iter().filter(|(d, _)| !d.is_empty()) {
                    out.push_str(&format!("#     {k} {detail}\n"));
                }
            }
        }
        if mir {
            out.push_str(&crate::mir::coverage::report());
        }
        out.push('\n');
        out
    }

    /// The register file: the totals and the queue, then one row per
    /// function, by table and then function, without spans, so that only a
    /// function's own source moves its row.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "# The lift register, written by uorust: every function of product code by\n\
             # the κ of its question (crate path and normalized tokens). A lifted κ is a\n\
             # proved claim; a later projection that decides it unlifted is refused.\n\
             # [{LIFT}] counts the functions by table, and each [[{CONSTRUCT}]] row is what\n\
             # stops the {UNIT} it counts (the detail their rows state, under its\n\
             # cause), the one that stops the most first: the work queue.\n\n\
             spec = \"{SCHEMA}\"\n"
        );
        out.insert_str(out.find("spec = ").unwrap_or(0), &self.honesty());
        out.push_str(&self.queue_text());
        let mut rows: Vec<(&String, &Row)> = self.rows.iter().collect();
        rows.sort_by(|a, b| a.1.function.cmp(&b.1.function));
        for table in ["residue", "foreign", "effect", "lifted"] {
            for (kappa, row) in &rows {
                if row.status.table() != table {
                    continue;
                }
                out.push_str(&format!(
                    "\n[[{table}]]\nkappa = \"{kappa}\"\nfunction = {}\n",
                    quoted(&row.function)
                ));
                match &row.status {
                    Status::Lifted(d) => out.push_str(&format!("definition = {}\n", quoted(d))),
                    Status::Residue(reason, detail) => out.push_str(&format!(
                        "reason = {}\ndetail = {}\n",
                        quoted(reason),
                        quoted(detail)
                    )),
                    Status::Foreign(detail) => {
                        out.push_str(&format!("detail = {}\n", quoted(detail)));
                    }
                    Status::Effect(effect) => {
                        out.push_str(&format!("effect = {}\n", quoted(effect)));
                    }
                }
                if let Some(divergence) = &row.divergence {
                    out.push_str(&format!("divergence = {}\n", quoted(divergence)));
                }
                if let Some(stops) = &row.stops {
                    let pairs: Vec<String> = stops
                        .iter()
                        .map(|(cause, construct)| {
                            format!("[{}, {}]", quoted(cause), quoted(construct))
                        })
                        .collect();
                    out.push_str(&format!("{STOPS} = [{}]\n", pairs.join(", ")));
                }
            }
        }
        out
    }
}

/// The κ the incumbent records as lifted that the candidate decides
/// otherwise, each with both decisions: empty exactly when the candidate is
/// admitted. A κ the candidate does not hold is a question no longer asked
/// (its function changed or went away), not a regression.
///
/// With `per_function` (`uorust admit --parent`, the incumbent a parent's
/// register) the law is also held per function: a kappa the parent records as
/// stopped by a construct A (its cause and detail, [`Status::construct`]) is
/// counted under A again, or lifts, or is counted under another construct
/// only when the candidate shows that A no longer stops that function. A
/// function's row states only the first construct the lift met, so another
/// construct may stand in front of A while A still applies (a type of
/// another parameter that changed, a callee that came to reach an effect);
/// the candidate shows A gone in exactly these ways, and every other move is
/// refused:
///
/// - A is a construct of a type of the signature: both registers record
///   every construct the signature's types state ([`Row::stops`]), the
///   parent's holds A and the candidate's does not. The kappa is unchanged, so
///   the signature is the same tokens, and none of its types states A now.
/// - A is a call of a callee the register names by its path (`calls
///   c::T::f, which is not lifted`): the parent holds that function not
///   lifted and the candidate holds it lifted.
/// - A is an effect and the candidate counts the function under no effect:
///   the projection decides an effect before every other construct, so a
///   function it counts otherwise reaches none.
///
/// So a cause's count rises only by new questions (a kappa the parent does not
/// hold) and by functions whose blocker is shown gone. Whether another
/// function still states A decides nothing.
///
/// Ported from PR #45 (`admit_parent` of `4fa98dc8` and `235913fc`), folded
/// into this function behind the flag.
pub fn admit(incumbent: &Register, candidate: &Register, per_function: bool) -> Vec<String> {
    let lifted = |register: &Register| -> BTreeMap<String, bool> {
        register
            .rows
            .values()
            .map(|r| (r.function.clone(), matches!(r.status, Status::Lifted(_))))
            .collect()
    };
    let (before, after) = if per_function {
        (lifted(incumbent), lifted(candidate))
    } else {
        (BTreeMap::new(), BTreeMap::new())
    };
    let moved = incumbent.rows.iter().filter_map(|(kappa, row)| {
        if !per_function {
            return None;
        }
        let was = row.status.construct()?;
        let now = candidate.rows.get(kappa)?;
        let is = now.status.construct()?;
        if was == is {
            return None;
        }
        let pair = (was.0.clone(), was.1.to_string());
        let signature = row.stops.as_ref().is_some_and(|s| s.contains(&pair))
            && now.stops.as_ref().is_some_and(|s| !s.contains(&pair));
        let callee = (was.0 == "call")
            .then(|| was.1.strip_prefix("calls "))
            .flatten()
            .and_then(|c| c.strip_suffix(", which is not lifted"));
        let call =
            callee.is_some_and(|c| before.get(c) == Some(&false) && after.get(c) == Some(&true));
        let effect = was.0 == "effect" && is.0 != "effect";
        (!(signature || call || effect)).then(|| {
            format!(
                "{} (\u{3ba} {kappa}) was stopped by {} under {} and is now counted under {} \
                 ({}), and the candidate does not show that {} no longer stops it",
                row.function,
                quoted(was.1),
                quoted(&was.0),
                quoted(&is.0),
                describe(&now.status),
                quoted(was.1)
            )
        })
    });
    let moved: Vec<String> = moved.collect();
    incumbent
        .rows
        .iter()
        .filter(|(_, row)| matches!(row.status, Status::Lifted(_)))
        .filter_map(|(kappa, row)| {
            let now = candidate.rows.get(kappa)?;
            match &now.status {
                // A κ lifted exactly stays exact: a divergence is a weaker
                // claim.
                Status::Lifted(_) if row.divergence.is_none() && now.divergence.is_some() => {
                    Some(format!(
                        "{} (κ {kappa}) was lifted exactly and now diverges: {}",
                        row.function,
                        now.divergence.as_deref().unwrap_or_default()
                    ))
                }
                Status::Lifted(_) => None,
                other => Some(format!(
                    "{} (κ {kappa}) was lifted and is now {}",
                    row.function,
                    describe(other)
                )),
            }
        })
        .chain(moved)
        .collect()
}

/// The closure measure's admission law (`uorust admit --parent`), apart
/// from the lift's ([`admit`]) and counted neither a lift nor a proof: a κ
/// the parent's measure `was` states closed, that the candidate still holds
/// and does not lift, is stated closed by the candidate's measure `now` in
/// every configuration `was` states it closed in, or it is reopened. A
/// candidate with no measure states none. A reopening is admitted only for
/// a κ `reopen` names, an explicitly authorized semantic transition of that
/// one κ; an entry of `reopen` that is not a κ, that `was` does not state
/// closed, or that the candidate does not reopen authorizes nothing and is
/// refused, so no authorization is blanket or stale. Each refusal names the
/// function and its κ, and a reopening the configurations it drops.
///
/// Ported from PR #45 (f404f27b and d662bd3c, `admit` of a register whose
/// `embedded` status held the closed κ, author Claude): here the closed κs
/// are the separate measure of D45-6, and the transition is the owner's
/// exact per-κ authorization.
pub fn admit_closure(
    parent: &Register,
    was: &Closure,
    candidate: &Register,
    now: &Closure,
    reopen: &[String],
) -> Vec<String> {
    let mut refused = Vec::new();
    let mut reopened = std::collections::BTreeSet::new();
    for (kappa, at) in &was.closed {
        let Some(row) = candidate.rows.get(kappa) else {
            continue;
        };
        if matches!(row.status, Status::Lifted(_)) {
            continue;
        }
        let kept = now.closed.get(kappa);
        let dropped: Vec<&str> = at
            .iter()
            .map(|w| w.configuration.as_str())
            .filter(|c| !kept.is_some_and(|k| k.iter().any(|a| a.configuration == *c)))
            .collect();
        if dropped.is_empty() {
            continue;
        }
        reopened.insert(kappa.as_str());
        if !reopen.iter().any(|r| r == kappa) {
            let function = parent
                .rows
                .get(kappa)
                .map_or(&row.function, |r| &r.function);
            refused.push(format!(
                "{function} (κ {kappa}) was embedded-closed and is reopened in {}, \
                 which no --reopen of its κ authorizes",
                dropped.join(", ")
            ));
        }
    }
    for entry in reopen {
        let why = if entry.len() != 64 || !entry.bytes().all(|b| b.is_ascii_hexdigit()) {
            "is not a κ"
        } else if !was.closed.contains_key(entry) {
            "names a κ the parent's measure states not closed"
        } else if !reopened.contains(entry.as_str()) {
            "names a κ the candidate does not reopen"
        } else {
            continue;
        };
        refused.push(format!("--reopen {entry} {why}"));
    }
    refused
}

fn describe(status: &Status) -> String {
    match status {
        Status::Lifted(d) => format!("lifted to {d}"),
        Status::Residue(_, detail) => format!("residue: {detail}"),
        Status::Foreign(detail) => format!("foreign: {detail}"),
        Status::Effect(effect) => format!("an effect: {effect}"),
    }
}

fn quoted(text: &str) -> String {
    toml::Value::String(text.to_string()).to_string()
}

/// Where a function's body is embedded with its reach closed, in one
/// configuration whose dump compiles it: the configuration, the digest of
/// the module project that holds the body (what a verification of the
/// project is a receipt of), and the digest of the body's term.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EmbeddedAt {
    /// The configuration, as its record names it.
    pub configuration: String,
    /// The module project's digest.
    pub project: String,
    /// The body's term's digest.
    pub body: String,
}

/// The table of the functions whose bodies are embedded-closed, one
/// `[[embedded]]` row each.
pub const EMBEDDED: &str = "embedded";

/// The table of the closure measure's counts.
pub const CLOSURE: &str = "closure";

/// The closure measure: the functions of product code whose body is
/// embedded-closed in every configuration whose dump compiles it (embedded,
/// every construct defined by the evaluator, every call reaching a linked
/// body, [`crate::embed::BodyFact`]), each with the module projects that
/// hold it. It is a measure apart from the lift register and never a part
/// of it: a row's table (lifted, residue, foreign or effect), the totals
/// those tables sum to, the work queue and every count the ratchet holds
/// read the [`Register`] alone, which this neither changes nor is read
/// into. Closure is neither a lift nor a proof: the tool verifies no
/// project, and a reader that counts a function closed joins each
/// project's digest to a receipt of its verification.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Closure {
    /// The closed functions' configurations, by κ: every κ a row of the
    /// register the measure is of.
    pub closed: BTreeMap<String, Vec<EmbeddedAt>>,
}

impl Closure {
    /// Read the measure a `frontier.toml` states of `register`, the
    /// register read from the same text: its `[[embedded]]` rows and, where
    /// it states one, its `[closure]` table. Each row names the κ and the
    /// function of a row of `register` (identity: a κ the register does not
    /// hold, or holds for another function, is refused), once, with its
    /// configurations, projects and bodies as [`EMBEDDED_SHAPE`] says; the
    /// counts the table states are those of the rows, a count of zero
    /// included. A text with neither states no measure and reads as empty.
    pub fn read(path: &Path, text: &str, register: &Register) -> Result<Closure, UorustError> {
        let bad = |reason: String| UorustError::Malformed {
            path: path.to_path_buf(),
            reason,
        };
        let doc: toml::Value = toml::from_str(text).map_err(|e| bad(format!("{e}")))?;
        let mut closure = Closure::default();
        let rows = doc.get(EMBEDDED).and_then(toml::Value::as_array);
        for row in rows.into_iter().flatten() {
            let field = |name: &str| {
                row.get(name)
                    .and_then(toml::Value::as_str)
                    .filter(|v| !v.is_empty())
                    .map(str::to_string)
                    .ok_or_else(|| bad(format!("an {EMBEDDED} row without {name}: {row}")))
            };
            let (kappa, function) = (field("kappa")?, field("function")?);
            match register.rows.get(&kappa) {
                None => {
                    return Err(bad(format!(
                        "an {EMBEDDED} row names κ {kappa}, which no function row holds"
                    )));
                }
                Some(held) if held.function != function => {
                    return Err(bad(format!(
                        "an {EMBEDDED} row names {function} by κ {kappa}, which is {}'s",
                        held.function
                    )));
                }
                Some(_) => {}
            }
            let at = embedded_at(row)
                .ok_or_else(|| bad(format!("an {EMBEDDED} row {EMBEDDED_SHAPE}: {row}")))?;
            if closure.closed.insert(kappa.clone(), at).is_some() {
                return Err(bad(format!(
                    "{function} (κ {kappa}) has more than one {EMBEDDED} row"
                )));
            }
        }
        if let Some(stated) = doc.get(CLOSURE) {
            for (key, counted) in closure.counts(register) {
                let found = stated.get(key).and_then(toml::Value::as_integer);
                if found != i64::try_from(counted).ok() {
                    return Err(bad(format!(
                        "[{CLOSURE}] states {key} = {} and the rows hold {counted}",
                        found.map_or_else(|| "nothing".to_string(), |n| n.to_string())
                    )));
                }
            }
        } else if !closure.closed.is_empty() {
            return Err(bad(format!(
                "{} {EMBEDDED} rows and no [{CLOSURE}] table",
                closure.closed.len()
            )));
        }
        Ok(closure)
    }

    /// The measure's counts by the key each is written under: the
    /// functions it is over (the register's, the same denominator the lift
    /// counts), the closed ones, and the closed ones by the table their row
    /// keeps in `register`, so a reader sees closure beside each
    /// classification and never in place of one.
    pub fn counts(&self, register: &Register) -> Vec<(&'static str, usize)> {
        let mut by = [0usize; 4];
        for kappa in self.closed.keys() {
            let i = match register.rows.get(kappa).map(|r| &r.status) {
                Some(Status::Lifted(_)) => 0,
                Some(Status::Residue(..)) => 1,
                Some(Status::Foreign(_)) => 2,
                Some(Status::Effect(_)) => 3,
                None => continue,
            };
            by[i] += 1;
        }
        vec![
            ("functions", register.rows.len()),
            ("closed", self.closed.len()),
            ("lifted", by[0]),
            ("residue", by[1]),
            ("foreign", by[2]),
            ("effect", by[3]),
        ]
    }

    /// The measure as a `frontier.toml` states it after its function rows:
    /// the `[closure]` counts, then one `[[embedded]]` row per closed
    /// function, by function, with its span where `spans` holds it. Nothing
    /// where no embedding was read, so a projection without one reads as it
    /// always did.
    pub fn text(
        &self,
        register: &Register,
        spans: &BTreeMap<String, String>,
        measured: bool,
    ) -> String {
        if !measured {
            return String::new();
        }
        let mut out = format!(
            "\n# Closure, a measure apart from the lift: the functions whose body is\n\
             # embedded-closed in every configuration whose dump compiles it. It is\n\
             # not a lift and not a proof, and no [{LIFT}] count reads it.\n\
             [{CLOSURE}]\n"
        );
        for (key, count) in self.counts(register) {
            out.push_str(&format!("{key} = {count}\n"));
        }
        let mut rows: Vec<(&String, &String, &Vec<EmbeddedAt>)> = self
            .closed
            .iter()
            .filter_map(|(k, at)| Some((&register.rows.get(k)?.function, k, at)))
            .collect();
        rows.sort();
        for (function, kappa, at) in rows {
            out.push_str(&format!(
                "\n[[{EMBEDDED}]]\nkappa = \"{kappa}\"\nfunction = {}\n",
                quoted(function)
            ));
            if let Some(span) = spans.get(function) {
                out.push_str(&format!("span = {}\n", quoted(span)));
            }
            out.push_str(&embedded_fields(at));
        }
        out
    }
}

/// An embedded-closed row's own keys, as a frontier writes them: the
/// configurations, and in the same order each one's module project and
/// body digest.
pub fn embedded_fields(at: &[EmbeddedAt]) -> String {
    let list = |f: &dyn Fn(&EmbeddedAt) -> &str| {
        at.iter()
            .map(|a| quoted(f(a)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!(
        "configurations = [{}]\nprojects = [{}]\nbodies = [{}]\n",
        list(&|a| &a.configuration),
        list(&|a| &a.project),
        list(&|a| &a.body)
    )
}

/// What an embedded-closed row holds, as a refusal of one that does not
/// states it.
const EMBEDDED_SHAPE: &str = "needs configurations, projects and bodies, three lists of \
     strings of one nonempty length, each project and body a SHA-256";

/// An embedded-closed row's configurations, projects and bodies, read
/// back, where the row holds them as [`EMBEDDED_SHAPE`] says.
fn embedded_at(row: &toml::Value) -> Option<Vec<EmbeddedAt>> {
    let list = |key: &str| -> Option<Vec<String>> {
        row.get(key)?
            .as_array()?
            .iter()
            .map(|v| v.as_str().map(str::to_string))
            .collect()
    };
    let (configurations, projects, bodies) =
        (list("configurations")?, list("projects")?, list("bodies")?);
    let sha = |d: &String| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit());
    let shaped = !configurations.is_empty()
        && projects.len() == configurations.len()
        && bodies.len() == configurations.len()
        && projects.iter().chain(&bodies).all(sha);
    shaped.then(|| {
        configurations
            .into_iter()
            .zip(projects)
            .zip(bodies)
            .map(|((configuration, project), body)| EmbeddedAt {
                configuration,
                project,
                body,
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(function: &str, status: Status) -> (String, Row) {
        (
            kappa(function, "fn f () {}"),
            Row {
                function: function.into(),
                status,
                divergence: None,
                stops: None,
            },
        )
    }

    #[test]
    fn a_lifted_kappa_that_turns_unlifted_is_refused() {
        let lifted = row("c::f", Status::Lifted("Behavior::f".into()));
        let other = row("c::g", Status::Residue("form".into(), "a loop".into()));
        let incumbent = Register {
            rows: [lifted.clone(), other.clone()].into_iter().collect(),
        };
        // Still lifted, and the residue row lifted too: admitted.
        let better = Register {
            rows: [
                lifted.clone(),
                (
                    other.0.clone(),
                    Row {
                        function: "c::g".into(),
                        status: Status::Lifted("Behavior::g".into()),
                        divergence: None,
                        stops: None,
                    },
                ),
            ]
            .into_iter()
            .collect(),
        };
        assert!(admit(&incumbent, &better, false).is_empty());
        // The lifted function's source changed: a new question, admitted.
        let changed = Register {
            rows: [other.clone()].into_iter().collect(),
        };
        assert!(admit(&incumbent, &changed, false).is_empty());
        // The same κ decided as residue: refused, naming it.
        let worse = Register {
            rows: [
                (
                    lifted.0.clone(),
                    Row {
                        function: "c::f".into(),
                        status: Status::Residue("call".into(), "calls g".into()),
                        divergence: None,
                        stops: None,
                    },
                ),
                other,
            ]
            .into_iter()
            .collect(),
        };
        let refused = admit(&incumbent, &worse, false);
        assert_eq!(refused.len(), 1);
        assert!(refused[0].contains(&lifted.0), "{refused:?}");
        // The same κ lifted, but now with a divergence: a weaker claim,
        // refused; a κ that diverged and now lifts exactly is admitted.
        let diverging = |r: &(String, Row)| {
            let mut r = r.clone();
            r.1.divergence = Some("no Unicode case table".into());
            r
        };
        let weaker = Register {
            rows: [diverging(&lifted)].into_iter().collect(),
        };
        let refused = admit(&incumbent, &weaker, false);
        assert_eq!(refused.len(), 1);
        assert!(refused[0].contains("now diverges"), "{refused:?}");
        assert!(admit(&weaker, &incumbent, false).is_empty());
    }

    /// The law per function: an unchanged kappa stays under the construct the
    /// parent stated for it until the candidate shows that construct gone
    /// for that function: a type of its signature no longer states it, its
    /// callee lifted, or it reaches no effect. Whether another function
    /// still states the construct decides nothing.
    #[test]
    fn a_function_moves_on_only_when_its_construct_is_shown_gone() {
        let pair = |cause: &str, detail: &str| (cause.to_string(), detail.to_string());
        let residue = |f: &str, cause: &str, detail: &str, stops: Option<Vec<(String, String)>>| {
            let (k, mut r) = row(f, Status::Residue(cause.into(), detail.into()));
            r.stops = stops;
            (k, r)
        };
        let register = |rows: Vec<(String, Row)>| Register {
            rows: rows.into_iter().collect(),
        };
        let (a, b) = (pair("type", "A"), pair("type", "B"));
        // The parent: f's signature states A and B, the lift met A first;
        // A is the only construct of the register that states A.
        let parent = register(vec![
            residue("c::f", "type", "A", Some(vec![a.clone(), b.clone()])),
            residue("c::h", "form", "a loop", Some(vec![])),
        ]);
        // The refuter's first case: another type of the signature changed
        // and now stands in front of A, which still applies to f and stops
        // no other function. Refused, naming f and A.
        let masked = register(vec![
            residue("c::f", "type", "B", Some(vec![b.clone(), a.clone()])),
            residue("c::h", "form", "a loop", Some(vec![])),
        ]);
        let refused = admit(&parent, &masked, true);
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert!(
            refused[0].starts_with("c::f ") && refused[0].contains("\"A\""),
            "{refused:?}"
        );
        // A is gone from f's signature: f moves on to B. Admitted, and the
        // cause `type` keeps its count by a function whose blocker went.
        let moved_on = register(vec![
            residue("c::f", "type", "B", Some(vec![b.clone()])),
            residue("c::h", "form", "a loop", Some(vec![])),
        ]);
        assert!(admit(&parent, &moved_on, true).is_empty());
        // A candidate that records no signature constructs shows nothing.
        let unrecorded = register(vec![
            residue("c::f", "type", "B", None),
            residue("c::h", "form", "a loop", None),
        ]);
        assert_eq!(admit(&parent, &unrecorded, true).len(), 1);
        // A construct of the body (h's loop) never moves while h's tokens
        // are the same, though no function states it any more.
        let collided = register(vec![
            residue("c::f", "type", "A", Some(vec![a.clone(), b.clone()])),
            residue("c::h", "collision", "h", Some(vec![])),
        ]);
        let refused = admit(&parent, &collided, true);
        assert!(
            refused.len() == 1 && refused[0].starts_with("c::h "),
            "{refused:?}"
        );
        // Lifting is always admitted; a new kappa is counted under anything.
        let lifted = register(vec![
            row("c::f", Status::Lifted("Behavior::f".into())),
            row("c::h", Status::Lifted("Behavior::h".into())),
        ]);
        assert!(admit(&parent, &lifted, true).is_empty());
        let mut grown = masked.clone();
        let (_, f) = grown
            .rows
            .remove(&kappa("c::f", "fn f () {}"))
            .map(|r| ((), r))
            .expect("f");
        grown.rows.insert(kappa("c::f", "fn f () { 1 }"), f);
        assert!(admit(&parent, &grown, true).is_empty());
        // A call names its callee by path: f's callee lifted, so f moves on
        // to its next call. The refuter's second case: a homonym callee of
        // another type is still residue, and that decides nothing for f.
        let calls = |callee: &str| pair("call", &format!("calls {callee}, which is not lifted"));
        let make = calls("c::Alpha::make");
        let k = calls("c::k");
        let at = |status: Status| status;
        let callers = |alpha: Status, f: (String, String), beta: Status| {
            register(vec![
                row("c::Alpha::make", at(alpha)),
                row("c::Beta::make", at(beta)),
                residue("c::f", &f.0, &f.1, Some(vec![])),
                residue("c::k", "form", "a loop", Some(vec![])),
            ])
        };
        let form = || Status::Residue("form".into(), "a loop".into());
        let before = callers(form(), make.clone(), form());
        let advanced = callers(Status::Lifted("Behavior::make".into()), k.clone(), form());
        assert!(admit(&before, &advanced, true).is_empty());
        let other = callers(form(), k.clone(), Status::Lifted("Behavior::make".into()));
        assert_eq!(admit(&before, &other, true).len(), 1);
        // An effect the function no longer reaches; and the reverse, a
        // callee that came to reach one while the loop still stops h.
        let effect = register(vec![row("c::h", Status::Effect("Fs effect: read".into()))]);
        let looped = register(vec![residue("c::h", "form", "a loop", Some(vec![]))]);
        assert!(admit(&effect, &looped, true).is_empty());
        assert_eq!(admit(&looped, &effect, true).len(), 1);
        // As the files are read: the signature constructs round-trip, a
        // lifted row carries none, and a pair that is not one is refused.
        assert_eq!(
            Register::read(Path::new("p"), &parent.to_text()),
            Ok(parent.clone())
        );
        assert_eq!(
            Register::read(Path::new("p"), &moved_on.to_text()),
            Ok(moved_on.clone())
        );
        let stray = lifted.to_text().replace(
            "definition = \"Behavior::f\"\n",
            "definition = \"Behavior::f\"\nstops = []\n",
        );
        assert!(Register::parse(Path::new("p"), &stray).is_err());
        let bent = parent
            .to_text()
            .replace("stops = [[\"type\", \"A\"]", "stops = [[\"type\"]");
        assert!(Register::parse(Path::new("p"), &bent).is_err());
        // Without the law per function (the admits a projection runs) the
        // lifted law alone holds: the masked move is admitted.
        assert!(admit(&parent, &masked, false).is_empty());
    }

    /// A type construct names the types of its chain by their owners and
    /// its leaf by its paths, kept whole, and marks the owners of places; a
    /// field is no type. Its row carries the sites and the unplaced names a
    /// projection found for it, and a row of another cause carries none.
    #[test]
    fn a_type_construct_row_carries_the_sites_of_its_types() {
        let construct = "type outside the lift: Mid.leaf: Enum::Big.0: RefCell<a::Node>";
        let names =
            |c| -> Vec<(&str, bool)> { named_types(c).iter().map(|n| (n.name, n.place)).collect() };
        assert_eq!(
            names(construct),
            [
                ("Mid", true),
                ("Enum::Big", true),
                ("RefCell", false),
                ("a::Node", false)
            ]
        );
        assert_eq!(names("type outside the lift: f64"), [("f64", false)]);
        assert_eq!(
            names("type outside the lift: a::Outer, whose field x holds Leaf.y: u8")
                .iter()
                .map(|n| n.0)
                .collect::<Vec<_>>(),
            ["a::Outer", "whose", "field", "x", "holds", "Leaf", "u8"]
        );
        let sites: BTreeMap<String, Sites> = [(
            construct.to_string(),
            (
                vec!["a.rs:3".to_string(), "a.rs:9".to_string()],
                vec!["Made".to_string()],
            ),
        )]
        .into_iter()
        .collect();
        let register = Register {
            rows: [
                row("c::f", Status::Residue("type".into(), construct.into())),
                row("c::g", Status::Residue("form".into(), "Mid.leaf".into())),
            ]
            .into_iter()
            .collect(),
        };
        let text = register.queue_text_with(Some(&sites));
        assert!(
            text.contains(&format!(
                "cause = \"type\"\nfunctions = 1\n{DEFINED} = [\"a.rs:3\", \"a.rs:9\"]\n\
                 {UNSITED} = [\"Made\"]\n"
            )),
            "{text}"
        );
        assert_eq!(text.matches(DEFINED).count(), 1, "{text}");
        // Without sites the text is the register file's, and a file that
        // carries the sites reads back to the same rows.
        assert!(!register.queue_text().contains(DEFINED));
        let file = register.to_text().replace(&register.queue_text(), &text);
        assert!(file.contains(DEFINED));
        let read = Register::read(Path::new("frontier.toml"), &file);
        assert_eq!(read, Ok(register));
    }

    #[test]
    fn the_register_round_trips_and_rows_are_typed() {
        let register = Register {
            rows: [
                row("c::f", Status::Lifted("Behavior::f".into())),
                {
                    let (k, mut r) = row("c::e", Status::Lifted("Behavior::e".into()));
                    r.divergence = Some("lowers ASCII letters only".into());
                    (k, r)
                },
                row("c::g", Status::Effect("Fs effect: std::fs::read".into())),
                row(
                    "c::h",
                    Status::Foreign(
                        "takes or returns syn::Expr, a type of the syn crate with no LexLean model"
                            .into(),
                    ),
                ),
                row("c::i", Status::Residue("form".into(), "a \"loop\"".into())),
            ]
            .into_iter()
            .collect(),
        };
        let at = Path::new("frontier.toml");
        assert_eq!(
            Register::parse(at, &register.to_text()),
            Ok(register.clone())
        );
        assert_eq!((register.lifted(), register.unlifted()), (2, 3));
        assert_eq!(register.lifted() + register.unlifted(), register.rows.len());
        let stray = "[[residue]]\nkappa = \"00\"\nfunction = \"c::f\"\nreason = \"form\"\ndetail = \"d\"\ndivergence = \"x\"\n";
        assert!(Register::parse(at, stray).is_err());
        let untyped = "[[residue]]\nkappa = \"00\"\nfunction = \"c::f\"\n";
        assert!(Register::parse(at, untyped).is_err());
        let twice = format!(
            "{}\n[[lifted]]\nkappa = \"{}\"\nfunction = \"c::f\"\ndefinition = \"D\"\n",
            register.to_text(),
            kappa("c::z", "")
        );
        assert!(
            Register::parse(at, &twice).is_err_and(|e| e.to_string().contains("more than one row"))
        );
    }

    #[test]
    fn the_preimage_is_the_models_fixture() {
        // Kappa::kappaPreimageFixture, which Kappa::theFixtureIsThePreimage
        // proves is the model's preimage of these two inputs.
        let model = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/src/Kappa.lex.tex"),
        )
        .expect("Kappa.lex.tex");
        let at = model
            .find("name: kappaPreimageFixture,")
            .expect("the fixture");
        let body = &model[at..model[at..].find("\n}").map_or(model.len(), |e| at + e)];
        let mut bytes = Vec::new();
        for piece in body.split("(ctor Symbol.").skip(1) {
            if piece.starts_with("newline") {
                bytes.push(b'\n');
            } else {
                let n = piece
                    .trim_start_matches("byte ")
                    .split(')')
                    .next()
                    .expect("a byte");
                bytes.push(n.trim().parse::<u8>().expect("a byte"));
            }
        }
        assert_eq!(kappa_preimage("c::f", "fn f () {}"), bytes);
    }

    #[test]
    #[should_panic(expected = "newline")]
    fn a_path_with_a_newline_is_refused() {
        let _ = kappa_preimage("c::f\ng", "x");
    }

    #[test]
    fn kappa_depends_on_path_and_tokens() {
        assert_ne!(kappa("c::f", "fn f () {}"), kappa("c::g", "fn f () {}"));
        assert_ne!(kappa("c::f", "fn f () {}"), kappa("c::f", "fn f () { 1 }"));
        assert_eq!(kappa("c::f", "x").len(), 64);
    }

    // The register as the work queue: its totals and its ranked
    // `[[construct]]` rows, written by the tool as data.

    /// Two lifted functions, and eight that are not: three stopped by one
    /// type, two by one MIR kind and detail, one by another detail of that
    /// kind, one foreign and one effect row.
    fn queued() -> Register {
        let foreign = "takes or returns syn::Expr, a type of the syn crate with no LexLean model";
        let residue = |reason: &str, detail: &str| Status::Residue(reason.into(), detail.into());
        Register {
            rows: [
                row("c::a", Status::Lifted("Behavior::a".into())),
                row("c::b", Status::Lifted("Behavior::b".into())),
                row("c::t1", residue("type", "type outside the lift: Wide")),
                row("c::t2", residue("type", "type outside the lift: Wide")),
                row("c::t3", residue("type", "type outside the lift: Wide")),
                row("c::m1", residue("mir", "mir::Rvalue::Ref: Mut")),
                row("c::m2", residue("mir", "mir::Rvalue::Ref: Mut")),
                row("c::m3", residue("mir", "mir::Rvalue::Ref: Shared")),
                row("c::x", Status::Foreign(foreign.into())),
                row("c::e", Status::Effect("Fs effect: std::fs::read".into())),
            ]
            .into_iter()
            .collect(),
        }
    }

    #[test]
    fn the_register_carries_its_totals_and_its_ranked_queue() {
        let register = queued();
        let totals = register.totals();
        assert_eq!(
            totals,
            Totals {
                functions: 10,
                lifted: 2,
                residue: 6,
                foreign: 1,
                effect: 1
            }
        );
        // The tables part the functions.
        assert_eq!(
            totals.lifted + totals.residue + totals.foreign + totals.effect,
            totals.functions
        );
        // Ranked: what blocks the most first, then by cause and construct.
        let queue = register.queue();
        let listed: Vec<(&str, &str, usize)> = queue
            .iter()
            .map(|c| (c.cause.as_str(), c.construct.as_str(), c.functions))
            .collect();
        assert_eq!(
            listed,
            [
                ("type", "type outside the lift: Wide", 3),
                ("mir::Rvalue::Ref", "mir::Rvalue::Ref: Mut", 2),
                ("effect", "Fs effect: std::fs::read", 1),
                (
                    "foreign",
                    "takes or returns syn::Expr, a type of the syn crate with no LexLean model",
                    1
                ),
                ("mir::Rvalue::Ref", "mir::Rvalue::Ref: Shared", 1),
            ]
        );
        // Every function that is not lifted is blocked by exactly one row.
        assert_eq!(
            queue.iter().map(|c| c.functions).sum::<usize>(),
            register.unlifted()
        );
        // The file states both as data, in that order, and reads back.
        let text = register.to_text();
        let doc: toml::Value = toml::from_str(&text).expect("the register is TOML");
        for (key, count) in totals.fields() {
            assert_eq!(
                doc[LIFT].get(key).and_then(toml::Value::as_integer),
                i64::try_from(count).ok(),
                "{key}"
            );
        }
        let written: Vec<(&str, &str, i64)> = doc[CONSTRUCT]
            .as_array()
            .expect("the queue")
            .iter()
            .map(|r| {
                (
                    r[CAUSE].as_str().expect("a cause"),
                    r[CONSTRUCT].as_str().expect("a construct"),
                    r[UNIT].as_integer().expect("a count"),
                )
            })
            .collect();
        assert_eq!(written.len(), listed.len());
        for (w, l) in written.iter().zip(&listed) {
            assert_eq!((w.0, w.1, usize::try_from(w.2).ok()), (l.0, l.1, Some(l.2)));
        }
        // A construct is the detail the rows it blocks state.
        let blocked = doc["residue"]
            .as_array()
            .expect("residue rows")
            .iter()
            .filter(|r| r["detail"].as_str() == Some(listed[0].1))
            .count();
        assert_eq!(blocked, listed[0].2);
        assert_eq!(
            Register::parse(Path::new("register.toml"), &text),
            Ok(register)
        );
    }

    /// The totals and the queue are derived data: a register that states
    /// them otherwise than its rows give was not written from its rows.
    #[test]
    fn a_register_whose_queue_is_not_its_rows_is_refused() {
        let at = Path::new("register.toml");
        let text = queued().to_text();
        let refused = |planted: String| match Register::read(at, &planted) {
            Err(UorustError::Malformed { reason, .. }) => reason,
            other => panic!("expected Malformed, got {other:?}"),
        };
        assert!(text.contains("lifted = 2\n") && text.contains("functions = 3\n"));
        // A total raised by hand.
        let reason = refused(text.replace("lifted = 2\n", "lifted = 3\n"));
        assert!(
            reason.contains("lifted = 3") && reason.contains("hold 2"),
            "{reason}"
        );
        // A total left out.
        let reason = refused(text.replace("foreign = 1\n", ""));
        assert!(reason.contains("foreign = nothing"), "{reason}");
        // A count of the queue lowered by hand.
        let reason = refused(text.replace("functions = 3\n", "functions = 2\n"));
        assert!(reason.contains("row 1"), "{reason}");
        // The queue cut off after its totals.
        let cut = format!(
            "{}{}",
            &text[..text.find("\n[[construct]]").expect("a queue")],
            &text[text.find("\n[[residue]]").expect("rows")..]
        );
        let reason = refused(cut);
        assert!(reason.contains("0 [[construct]] rows"), "{reason}");
        // Two rows out of rank.
        let rows: Vec<&str> = text.split("\n[[construct]]").collect();
        let mut swapped = rows.clone();
        swapped.swap(1, 2);
        assert_ne!(rows, swapped);
        let reason = refused(swapped.join("\n[[construct]]"));
        assert!(reason.contains("row 1"), "{reason}");
        // A queue without its totals is held to the rows as well.
        let headless = format!(
            "{}{}",
            &text[..text.find("\n[lift]\n").expect("the totals")],
            &text[text.find("\n[[construct]]").expect("a queue")..]
        );
        let doc: toml::Value = toml::from_str(&headless).expect("TOML");
        assert!(doc.get(LIFT).is_none() && doc.get(CONSTRUCT).is_some());
        assert!(Register::read(at, &headless).is_ok());
        let reason = refused(headless.replace("functions = 3\n", "functions = 4\n"));
        assert!(reason.contains("row 1"), "{reason}");
    }

    /// A register as the tool wrote it before it carried its totals and its
    /// queue: its rows are read, admitted against and checked as they were.
    #[test]
    fn an_older_register_is_still_read_admitted_and_checked() {
        let (kf, kg) = (kappa("c::f", "fn f () {}"), kappa("c::g", "fn f () {}"));
        let older = format!(
            "# The lift register, written by uorust: every function of product code by\n\
             # the κ of its question (crate path and normalized tokens). A lifted κ is a\n\
             # proved claim; a later projection that decides it unlifted is refused.\n\n\
             # Honesty report: 1 of 2 functions of product code are lifted; 1\n\
             # are residue, 0 foreign and 0 effect rows.\n\
             # Residue by cause:\n\
             #   form: 1\n\n\
             spec = \"uorust/register/1\"\n\n\
             [[residue]]\nkappa = \"{kg}\"\nfunction = \"c::g\"\nreason = \"form\"\ndetail = \"a loop\"\n\n\
             [[lifted]]\nkappa = \"{kf}\"\nfunction = \"c::f\"\ndefinition = \"Behavior::f\"\n"
        );
        let register = Register {
            rows: [
                row("c::f", Status::Lifted("Behavior::f".into())),
                row("c::g", Status::Residue("form".into(), "a loop".into())),
            ]
            .into_iter()
            .collect(),
        };
        let at = Path::new("register.toml");
        assert_eq!(Register::parse(at, &older), Ok(register.clone()));
        // What this tool writes for the same rows differs only by the queue.
        let now = register.to_text();
        assert!(now.contains("\n[lift]\n") && !older.contains("\n[lift]\n"));
        assert_eq!(Register::parse(at, &now), Ok(register.clone()));
        // Admission against the older register: the same rows are admitted,
        // and its lifted κ decided otherwise is refused.
        let worse = Register {
            rows: [
                row("c::f", Status::Residue("call".into(), "calls g".into())),
                row("c::g", Status::Residue("form".into(), "a loop".into())),
            ]
            .into_iter()
            .collect(),
        };
        let incumbent = Register::parse(at, &older).expect("an older register");
        assert!(admit(&incumbent, &register, false).is_empty());
        assert_eq!(admit(&incumbent, &worse, false).len(), 1);
        // Through the file: `check_register` reads the older file, admits
        // against it, and reports that it is not what this run writes;
        // `write_register` then writes the queue beside the same rows.
        let dir =
            std::env::temp_dir().join(format!("uorust-older-register-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        let file = dir.join("register.toml");
        let projection = |r: &Register| -> BTreeMap<String, Vec<u8>> {
            [("frontier.toml".to_string(), r.to_text().into_bytes())]
                .into_iter()
                .collect()
        };
        std::fs::write(&file, &older).expect("write");
        assert_eq!(crate::admit(&file, &projection(&register)), Ok(()));
        assert!(matches!(
            crate::check_register(&file, &projection(&register)),
            Err(UorustError::Stale(_))
        ));
        assert!(matches!(
            crate::check_register(&file, &projection(&worse)),
            Err(UorustError::Regressed(_))
        ));
        assert!(matches!(
            crate::write_register(&file, &projection(&worse)),
            Err(UorustError::Regressed(_))
        ));
        assert_eq!(std::fs::read_to_string(&file).expect("kept"), older);
        crate::write_register(&file, &projection(&register)).expect("the register is rewritten");
        assert_eq!(std::fs::read_to_string(&file).expect("written"), now);
        assert_eq!(crate::check_register(&file, &projection(&register)), Ok(()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The order and the row shape of a queue are the core register's: its
    /// committed `[[construct]]`, `[[pending]]` and `[[cause]]` rows are in
    /// [`ranked`] order and are, byte for byte, [`queue_row`]'s.
    #[test]
    fn a_queue_is_ranked_and_written_as_the_core_registers() {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("core/frontier.toml");
        let text = std::fs::read_to_string(&file).expect("the core register");
        let doc: toml::Value = toml::from_str(&text).expect("the core register is TOML");
        let mut rows = 0;
        for (table, key) in [(CONSTRUCT, CONSTRUCT), ("pending", "shape"), (CAUSE, CAUSE)] {
            let committed: Vec<(String, usize)> = doc
                .get(table)
                .and_then(toml::Value::as_array)
                .into_iter()
                .flatten()
                .map(|r| {
                    let n = r["bodies"].as_integer().expect("a count");
                    (
                        r[key].as_str().expect("a name").to_string(),
                        usize::try_from(n).expect("a count"),
                    )
                })
                .collect();
            let counts: BTreeMap<String, usize> = committed.iter().cloned().collect();
            assert_eq!(counts.len(), committed.len(), "{table}: a name twice");
            assert_eq!(ranked(counts), committed, "{table}");
            let written: Vec<String> = committed
                .iter()
                .map(|(name, n)| queue_row(table, &[(key, name)], "bodies", *n))
                .collect();
            assert!(text.contains(&written.join("\n")), "{table}");
            rows += committed.len();
        }
        assert!(rows > 0, "the core register has no queue to compare with");
        // The workspace register's rows are that shape with their cause.
        assert_eq!(
            queue_row(
                CONSTRUCT,
                &[(CONSTRUCT, "a \"loop\""), (CAUSE, "form")],
                UNIT,
                2
            ),
            "[[construct]]\nconstruct = 'a \"loop\"'\ncause = \"form\"\nfunctions = 2\n"
        );
    }

    // D45-6: closure, a measure apart from the lift.

    fn closed_at(configuration: &str) -> EmbeddedAt {
        EmbeddedAt {
            configuration: configuration.into(),
            project: "a".repeat(64),
            body: "b".repeat(64),
        }
    }

    /// A register of a lifted, a residue and an effect row, and its text as
    /// a frontier states it with the residue and the lifted row closed.
    fn closure_fixture() -> (Register, Closure, String) {
        let lifted = row("c::g", Status::Lifted("Behavior::g".into()));
        let open = row("c::h", Status::Residue("form".into(), "a loop".into()));
        let effect = row("c::e", Status::Effect("filesystem".into()));
        let register = Register {
            rows: [lifted.clone(), open.clone(), effect].into_iter().collect(),
        };
        let closure = Closure {
            closed: [
                (
                    open.0.clone(),
                    vec![closed_at("default features"), closed_at("all features")],
                ),
                (lifted.0.clone(), vec![closed_at("default features")]),
            ]
            .into_iter()
            .collect(),
        };
        let text = format!(
            "{}{}",
            register.to_text(),
            closure.text(&register, &BTreeMap::new(), true)
        );
        (register, closure, text)
    }

    #[test]
    fn closure_is_a_measure_apart_and_leaves_every_lift_count_as_it_was_ue_42() {
        let (register, closure, text) = closure_fixture();
        let path = Path::new("frontier.toml");
        // The register read from the text with the measure is the register
        // without it: the same rows, totals, queue and [lift] text.
        let read = Register::read(path, &text).expect("the register reads");
        assert_eq!(read, register);
        assert_eq!(read.totals(), register.totals());
        assert_eq!(
            (read.totals().lifted, read.totals().residue, read.unlifted()),
            (1, 1, 2)
        );
        assert_eq!(read.queue(), register.queue());
        assert!(text.contains(&register.queue_text()), "{text}");
        // The four tables still part the functions.
        let t = read.totals();
        assert_eq!(t.lifted + t.residue + t.foreign + t.effect, t.functions);
        // A closed residue row is still residue, and a closed lifted row
        // still lifted: closure turns no row into another table.
        let doc: toml::Value = toml::from_str(&text).expect("TOML");
        let table = |t: &str| {
            doc.get(t)
                .and_then(toml::Value::as_array)
                .map_or(0, Vec::len)
        };
        assert_eq!(
            (table("lifted"), table("residue"), table("effect")),
            (1, 1, 1)
        );
        assert_eq!(table(EMBEDDED), 2);
        // No [lift] key names the measure.
        let lift = doc
            .get(LIFT)
            .and_then(toml::Value::as_table)
            .expect("[lift]");
        assert!(!lift.contains_key(EMBEDDED) && !lift.contains_key("closed"));
        // The measure reads back as written, its counts beside each table.
        assert_eq!(Closure::read(path, &text, &read), Ok(closure.clone()));
        assert_eq!(
            closure.counts(&register),
            vec![
                ("functions", 3),
                ("closed", 2),
                ("lifted", 1),
                ("residue", 1),
                ("foreign", 0),
                ("effect", 0)
            ]
        );
        // A projection that read no embedding states no measure at all,
        // and a text without one reads as an empty measure.
        assert_eq!(
            Closure::default().text(&register, &BTreeMap::new(), false),
            ""
        );
        assert_eq!(
            Closure::read(path, &register.to_text(), &register),
            Ok(Closure::default())
        );
    }

    /// The admission law of the closure measure (PR #45 f404f27b and
    /// d662bd3c, as the owner authorized it apart from the lift): a κ the
    /// parent states closed, still held and not lifted, stays closed in
    /// every configuration it was closed in, unless exactly that κ's
    /// reopening is authorized; an authorization that authorizes nothing is
    /// refused.
    #[test]
    fn closure_admit_holds_a_closed_kappa_and_reopens_it_only_by_name_ue_42() {
        let (register, was, _) = closure_fixture();
        let h = kappa("c::h", "fn f () {}");
        let g = kappa("c::g", "fn f () {}");
        let keep = |at: &[&str]| {
            let mut c = was.clone();
            c.closed
                .insert(h.clone(), at.iter().map(|a| closed_at(a)).collect());
            c
        };
        let none: &[String] = &[];
        // Unchanged: admitted. Closed in a configuration more: admitted.
        assert!(admit_closure(&register, &was, &register, &was, none).is_empty());
        let wider = keep(&["default features", "all features", "no features"]);
        assert!(admit_closure(&register, &was, &register, &wider, none).is_empty());
        // One configuration dropped: refused, naming the function, the κ and
        // the configuration.
        let narrower = keep(&["default features"]);
        let refused = admit_closure(&register, &was, &register, &narrower, none);
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert!(
            refused[0].starts_with("c::h ")
                && refused[0].contains(&h)
                && refused[0].contains("all features")
                && !refused[0].contains("default features,"),
            "{refused:?}"
        );
        // Reopened in every configuration, or a candidate with no measure:
        // refused for h; g lifted stays admitted whatever its closure.
        let mut reopened = was.clone();
        reopened.closed.remove(&h);
        assert_eq!(
            admit_closure(&register, &was, &register, &reopened, none).len(),
            1
        );
        let refused = admit_closure(&register, &was, &register, &Closure::default(), none);
        assert!(
            refused.len() == 1 && refused[0].starts_with("c::h "),
            "{refused:?}"
        );
        // h lifted in the candidate: admitted, closed or not.
        let mut lifted = register.clone();
        lifted.rows.get_mut(&h).expect("h").status = Status::Lifted("Behavior::h".into());
        assert!(admit_closure(&register, &was, &lifted, &Closure::default(), none).is_empty());
        // h's κ gone (its function changed): a new question, admitted.
        let mut changed = register.clone();
        changed.rows.remove(&h);
        let mut gone = Closure::default();
        gone.closed
            .insert(g.clone(), vec![closed_at("default features")]);
        assert!(admit_closure(&register, &was, &changed, &gone, none).is_empty());
        // The explicit transition: exactly h authorized, admitted.
        assert!(admit_closure(
            &register,
            &was,
            &register,
            &reopened,
            std::slice::from_ref(&h)
        )
        .is_empty());
        // Planted: an authorization of another κ leaves h refused and is
        // itself refused; so is a κ the parent does not state closed, one
        // the candidate does not reopen, and a text that is not a κ.
        let e = kappa("c::e", "fn f () {}");
        let refused = admit_closure(
            &register,
            &was,
            &register,
            &reopened,
            std::slice::from_ref(&e),
        );
        assert_eq!(refused.len(), 2, "{refused:?}");
        assert!(
            refused.iter().any(|r| r.starts_with("c::h ")),
            "{refused:?}"
        );
        assert!(
            refused
                .iter()
                .any(|r| r.contains(&e) && r.contains("not closed")),
            "{refused:?}"
        );
        let refused = admit_closure(&register, &was, &register, &was, std::slice::from_ref(&h));
        assert!(
            refused.len() == 1 && refused[0].contains("does not reopen"),
            "{refused:?}"
        );
        let refused = admit_closure(&register, &was, &register, &was, &["*".to_string()]);
        assert!(
            refused.len() == 1 && refused[0].contains("not a κ"),
            "{refused:?}"
        );
        // A parent without a measure holds nothing.
        assert!(
            admit_closure(&register, &Closure::default(), &register, &reopened, none).is_empty()
        );
    }

    #[test]
    fn closure_negative_controls_are_refused() {
        let (register, _, text) = closure_fixture();
        let path = Path::new("frontier.toml");
        let refused = |t: &str| Closure::read(path, t, &register).is_err();
        let open = kappa("c::h", "fn f () {}");
        // Identity: a κ no function row holds.
        assert!(refused(&text.replacen(
            &format!("kappa = \"{open}\"\nfunction = \"c::h\"\nconfigurations"),
            &format!(
                "kappa = \"{}\"\nfunction = \"c::h\"\nconfigurations",
                "f".repeat(64)
            ),
            1
        )));
        // Consistency: a κ named for another function.
        assert!(refused(&text.replacen(
            &format!("kappa = \"{open}\"\nfunction = \"c::h\"\nconfigurations"),
            &format!("kappa = \"{open}\"\nfunction = \"c::x\"\nconfigurations"),
            1
        )));
        // One row per κ.
        let dup = text.clone()
            + &format!(
                "\n[[{EMBEDDED}]]\nkappa = \"{open}\"\nfunction = \"c::h\"\n{}",
                embedded_fields(&[closed_at("no features")])
            );
        assert!(refused(&dup));
        // The counts are the rows', a stated zero included.
        assert!(refused(&text.replacen("closed = 2\n", "closed = 3\n", 1)));
        assert!(refused(&text.replacen(
            "\nresidue = 1\nforeign = 0\neffect = 0\n\n[[embedded]]",
            "\nresidue = 0\nforeign = 0\neffect = 0\n\n[[embedded]]",
            1
        )));
        let none = format!(
            "{}\n[{CLOSURE}]\nfunctions = 3\nclosed = 1\nlifted = 0\nresidue = 1\nforeign = 0\neffect = 0\n",
            register.to_text()
        );
        assert!(refused(&none));
        let zero = none.replace(
            "closed = 1\nlifted = 0\nresidue = 1",
            "closed = 0\nlifted = 0\nresidue = 0",
        );
        assert_eq!(
            Closure::read(path, &zero, &register),
            Ok(Closure::default())
        );
        // Rows without the counts.
        let start = text.find(&format!("[{CLOSURE}]")).expect("[closure]");
        let end = text[start..].find("\n\n").expect("end") + start;
        assert!(refused(&format!("{}{}", &text[..start], &text[end..])));
        // Uneven lists and a digest that is not a SHA-256.
        assert!(refused(&text.replacen(
            "configurations = [\"default features\", \"all features\"]",
            "configurations = [\"default features\"]",
            1
        )));
        assert!(refused(&text.replacen(&"b".repeat(64), "not a digest", 1)));
        assert!(refused(&text.replacen(
            "configurations = [\"default features\"]\n",
            "configurations = []\n",
            1
        )));
    }
}
