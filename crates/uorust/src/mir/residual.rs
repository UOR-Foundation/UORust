//! Content-bound pairs of a body's primary MIR (`ElaborateBoxDerefs`, the
//! form the translator reads) and its runtime-optimized MIR from the same
//! compiler invocation (SC-05; source UE-124 of PR #11, Alexander Flom,
//! 4c0964e0). A function whose primary body leaves a lowering residue may
//! be translated again from its paired runtime body, which must carry the
//! same path and the same argument and result interface; the translation
//! then meets the same dependency checks and SDK proof requirements.
//! A function whose own body translates but calls a native function that
//! did not may take its paired body where that body's native calls close
//! (SC-06; source UE-125, d848395e).
use super::{parse, IrBody, UorustError, DUMPED};
use crate::error::io;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The suffix of a body's runtime-optimized dump.
const RUNTIME: &str = ".runtime-optimized.after.mir";
/// The directory of a target's dumps that holds the pairs: each runtime
/// body under its own SHA-256 and `pairs.json`, primary digest to runtime
/// digest.
pub(crate) const DIRECTORY: &str = "residue-mir";
/// Primary dump digest to runtime dump digest.
pub(super) type Pairs = BTreeMap<String, String>;

/// The item stem of a dump file named `<stem>.<a>-<b>-<c><suffix>`. The
/// compiler numbers each pass on its own; only the complete item stem
/// before that number names the item within one crate target.
fn item<'a>(file: &'a str, suffix: &str) -> Option<&'a str> {
    let (stem, number) = file.strip_suffix(suffix)?.rsplit_once('.')?;
    (number.split('-').count() == 3
        && number
            .split('-')
            .all(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())))
    .then_some(stem)
}

/// Pair each primary dump in `target` with the runtime dump of the same
/// item stem (an item with two runtime dumps has none), store each runtime
/// body by its digest and write the index.
pub(super) fn collect(target: &Path) -> Result<(), UorustError> {
    let dir = target.join(DIRECTORY);
    let mut phases = BTreeMap::new();
    let mut early = Vec::new();
    for entry in std::fs::read_dir(target).map_err(|e| io(target, e))? {
        let path = entry.map_err(|e| io(target, e))?.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if let Some(stem) = item(name, RUNTIME) {
            phases
                .entry(stem.to_owned())
                .and_modify(|slot| *slot = None)
                .or_insert(Some(path));
        } else if let Some(stem) = item(name, DUMPED) {
            early.push((stem.to_owned(), path));
        }
    }
    std::fs::create_dir_all(&dir).map_err(|e| io(&dir, e))?;
    let mut index = Pairs::new();
    // Identical primary bytes paired with different runtime bodies bind
    // none of them.
    let mut ambiguous = BTreeSet::new();
    for (stem, path) in early {
        let Some(Some(runtime)) = phases.get(&stem) else {
            continue;
        };
        let primary = std::fs::read(&path).map_err(|e| io(&path, e))?;
        let secondary = std::fs::read(runtime).map_err(|e| io(runtime, e))?;
        let digest = crate::project::sha(&secondary);
        let destination = dir.join(&digest);
        std::fs::write(&destination, secondary).map_err(|e| io(&destination, e))?;
        let key = crate::project::sha(&primary);
        if index.get(&key).is_some_and(|previous| previous != &digest) {
            ambiguous.insert(key.clone());
        }
        index.insert(key, digest);
    }
    index.retain(|key, _| !ambiguous.contains(key));
    let file = dir.join("pairs.json");
    std::fs::write(
        &file,
        serde_json::to_vec(&index).expect("a map of strings serializes"),
    )
    .map_err(|e| io(&file, e))
}

/// The pair index of `target`; empty where none was written.
pub(super) fn index(target: &Path) -> Result<Pairs, UorustError> {
    let path = target.join(DIRECTORY).join("pairs.json");
    match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| UorustError::Malformed {
            path,
            reason: e.to_string(),
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Pairs::new()),
        Err(e) => Err(io(&path, e)),
    }
}

/// The runtime body paired with the primary dump `text` whose body is
/// `primary`: `None` where the index has no pair, the dump is not a
/// function's, the runtime body does not parse into one body, or its
/// argument and result interface differs; an error where the stored body
/// is not the bytes its digest names or names another function.
pub(super) fn read(
    target: &Path,
    index: &Pairs,
    text: &str,
    primary: &IrBody,
) -> Result<Option<IrBody>, UorustError> {
    let Some(digest) = index.get(&crate::project::sha(text.as_bytes())) else {
        return Ok(None);
    };
    let dir = target.join(DIRECTORY);
    if digest.len() != 64 || !digest.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(UorustError::Malformed {
            path: dir,
            reason: "invalid compiler pass digest".into(),
        });
    }
    let path = dir.join(digest);
    let bytes = std::fs::read_to_string(&path).map_err(|e| io(&path, e))?;
    let bad = || UorustError::Malformed {
        path: path.clone(),
        reason: "runtime MIR differs from its bound compiler body or interface".into(),
    };
    if crate::project::sha(bytes.as_bytes()) != *digest {
        return Err(bad());
    }
    // Only functions are alternative providers. The primary capture still
    // owns constants, closure capture environments and compiler identities.
    if !text.lines().any(|s| s.starts_with("fn ")) || super::closure_type(primary).is_some() {
        return Ok(None);
    }
    let header = format!("// MIR for `{}`", primary.path);
    if text.lines().next() != Some(format!("{header} before ElaborateBoxDerefs").as_str()) {
        return Ok(None);
    }
    if bytes.lines().next() != Some(format!("{header} after runtime-optimized").as_str()) {
        return Err(bad());
    }
    let mut parsed = parse::bodies(&bytes).into_iter();
    let Some(body) = parsed.next() else {
        // Optimized control flow the reader does not take leaves the
        // primary residue open.
        return Ok(None);
    };
    if parsed.next().is_some() || body.path != primary.path {
        return Err(bad());
    }
    // A later phase can specialize the printed interface; such a body
    // cannot discharge this primary interface.
    Ok((body.arity == primary.arity
        && primary.locals.get(..=primary.arity).is_some()
        && primary.locals.get(..=primary.arity) == body.locals.get(..=body.arity))
    .then_some(body))
}

/// The providers that close over the native functions `native`: `graph`
/// gives each function's alternative providers in order of preference,
/// each as the functions it calls. A provider is viable where every native
/// function it calls is itself provided; a function none of whose
/// providers is viable is removed, transitively, and each remaining
/// function takes its first viable provider. Recursive components survive
/// unless an unavailable native function reaches them.
pub(crate) fn closed_providers<'a>(
    native: &BTreeSet<&'a str>,
    graph: &BTreeMap<&'a str, Vec<Vec<&'a str>>>,
) -> BTreeMap<&'a str, usize> {
    let mut feasible: BTreeSet<_> = graph.keys().copied().collect();
    loop {
        let selected: BTreeMap<_, _> = graph
            .iter()
            .filter_map(|(&node, providers)| {
                let provider = providers.iter().position(|calls| {
                    calls
                        .iter()
                        .all(|c| !native.contains(c) || feasible.contains(c))
                })?;
                Some((node, provider))
            })
            .collect();
        if selected.len() == feasible.len() {
            return selected;
        }
        feasible = selected.keys().copied().collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("uorust-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    /// A pair binds the primary dump's exact bytes to the runtime body's
    /// digest: changed primary bytes find no pair, changed stored bytes are
    /// refused, and a runtime body of another interface supplies nothing.
    #[test]
    fn runtime_recovery_binds_the_compiler_pair_and_preserves_the_interface_sc_05() {
        let root = scratch("pass-pair");
        let primary = "// MIR for `f` before ElaborateBoxDerefs\n\nfn f(_1: u32) -> u32 {\n    let mut _0: u32;\n\n    bb0: {\n        _0 = copy _1;\n        return;\n    }\n}\n";
        let late = primary.replace("before ElaborateBoxDerefs", "after runtime-optimized");
        let early_path = root.join("neutral.f.2-2-009.ElaborateBoxDerefs.before.mir");
        let late_path = root.join("neutral.f.3-3-000.runtime-optimized.after.mir");
        std::fs::write(&early_path, primary).unwrap();
        std::fs::write(&late_path, &late).unwrap();
        collect(&root).unwrap();
        let entries = index(&root).unwrap();
        let original = parse::bodies(primary).remove(0);
        assert_eq!(
            read(&root, &entries, primary, &original).unwrap(),
            Some(original.clone())
        );
        assert!(
            read(&root, &entries, &(primary.to_owned() + "\n"), &original)
                .unwrap()
                .is_none()
        );
        let content = root
            .join(DIRECTORY)
            .join(crate::project::sha(late.as_bytes()));
        std::fs::write(content, "different bytes").unwrap();
        assert!(read(&root, &entries, primary, &original).is_err());
        std::fs::write(late_path, late.replace("_1: u32", "_1: u64")).unwrap();
        collect(&root).unwrap();
        assert!(read(&root, &index(&root).unwrap(), primary, &original)
            .unwrap()
            .is_none());
        std::fs::remove_dir_all(root).unwrap();
    }

    /// A caller blocked by a missing native callee takes the provider whose
    /// calls close, a recursive pair closes over itself, a chain into the
    /// missing function is removed, and the first viable provider wins.
    #[test]
    fn transitive_residue_selects_closed_compiler_dependencies_sc_06() {
        let graph = BTreeMap::from([
            ("caller", vec![vec!["middle"]]),
            ("middle", vec![vec!["missing"], vec!["a"]]),
            ("a", vec![vec!["b"]]),
            ("b", vec![vec!["a"]]),
            ("open", vec![vec!["missing"], vec!["still_open"]]),
            ("still_open", vec![vec!["missing"]]),
            ("optional", vec![vec![], vec!["missing"]]),
        ]);
        let names = graph
            .keys()
            .copied()
            .chain(["missing"])
            .collect::<BTreeSet<_>>();
        assert_eq!(
            closed_providers(&names, &graph),
            BTreeMap::from([
                ("caller", 0),
                ("middle", 1),
                ("a", 0),
                ("b", 0),
                ("optional", 0)
            ])
        );
    }

    /// Two items of identical primary bytes with different runtime bodies
    /// pair neither.
    #[test]
    fn ambiguous_primary_bytes_pair_nothing_sc_06() {
        let root = scratch("pass-ambiguous");
        let primary = "// MIR for `f` before ElaborateBoxDerefs\n\nfn f(_1: u32) -> u32 {\n    let mut _0: u32;\n\n    bb0: {\n        _0 = copy _1;\n        return;\n    }\n}\n";
        let late = primary.replace("before ElaborateBoxDerefs", "after runtime-optimized");
        for (item, runtime) in [("f", late.clone()), ("other", late.replace("copy", "move"))] {
            std::fs::write(
                root.join(format!("k.{item}.2-2-009.ElaborateBoxDerefs.before.mir")),
                primary,
            )
            .unwrap();
            std::fs::write(
                root.join(format!("k.{item}.3-3-000.runtime-optimized.after.mir")),
                runtime,
            )
            .unwrap();
        }
        collect(&root).unwrap();
        assert!(index(&root).unwrap().is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Only a complete `<a>-<b>-<c>` pass number ends an item stem.
    #[test]
    fn dump_stems_end_at_the_pass_number_sc_05() {
        assert_eq!(
            item("k.m-f.3-3-000.runtime-optimized.after.mir", RUNTIME),
            Some("k.m-f")
        );
        assert_eq!(item("k.f.3-000.runtime-optimized.after.mir", RUNTIME), None);
        assert_eq!(item("k.f.3--0.runtime-optimized.after.mir", RUNTIME), None);
        assert_eq!(
            item("k.f.2-2-009.ElaborateBoxDerefs.before.mir", RUNTIME),
            None
        );
    }
}
