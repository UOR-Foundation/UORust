//! Same-compilation identities of actual compiler MIR dependencies (SB-63).
//!
//! A compiler-generated implementation (a derive's `Clone::clone`, say) has
//! no source definition of its own: the `.mir` dump names its impl only by
//! a span. The graph dump of the same compilation labels each body with its
//! compiler-qualified identity (`<Value as std::clone::Clone>::clone`). The
//! catalogue written beside the dumps binds each such identity to the exact
//! bytes of the one body it names, to the workspace's sources, to the dump
//! configuration and to the pinned compiler; a projection reads it only when
//! every binding still holds, and an identity two bodies share is dropped.
//!
//! Ported from PR #11 commits 6239ba7b and b42472da (Alexander Flom,
//! 2026-11-19), source ID UE-85.
use crate::error::io;
use crate::UorustError;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

/// The catalogue's file, inside the dump directory.
pub(crate) const CATALOGUE: &str = "compiler-definitions.toml";

/// The catalogue's schema.
const SPEC: &str = "uorust/compiler-definitions/1";

/// One compiler body's identity: its dump file (relative to the dumps), the
/// digest of that file's bytes, its compiler-qualified identity, and whether
/// its interface is open (generic).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Definition {
    pub(crate) mir: String,
    pub(crate) body_sha256: String,
    pub(crate) identity: String,
    pub(crate) parametric: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalogue {
    spec: String,
    toolchain: String,
    source_sha256: String,
    configuration_sha256: String,
    definition: Vec<Definition>,
}

fn bad(message: &str) -> UorustError {
    UorustError::Tool(format!("compiler definitions: {message}"))
}

/// The compiler-qualified identity a graph dump labels its body with, and
/// whether it is parametric; `None` for an unqualified label.
fn graph_identity(text: &str) -> Option<(String, bool)> {
    let header = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("label=<fn "))?;
    let header = header.split("<br ").next()?;
    let header = header
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    let mut depth = 0usize;
    let mut prior = ' ';
    for (at, ch) in header.char_indices() {
        match ch {
            '<' => depth += 1,
            '>' if prior != '-' => depth = depth.checked_sub(1)?,
            '(' if depth == 0 => {
                let identity = header[..at].trim().to_string();
                if !super::identity::qualified(&identity) {
                    return None;
                }
                let (_, owner, reference) = super::identity::parts(&identity)?;
                let parametric =
                    text.contains("/#") || owner.contains('<') || reference.contains('<');
                return Some((identity, parametric));
            }
            _ => {}
        }
        prior = ch;
    }
    None
}

/// The crate a dump target directory (`lib-name`, `bin-name`) is of.
fn target_crate(target: &str) -> Result<String, UorustError> {
    target
        .strip_prefix("lib-")
        .or_else(|| target.strip_prefix("bin-"))
        .filter(|s| !s.is_empty())
        .map(|s| s.replace('-', "_"))
        .ok_or_else(|| bad("unrecognized MIR target"))
}

/// The key of the one impl body of `text` the identity names. A graph label
/// can name the parent of a constant: only an actual MIR definition of the
/// method supplies its identity.
fn definition_key(krate: &str, identity: &str, text: &str) -> Option<crate::embedding::Key> {
    let name = super::identity::parts(identity)?.0;
    let mut bodies = super::parse::bodies(text)
        .into_iter()
        .filter_map(|body| crate::embedding::body_key(krate, &body.path))
        .filter(|key| key.name == name && key.impl_at.is_some());
    let key = bodies.next()?;
    bodies.next().is_none().then_some(key)
}

/// Add to `records` the qualified identities the graph dumps under `target`
/// (one dump target directory under `dumps`) give its impl bodies.
pub(crate) fn collect(
    target: &Path,
    dumps: &Path,
    records: &mut Vec<Definition>,
) -> Result<(), UorustError> {
    let krate = target_crate(
        target
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| bad("missing MIR target"))?,
    )?;
    let mut files: Vec<_> = std::fs::read_dir(target)
        .map_err(|e| io(target, e))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    files.sort();
    for file in files {
        let Some(name) = file
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(|s| s.strip_suffix(".ElaborateBoxDerefs.before.dot"))
        else {
            continue;
        };
        let text = std::fs::read_to_string(&file).map_err(|e| io(&file, e))?;
        let Some((identity, parametric)) = graph_identity(&text) else {
            continue;
        };
        let mir = target.join(format!("{name}{}", super::DUMPED));
        let Ok(bytes) = std::fs::read(&mir) else {
            continue;
        };
        if definition_key(&krate, &identity, &String::from_utf8_lossy(&bytes)).is_none() {
            continue;
        }
        let relative = mir
            .strip_prefix(dumps)
            .map_err(|_| bad("MIR outside its capture root"))?;
        records.push(Definition {
            mir: relative.to_string_lossy().into_owned(),
            body_sha256: crate::project::sha(&bytes),
            identity,
            parametric,
        });
    }
    Ok(())
}

/// Write the catalogue of `definitions` under `dumps`, bound to the sources
/// of the workspace at `root`, the recorded dump configuration and the
/// pinned compiler.
pub(crate) fn write(
    root: &Path,
    dumps: &Path,
    definitions: Vec<Definition>,
) -> Result<(), UorustError> {
    let configuration = dumps.join(crate::shard::CONFIGURATION);
    let configuration = std::fs::read(&configuration).map_err(|e| io(&configuration, e))?;
    let catalogue = Catalogue {
        spec: SPEC.into(),
        toolchain: super::spec::TOOLCHAIN.into(),
        source_sha256: crate::shard::source_digest(root)?,
        configuration_sha256: crate::project::sha(&configuration),
        definition: definitions,
    };
    let file = dumps.join(CATALOGUE);
    let text = toml::to_string(&catalogue).map_err(|e| bad(&e.to_string()))?;
    std::fs::write(&file, text).map_err(|e| io(&file, e))
}

/// The catalogue under `dumps` by each identity's body key; empty without
/// one. A catalogue whose source, configuration or compiler binding, or any
/// body's bytes, no longer hold is refused; a key two identities share is
/// dropped.
pub(crate) fn load(
    root: &Path,
    dumps: &Path,
) -> Result<BTreeMap<crate::embedding::Key, Definition>, UorustError> {
    let file = dumps.join(CATALOGUE);
    if !file.exists() {
        return Ok(BTreeMap::new());
    }
    let text = std::fs::read_to_string(&file).map_err(|e| io(&file, e))?;
    let catalogue: Catalogue = toml::from_str(&text).map_err(|e| bad(&e.to_string()))?;
    let config = dumps.join(crate::shard::CONFIGURATION);
    let bytes = std::fs::read(&config).map_err(|e| io(&config, e))?;
    if catalogue.spec != SPEC
        || catalogue.toolchain != super::spec::TOOLCHAIN
        || catalogue.source_sha256 != crate::shard::source_digest(root)?
        || catalogue.configuration_sha256 != crate::project::sha(&bytes)
    {
        return Err(bad(
            "source, configuration or pinned compiler binding mismatch",
        ));
    }
    let mut result = BTreeMap::new();
    let mut ambiguous = BTreeSet::new();
    for record in catalogue.definition {
        let path = Path::new(&record.mir);
        if path
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Err(bad("non-relative MIR identity"));
        }
        let target = path
            .components()
            .next()
            .and_then(|c| c.as_os_str().to_str())
            .ok_or_else(|| bad("missing target"))?;
        let krate = target_crate(target)?;
        let path = dumps.join(path);
        let bytes = std::fs::read(&path).map_err(|e| io(&path, e))?;
        if crate::project::sha(&bytes) != record.body_sha256 {
            return Err(bad("MIR body binding mismatch"));
        }
        let key = definition_key(&krate, &record.identity, &String::from_utf8_lossy(&bytes))
            .ok_or_else(|| {
                bad(&format!(
                    "identity does not name one compiler body: {}",
                    record.mir
                ))
            })?;
        if result.insert(key.clone(), record).is_some() {
            ambiguous.insert(key);
        }
    }
    for key in ambiguous {
        result.remove(&key);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SB-63 (source UE-85 of PR #11, Alexander Flom, 6239ba7b): a graph
    /// label gives the qualified identity and whether it is open; an
    /// unqualified label gives none.
    #[test]
    fn graph_definitions_preserve_qualified_identity_and_open_parameters_sb_63() {
        let closed = "label=<fn &lt;nested::Value as std::clone::Clone&gt;::clone(_1: &amp;'{erased} nested::Value) -&gt; nested::Value<br align=\"left\"/>";
        assert_eq!(
            graph_identity(closed),
            Some(("<nested::Value as std::clone::Clone>::clone".into(), false))
        );
        let generic = "label=<fn &lt;Boxed&lt;U&gt; as std::clone::Clone&gt;::clone(_1: &amp;Boxed&lt;U/#0&gt;) -&gt; Boxed&lt;U/#0&gt;<br />";
        assert!(graph_identity(generic).unwrap().1);
        assert!(graph_identity("label=<fn clone(_1: bool) -&gt; bool<br />").is_none());
    }

    /// SB-63: the catalogue is refused once a body's bytes, the sources or
    /// the dump configuration change, or a path leaves the dumps; an
    /// identity listed twice is dropped.
    #[test]
    fn definition_catalogue_rejects_changed_body_source_configuration_and_paths_sb_63() {
        let root =
            std::env::temp_dir().join(format!("uorust-definition-bindings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dumps = root.join("dumps");
        std::fs::create_dir_all(dumps.join("lib-neutral")).unwrap();
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname=\"neutral\"\nversion=\"0.1.0\"\n",
        )
        .unwrap();
        let source = root.join("src/lib.rs");
        let original = "#[derive(Default)]\npub struct Mark {pub flag:bool}\n";
        std::fs::write(&source, original).unwrap();
        let config = dumps.join(crate::shard::CONFIGURATION);
        std::fs::write(&config, "target=\"x86_64-unknown-linux-gnu\"\n").unwrap();
        let body = "fn <impl at src/lib.rs:1:10: 1:17>::default() -> Mark {\n    let mut _0: Mark;\n    bb0: {\n        _0 = Mark { flag: const false };\n        return;\n    }\n}\n";
        let mir = format!("lib-neutral/derived{}", super::super::DUMPED);
        std::fs::write(dumps.join(&mir), body).unwrap();
        let record = Definition {
            mir: mir.clone(),
            body_sha256: crate::project::sha(body.as_bytes()),
            identity: "<Mark as std::default::Default>::default".into(),
            parametric: false,
        };
        write(&root, &dumps, vec![record.clone()]).unwrap();
        assert_eq!(load(&root, &dumps).unwrap().len(), 1);
        std::fs::write(dumps.join(&mir), body.replace("false", "true")).unwrap();
        assert!(load(&root, &dumps)
            .unwrap_err()
            .to_string()
            .contains("body binding mismatch"));
        std::fs::write(dumps.join(&mir), body).unwrap();
        std::fs::write(&source, "pub struct Mark;\n").unwrap();
        assert!(load(&root, &dumps)
            .unwrap_err()
            .to_string()
            .contains("binding mismatch"));
        std::fs::write(&source, original).unwrap();
        std::fs::write(&config, "target=\"wasm32-unknown-unknown\"\n").unwrap();
        assert!(load(&root, &dumps)
            .unwrap_err()
            .to_string()
            .contains("binding mismatch"));
        write(&root, &dumps, vec![record.clone(), record.clone()]).unwrap();
        assert!(load(&root, &dumps).unwrap().is_empty());
        let mut escaped = record;
        escaped.mir = "../outside.mir".into();
        write(&root, &dumps, vec![escaped]).unwrap();
        assert!(load(&root, &dumps)
            .unwrap_err()
            .to_string()
            .contains("non-relative"));
        std::fs::remove_dir_all(root).unwrap();
    }

    /// SB-63 (source b42472da): compiled by the pinned compiler with the
    /// dump flags, a derive's methods are catalogued by their graph labels,
    /// and a promoted constant whose label names its parent method is not
    /// promoted to a method definition.
    #[test]
    fn graph_parent_labels_cannot_promote_constants_to_methods_sb_63() {
        let root =
            std::env::temp_dir().join(format!("uorust-definition-kinds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let target = root.join("lib-neutral");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(
            root.join("lib.rs"),
            "#[derive(Debug,Default)] pub struct Mark {pub a:bool,pub b:bool,pub c:bool,pub d:bool,pub e:bool,pub f:bool}\n",
        )
        .unwrap();
        let output = std::process::Command::new("rustc")
            .args([
                "lib.rs",
                "--crate-type=lib",
                "--crate-name=neutral",
                "--edition=2021",
            ])
            .args(super::super::FLAGS)
            .arg(format!("-Zdump-mir-dir={}", target.display()))
            .env("RUSTC_BOOTSTRAP", "1")
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            std::fs::read_dir(&target)
                .unwrap()
                .flatten()
                .any(|e| e.file_name().to_string_lossy().contains("promoted")),
            "compiler fixture must contain an actual promoted body"
        );
        let mut records = Vec::new();
        collect(&target, &root, &mut records).unwrap();
        let mut identities: Vec<_> = records.iter().map(|r| r.identity.as_str()).collect();
        identities.sort_unstable();
        assert_eq!(
            identities,
            [
                "<Mark as std::default::Default>::default",
                "<Mark as std::fmt::Debug>::fmt"
            ],
            "parent graph labels imported constants as method definitions"
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
