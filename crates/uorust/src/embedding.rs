//! The join of a projection's function rows to the bodies `uorust embed
//! --workspace` recorded (`--embedding DIR`).
//!
//! Each record ([`crate::shard::RECORD`]) of one module project in one
//! configuration lists its bodies by the path the dump prints
//! ([`crate::embed::BodyFact`]): `inner::run`, `a::<impl at src/a.rs:3:1:
//! 3:9>::f`. A path the dump prints names the item the compiler resolved:
//! its module path, inline modules included, the impl by the place of its
//! header, and the item's own name. A function of the surface reader is
//! keyed the same way from its own facts (its file's module, the inline
//! modules around it, the line of its impl's header in its package), so a
//! row is joined to the body of the one item Rust means by it, never by the
//! surface path, which names a trait's method in two impls of one type, or
//! an inline module's function beside its file module's of one name, alike.
//!
//! A function is embedded-closed (the closure measure,
//! [`crate::register::Closure`]) when, in every configuration the directory
//! holds a record of for its crate, the one body of its key is embedded
//! with its reach closed, or the configuration's records cover every module
//! of the crate and none holds the key (its dump does not compile the
//! function), and at least one configuration holds it. A configuration
//! whose records do not cover every module and lack the key leaves it
//! unmeasured: whether that dump compiles the function is not read. Two
//! bodies of one key in one configuration, or two functions of one surface
//! path, leave it unmeasured too. Closure is a measure apart from the lift
//! (owner decision D45-6): it never changes a row's table, the lift's
//! totals or its queue, and it is neither a lift nor a proof. None of this
//! is translation.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::register::EmbeddedAt;
use crate::shard::{Configuration, RECORD};
use crate::UorustError;

/// The item a body is of, as the dump prints its path: the crate, the
/// module path (a trait's name too, for a trait's provided method), the
/// impl by its package-relative file and its header's first line, and the
/// item's name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Key {
    pub(crate) krate: String,
    pub(crate) module: Vec<String>,
    pub(crate) impl_at: Option<(String, usize)>,
    pub(crate) name: String,
}

/// One body of a record: its key, the digest of its term, and whether it
/// is evaluable with its reach closed.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Body {
    key: Key,
    embedded: String,
    closed: bool,
}

/// One record: its configuration, its project's digest, the modules it
/// embedded (empty: every module), every module of the crate, its bodies.
#[derive(Clone, Debug)]
struct Recorded {
    krate: String,
    configuration: String,
    project: String,
    modules: Vec<String>,
    crate_modules: Vec<String>,
    bodies: Vec<Body>,
}

/// The segments of a path the dump prints, split at each `::` outside an
/// angle bracket (`<impl at src/a.rs:1:1: 1:9>` holds none).
fn segments(path: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = 0;
    let bytes = path.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'<' => depth += 1,
            b'>' => depth = depth.saturating_sub(1),
            b':' if depth == 0 && bytes.get(i + 1) == Some(&b':') => {
                out.push(path[start..i].to_string());
                i += 2;
                start = i;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    out.push(path[start..].to_string());
    out
}

/// The key of a body of `krate` whose dump prints `path`; `None` for a
/// path of a form no function of the surface has (a closure, a promoted
/// or anonymous constant, a path past an impl's item).
pub(crate) fn body_key(krate: &str, path: &str) -> Option<Key> {
    if !crate::embed::has_row(path) {
        return None;
    }
    let mut parts = segments(path);
    let name = parts.pop()?;
    let mut module = Vec::new();
    let mut impl_at = None;
    for p in parts {
        match p
            .strip_prefix("<impl at ")
            .and_then(|r| r.strip_suffix('>'))
        {
            Some(span) => {
                if impl_at.is_some() {
                    return None;
                }
                // `src/a.rs:3:1: 3:9`: the file and the first line.
                let (file, rest) = span.split_once(':')?;
                let line = rest.split(':').next()?.parse().ok()?;
                impl_at = Some((file.to_string(), line));
            }
            None if impl_at.is_some() || p.starts_with('<') || p.contains('{') => return None,
            None => module.push(p),
        }
    }
    Some(Key {
        krate: krate.to_string(),
        module,
        impl_at,
        name,
    })
}

/// The label of the configuration a record states: its features, whether
/// the default ones are on, and its target.
fn label(doc: &toml::Table) -> String {
    let features: Vec<String> = doc
        .get("features")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|f| f.as_str().map(str::to_string))
        .collect();
    Configuration {
        features,
        no_default_features: doc
            .get("default_features")
            .and_then(toml::Value::as_bool)
            .is_some_and(|d| !d),
        all_features: doc
            .get("all_features")
            .and_then(toml::Value::as_bool)
            .unwrap_or(false),
        target: doc
            .get("target")
            .and_then(toml::Value::as_str)
            .filter(|t| !t.is_empty())
            .map(str::to_string),
    }
    .label()
}

/// Every record under `dir`, at any depth.
fn read(dir: &Path) -> Result<Vec<Recorded>, UorustError> {
    let mut files = Vec::new();
    let mut next = vec![dir.to_path_buf()];
    while let Some(d) = next.pop() {
        for entry in std::fs::read_dir(&d).map_err(|e| crate::error::io(&d, e))? {
            let path = entry.map_err(|e| crate::error::io(&d, e))?.path();
            if path.is_dir() {
                next.push(path);
            } else if path.file_name().and_then(|n| n.to_str()) == Some(RECORD) {
                files.push(path);
            }
        }
    }
    files.sort();
    let mut out = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).map_err(|e| crate::error::io(&file, e))?;
        let bad = |reason: String| UorustError::Malformed {
            path: file.clone(),
            reason,
        };
        let doc: toml::Table = text.parse().map_err(|e| bad(format!("{e}")))?;
        let text_of = |key: &str| {
            doc.get(key)
                .and_then(toml::Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| bad(format!("a record without {key}")))
        };
        let list = |key: &str| -> Vec<String> {
            doc.get(key)
                .and_then(toml::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        };
        let krate = text_of("crate")?;
        let mut bodies = Vec::new();
        for b in doc
            .get("body")
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
        {
            let field = |key: &str| {
                b.get(key)
                    .and_then(toml::Value::as_str)
                    .map(str::to_string)
                    .ok_or_else(|| bad(format!("a body without {key}: {b}")))
            };
            let blocked = b
                .get("blocked")
                .and_then(toml::Value::as_array)
                .is_some_and(|l| !l.is_empty());
            let Some(key) = body_key(&krate, &field("path")?) else {
                continue;
            };
            bodies.push(Body {
                key,
                embedded: field("embedded")?,
                closed: field("reach")? == "closed" && !blocked,
            });
        }
        out.push(Recorded {
            configuration: label(&doc),
            project: text_of("project")?,
            modules: list("modules"),
            crate_modules: list("crate_modules"),
            krate,
            bodies,
        });
    }
    Ok(out)
}

/// The rows of `keys` (each function's path and the key of the item it
/// is) that the records under `dir` show embedded-closed, with where:
/// one [`EmbeddedAt`] per configuration that holds the body.
pub(crate) fn closed(
    dir: &Path,
    keys: &BTreeMap<String, Key>,
) -> Result<BTreeMap<String, Vec<EmbeddedAt>>, UorustError> {
    let records = read(dir)?;
    // By crate and configuration: the records.
    let mut by: BTreeMap<(&str, &str), Vec<&Recorded>> = BTreeMap::new();
    for r in &records {
        by.entry((&r.krate, &r.configuration)).or_default().push(r);
    }
    let mut out = BTreeMap::new();
    'rows: for (path, key) in keys {
        let mut at = Vec::new();
        for ((krate, configuration), records) in &by {
            if *krate != key.krate {
                continue;
            }
            let found: Vec<(&Recorded, &Body)> = records
                .iter()
                .flat_map(|r| r.bodies.iter().map(move |b| (*r, b)))
                .filter(|(_, b)| &b.key == key)
                .collect();
            match found.as_slice() {
                [(r, b)] if b.closed => at.push(EmbeddedAt {
                    configuration: (*configuration).to_string(),
                    project: r.project.clone(),
                    body: b.embedded.clone(),
                }),
                [] if covers(records) => {}
                _ => continue 'rows,
            }
        }
        if !at.is_empty() {
            out.insert(path.clone(), at);
        }
    }
    Ok(out)
}

/// Whether one configuration's records embed every module of the crate,
/// so that a body none of them holds is one its dump does not compile.
fn covers(records: &[&Recorded]) -> bool {
    let every: BTreeSet<&String> = records.iter().flat_map(|r| &r.crate_modules).collect();
    if every.is_empty() {
        return false;
    }
    if records.iter().any(|r| r.modules.is_empty()) {
        return true;
    }
    let held: BTreeSet<&String> = records.iter().flat_map(|r| &r.modules).collect();
    every.is_subset(&held)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::register::{Closure, Register};

    #[test]
    fn lift_a_body_is_keyed_by_the_item_its_dump_path_names() {
        let k = |p: &str| body_key("m", p);
        assert_eq!(
            k("a::<impl at src/a.rs:3:1: 3:9>::f"),
            Some(Key {
                krate: "m".into(),
                module: vec!["a".into()],
                impl_at: Some(("src/a.rs".into(), 3)),
                name: "f".into(),
            })
        );
        assert_eq!(
            k("inner::run").map(|k| (k.module, k.impl_at, k.name)),
            Some((vec!["inner".to_string()], None, "run".to_string()))
        );
        assert_eq!(k("f::{closure#0}"), None);
        assert_eq!(k("<impl at src/a.rs:3:1: 3:9>::f::g"), None);
    }

    /// A one-crate workspace whose three functions the surface leaves
    /// residue: two generic impls' methods of one name, and a generic
    /// function of an inline module.
    const LIFT_SOURCE: &str = "pub struct Wrap<T>(pub T);\n\
        impl<T: Copy> Wrap<T> { pub fn get(&self) -> T { self.0 } }\n\
        pub struct Pair<T>(pub T, pub T);\n\
        impl<T: Copy> Pair<T> { pub fn get(&self) -> T { self.1 } }\n\
        pub mod inner {\n    pub fn first<T: Copy>(x: T, _y: T) -> T { x }\n}\n";

    /// A record of the crate `probe` in `configuration`, embedding
    /// `modules` (every one when empty), with these bodies (path, reach).
    fn lift_write_record(
        dir: &Path,
        configuration: &str,
        modules: &[&str],
        bodies: &[(&str, &str)],
    ) {
        let quote = |s: &str| toml::Value::String(s.to_string()).to_string();
        let mut text = format!(
            "crate = \"probe\"\nmodules = [{}]\ncrate_modules = [\"crate\", \"inner\"]\n{configuration}\
             target = \"\"\nproject = \"{}\"\n",
            modules.iter().map(|m| quote(m)).collect::<Vec<_>>().join(", "),
            "c".repeat(64)
        );
        for (path, reach) in bodies {
            text.push_str(&format!(
                "\n[[body]]\npath = {}\nkappa = \"k\"\nembedded = \"{}\"\nblocked = []\nreach = {}\nunlinked = []\n",
                quote(path),
                "e".repeat(64),
                quote(reach)
            ));
        }
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join(RECORD), text).unwrap();
    }

    /// The register of the workspace projected with the records under
    /// `records`, and the closure measure its frontier states of it.
    fn lift_projected(work: &Path, records: &Path) -> (Register, Closure) {
        let ws = work.join("ws");
        std::fs::create_dir_all(ws.join("src")).unwrap();
        std::fs::write(
            ws.join("Cargo.toml"),
            "[package]\nname = \"probe\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
        )
        .unwrap();
        std::fs::write(ws.join("src/lib.rs"), LIFT_SOURCE).unwrap();
        let options = crate::Options {
            name: "probe".into(),
            last_modified: "2026-11-15T00:00:00Z".into(),
            advisories: None,
            mir: None,
            limits: None,
            embedding: Some(records.to_path_buf()),
        };
        let files = crate::project_workspace(&ws, &options).expect("a projection");
        let register = crate::lift_register(&files).expect("a register");
        let frontier = files
            .iter()
            .find(|(p, _)| p.as_str() == "frontier.toml")
            .map(|(_, b)| String::from_utf8_lossy(b).into_owned())
            .expect("a frontier");
        let closure = Closure::read(Path::new("frontier.toml"), &frontier, &register)
            .expect("the closure measure reads against its register");
        (register, closure)
    }

    #[test]
    fn lift_a_row_is_embedded_closed_by_the_body_of_the_item_it_is() {
        use crate::register::Status;
        let work = std::env::temp_dir().join(format!("uorust-embedding-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&work);
        let records = work.join("records");
        let default = "features = []\ndefault_features = true\nall_features = false\n";
        let all = "features = []\ndefault_features = true\nall_features = true\n";
        // Default features: the whole crate; `Pair`'s method is open.
        lift_write_record(
            &records.join("default"),
            default,
            &[],
            &[
                ("<impl at src/lib.rs:2:1: 2:22>::get", "closed"),
                (
                    "<impl at src/lib.rs:4:1: 4:22>::get",
                    "open: is generic itself (at x)",
                ),
                ("inner::first", "closed"),
            ],
        );
        // All features, one module a project: the crate's module holds
        // both methods, and the inline module's project holds no body of
        // `first` (its dump does not compile it there).
        lift_write_record(
            &records.join("all/crate"),
            all,
            &["crate"],
            &[
                ("<impl at src/lib.rs:2:1: 2:22>::get", "closed"),
                ("<impl at src/lib.rs:4:1: 4:22>::get", "closed"),
            ],
        );
        lift_write_record(&records.join("all/inner"), all, &["inner"], &[]);
        let (register, closure) = lift_projected(&work, &records);
        let row = |f: &str| {
            register
                .rows
                .iter()
                .find(|(_, r)| r.function == f)
                .map(|(k, r)| (k.clone(), r.status.clone()))
                .expect(f)
        };
        // Each impl's method is joined to its own impl's body: `Wrap`'s is
        // closed in both configurations, `Pair`'s is open in one.
        let (wrap, wrap_status) = row("probe::Wrap<T>::get");
        let at = closure.closed.get(&wrap).expect("Wrap's get is closed");
        let configurations: Vec<&str> = at.iter().map(|a| a.configuration.as_str()).collect();
        assert_eq!(configurations, ["all features", "default features"]);
        assert!(at
            .iter()
            .all(|a| a.project == "c".repeat(64) && a.body == "e".repeat(64)));
        // Closed, it keeps the table the lift gave it: residue, never lifted.
        assert!(matches!(wrap_status, Status::Residue(..)));
        // Negative control: a body open in one configuration is not closed.
        let (pair, pair_status) = row("probe::Pair<T>::get");
        assert!(!closure.closed.contains_key(&pair));
        assert!(matches!(pair_status, Status::Residue(..)));
        // The inline module's function by its module: closed where its
        // dump compiles it, and absent where every module is embedded.
        let (first, _) = row("probe::inner::first");
        assert_eq!(closure.closed.get(&first).map(Vec::len), Some(1));
        assert_eq!(closure.closed.len(), 2);
        // The lift's counts are those of the projection without records.
        std::fs::create_dir_all(work.join("no-records")).unwrap();
        let (bare, none) = lift_projected(&work, &work.join("no-records"));
        assert_eq!(none, Closure::default());
        assert_eq!(register.totals(), bare.totals());
        assert_eq!(register.queue(), bare.queue());
        // Negative control: where a configuration's records do not cover
        // its module, whether that dump compiles it is not read, so it is
        // not closed.
        std::fs::remove_dir_all(records.join("all/inner")).unwrap();
        let (_, closure) = lift_projected(&work, &records);
        assert!(!closure.closed.contains_key(&first));
        std::fs::remove_dir_all(&work).unwrap();
    }
}
