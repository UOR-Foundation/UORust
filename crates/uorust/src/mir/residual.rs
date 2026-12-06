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
    // Constants and compiler identities stay with the primary capture.
    if !text.lines().any(|s| s.starts_with("fn ")) {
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
    // The caller builds a closure's environment from the primary MIR: the
    // runtime body must read exactly the same ordered, named, typed
    // captures of the same closure type (SC-09; source UE-128, 464c22f3).
    if primary.path.contains("{closure#")
        && (super::closure_type(primary).is_none()
            || super::closure_type(primary) != super::closure_type(&body)
            || primary.upvars != body.upvars
            || primary.upvars.iter().any(Option::is_none))
    {
        return Ok(None);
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
/// function takes its first viable provider: the greatest
/// dependency-closed set, with recursive components kept unless an
/// unavailable native function reaches them (SC-06, SC-15).
pub(crate) fn closed_providers<'a>(
    native: &BTreeSet<&'a str>,
    graph: &BTreeMap<&'a str, Vec<Vec<&'a str>>>,
) -> BTreeMap<&'a str, usize> {
    provider_domain(native, graph).0
}

/// [`closed_providers`], with the number of provider incidences it
/// visits. Removals propagate along the transpose of the
/// provider-to-dependency relation, so each incidence is visited at most
/// twice: once when the relation is read and once when its dependency is
/// removed (SC-15; source UE-134 of PR #11, Alexander Flom, 3a47d42d).
///
/// Each function is removed at most once (its count of viable providers
/// reaches zero once), so the removals, taken first in first out, are done
/// within as many steps as there are functions; the greatest
/// dependency-closed set, and so the selection and the visits, do not
/// depend on the order removals are taken in. A provider is dead where a
/// native function it calls is not provided or has been removed.
fn provider_domain<'a>(
    native: &BTreeSet<&'a str>,
    graph: &BTreeMap<&'a str, Vec<Vec<&'a str>>>,
) -> (BTreeMap<&'a str, usize>, u64) {
    let nodes = provider_index(graph);
    let mut visits = 0u64;
    let mut consumers: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
    let mut dead: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
    let mut removed: Vec<usize> = Vec::new();
    for (owner, providers) in graph.values().enumerate() {
        for (priority, needs) in providers.iter().enumerate() {
            let mut valid = true;
            for &need in needs {
                visits = visits.saturating_add(1);
                if native.contains(need) {
                    if let Some(&dependency) = nodes.get(need) {
                        consumers
                            .entry(dependency)
                            .or_default()
                            .push((owner, priority));
                    } else {
                        valid = false;
                    }
                }
            }
            if !valid {
                dead.insert((owner, priority));
            }
        }
        let count = providers
            .iter()
            .enumerate()
            .filter(|(priority, _)| !dead.contains(&(owner, *priority)))
            .count();
        if count == 0 {
            removed.push(owner);
        }
        counts.insert(owner, count);
    }
    let bound = graph.len();
    let mut step = 0usize;
    while step < bound {
        if let Some(&dependency) = removed.get(step) {
            if let Some(incidences) = consumers.get(&dependency) {
                for &(owner, priority) in incidences {
                    visits = visits.saturating_add(1);
                    if !dead.contains(&(owner, priority)) {
                        dead.insert((owner, priority));
                        let left = counts.get(&owner).copied().unwrap_or(0);
                        if let Some(rest) = left.checked_sub(1) {
                            counts.insert(owner, rest);
                            if rest == 0 {
                                removed.push(owner);
                            }
                        }
                    }
                }
            }
        }
        step += 1;
    }
    let selected = graph
        .iter()
        .enumerate()
        .filter_map(|(owner, (&name, providers))| {
            providers
                .iter()
                .enumerate()
                .find(|(priority, _)| !dead.contains(&(owner, *priority)))
                .map(|(priority, _)| (name, priority))
        })
        .collect();
    (selected, visits)
}

/// Each function of `graph` by its position in the graph's order.
fn provider_index<'a>(graph: &BTreeMap<&'a str, Vec<Vec<&'a str>>>) -> BTreeMap<&'a str, usize> {
    graph
        .keys()
        .enumerate()
        .map(|(i, &name)| (name, i))
        .collect()
}

/// [`provider_domain`], calling `visit_edge` once for each provider
/// incidence it visits: the instrumented reading the SC-15 tests take.
#[cfg(test)]
fn solve_domain<'a>(
    native: &BTreeSet<&'a str>,
    graph: &BTreeMap<&'a str, Vec<Vec<&'a str>>>,
    mut visit_edge: impl FnMut(),
) -> BTreeMap<&'a str, usize> {
    let (selected, visits) = provider_domain(native, graph);
    for _ in 0..visits {
        visit_edge();
    }
    selected
}

/// The provider domain as committed before its lift rewrite (`solve_domain`
/// at 1d3369af), kept verbatim as the reference.
#[cfg(test)]
fn solve_domain_reference<'a>(
    native: &BTreeSet<&'a str>,
    graph: &BTreeMap<&'a str, Vec<Vec<&'a str>>>,
    mut visit_edge: impl FnMut(),
) -> BTreeMap<&'a str, usize> {
    let nodes: BTreeMap<_, _> = graph
        .keys()
        .enumerate()
        .map(|(i, &name)| (name, i))
        .collect();
    let mut consumers = vec![Vec::new(); nodes.len()];
    let mut viable = Vec::with_capacity(nodes.len());
    let mut counts = Vec::with_capacity(nodes.len());
    let mut removed = Vec::new();
    for (owner, providers) in graph.values().enumerate() {
        let mut flags = vec![true; providers.len()];
        for (priority, needs) in providers.iter().enumerate() {
            for &need in needs {
                visit_edge();
                if native.contains(need) {
                    if let Some(&dependency) = nodes.get(need) {
                        consumers[dependency].push((owner, priority));
                    } else {
                        flags[priority] = false;
                    }
                }
            }
        }
        let count = flags.iter().filter(|&&valid| valid).count();
        if count == 0 {
            removed.push(owner);
        }
        counts.push(count);
        viable.push(flags);
    }
    while let Some(dependency) = removed.pop() {
        for &(owner, priority) in &consumers[dependency] {
            visit_edge();
            if std::mem::replace(&mut viable[owner][priority], false) {
                counts[owner] -= 1;
                if counts[owner] == 0 {
                    removed.push(owner);
                }
            }
        }
    }
    graph
        .keys()
        .zip(viable)
        .filter_map(|(&name, flags)| {
            flags
                .iter()
                .position(|&valid| valid)
                .map(|priority| (name, priority))
        })
        .collect()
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

    /// A closure's runtime body pairs only with the same capture types,
    /// names and fields; one naming another closure is refused.
    #[test]
    fn closure_pairs_reject_changed_capture_fields_and_owners_sc_09() {
        let root = scratch("closure-fields");
        let primary = "// MIR for `owner::{closure#0}` before ElaborateBoxDerefs\n\nfn owner::{closure#0}(_1: {closure@src/lib.rs:1:23: 1:26}, _2: bool) -> bool {\n    debug flag => (*(_1.0: &bool));\n    let mut _0: bool;\n    bb0: {\n        _0 = copy _2;\n        return;\n    }\n}\n";
        let baseline = parse::bodies(primary).remove(0);
        assert_eq!(baseline.upvars.len(), 1);
        let runtime = primary.replace("before ElaborateBoxDerefs", "after runtime-optimized");
        let early = root.join("test.owner-{closure#0}.2-2-009.ElaborateBoxDerefs.before.mir");
        let late = root.join("test.owner-{closure#0}.3-3-000.runtime-optimized.after.mir");
        std::fs::write(&early, primary).unwrap();
        let inspect = |text: &str| {
            std::fs::write(&late, text).unwrap();
            collect(&root).unwrap();
            read(&root, &index(&root).unwrap(), primary, &baseline)
        };
        assert!(inspect(&runtime).unwrap().is_some());
        for changed in [
            runtime.replace("_1.0: &bool", "_1.0: &u16"),
            runtime.replace("debug flag", "debug other"),
            runtime.replace("(_1.0:", "(_1.1:"),
        ] {
            assert!(inspect(&changed).unwrap().is_none());
        }
        assert!(inspect(&runtime.replace("owner::{closure#0}", "other::{closure#0}")).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Over every pair of functions with every pair of ordered provider
    /// choices (missing and empty providers included), the selection is the
    /// greatest dependency-closed subset, each function on its first
    /// provider inside it.
    #[test]
    fn provider_domain_matches_every_closed_subset_sc_15() {
        let identities = ["a", "b", "missing"];
        let native = identities.into_iter().collect();
        let choices: Vec<_> = (0..8)
            .map(|mask| {
                identities
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) != 0)
                    .map(|(_, &name)| name)
                    .collect::<Vec<_>>()
            })
            .map(Some)
            .chain(std::iter::once(None))
            .collect();
        let alternatives: Vec<Vec<Vec<_>>> = choices
            .iter()
            .flat_map(|first| {
                choices.iter().map(move |second| {
                    [first, second]
                        .into_iter()
                        .filter_map(|p| p.as_ref().cloned())
                        .collect()
                })
            })
            .collect();
        for left in &alternatives {
            for right in &alternatives {
                let graph = BTreeMap::from([("a", left.clone()), ("b", right.clone())]);
                let mut greatest = BTreeSet::new();
                for mask in 0..4 {
                    let set: BTreeSet<_> = (0..2)
                        .filter(|i| mask & (1 << i) != 0)
                        .map(|i| identities[i])
                        .collect();
                    if set.iter().all(|id| {
                        graph[id]
                            .iter()
                            .any(|p| p.iter().all(|dep| set.contains(dep)))
                    }) {
                        greatest.extend(set);
                    }
                }
                let expected: BTreeMap<_, _> = greatest
                    .iter()
                    .map(|&id| {
                        let first = graph[id]
                            .iter()
                            .position(|p| p.iter().all(|dep| greatest.contains(dep)))
                            .unwrap();
                        (id, first)
                    })
                    .collect();
                assert_eq!(closed_providers(&native, &graph), expected, "{graph:?}");
            }
        }
    }

    /// A removal along a 256-edge chain visits each incidence at most twice.
    #[test]
    fn provider_domain_propagates_once_per_incidence_sc_15() {
        let ids: Vec<_> = (0..257).map(|n| format!("node{n}")).collect();
        let native = ids.iter().map(String::as_str).collect();
        let graph = ids
            .windows(2)
            .map(|pair| (pair[0].as_str(), vec![vec![pair[1].as_str()]]))
            .collect();
        let mut visits = 0;
        assert!(solve_domain(&native, &graph, || visits += 1).is_empty());
        assert!(
            visits <= 2 * (ids.len() - 1),
            "{visits} dependency visits on a 256-edge chain"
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

/// The lift rewrite of the provider domain (SC-06, SC-15): the committed
/// implementation, kept verbatim as the reference, against the rewrite.
#[cfg(test)]
mod lift_rewrite {
    use super::{closed_providers, provider_domain, solve_domain_reference};
    use std::collections::{BTreeMap, BTreeSet};

    fn xorshift(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    /// The reference's selection and the number of incidences it visits.
    fn reference<'a>(
        native: &BTreeSet<&'a str>,
        graph: &BTreeMap<&'a str, Vec<Vec<&'a str>>>,
    ) -> (BTreeMap<&'a str, usize>, u64) {
        let mut visits = 0u64;
        let selected = solve_domain_reference(native, graph, || visits += 1);
        (selected, visits)
    }

    /// Over generated graphs (functions with zero to three providers of
    /// zero to four calls each, among provided, missing, and not native
    /// names, duplicates and self calls included) and generated native
    /// sets, the rewrite selects exactly the reference's providers and
    /// visits exactly as many incidences.
    #[test]
    fn provider_domain_agrees_with_the_worklist_reading() {
        let names = ["a", "b", "c", "d", "e", "f", "g", "h", "missing", "other"];
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut selections = 0usize;
        let mut removals = 0usize;
        for round in 0..60_000u32 {
            let size = 1 + (xorshift(&mut state) % 8) as usize;
            let graph: BTreeMap<&str, Vec<Vec<&str>>> = (0..size)
                .map(|i| {
                    let providers = (0..xorshift(&mut state) % 4)
                        .map(|_| {
                            (0..xorshift(&mut state) % 5)
                                .map(|_| {
                                    names[(xorshift(&mut state) % names.len() as u64) as usize]
                                })
                                .collect()
                        })
                        .collect();
                    (names[i], providers)
                })
                .collect();
            let native: BTreeSet<&str> = if round.is_multiple_of(7) {
                names.iter().copied().collect()
            } else {
                names
                    .iter()
                    .copied()
                    .filter(|_| !xorshift(&mut state).is_multiple_of(4))
                    .collect()
            };
            let expected = reference(&native, &graph);
            assert_eq!(
                provider_domain(&native, &graph),
                expected,
                "{native:?} {graph:?}"
            );
            assert_eq!(closed_providers(&native, &graph), expected.0);
            selections += expected.0.len();
            removals += graph.len() - expected.0.len();
        }
        assert!(
            selections > 10_000 && removals > 10_000,
            "{selections} {removals}"
        );
    }

    /// Long chains and cycles, closed and blocked, select and visit as the
    /// reference does.
    #[test]
    fn provider_domain_agrees_on_chains_and_cycles() {
        let ids: Vec<String> = (0..300).map(|n| format!("node{n}")).collect();
        for length in [1usize, 2, 3, 17, 256, 299] {
            for (blocked, cyclic) in [(false, false), (true, false), (false, true), (true, true)] {
                let mut graph: BTreeMap<&str, Vec<Vec<&str>>> = ids[..length]
                    .windows(2)
                    .map(|pair| (pair[0].as_str(), vec![vec![pair[1].as_str()]]))
                    .collect();
                let last = ids[length - 1].as_str();
                let mut tail = Vec::new();
                if cyclic {
                    tail.push(ids[0].as_str());
                }
                if blocked {
                    tail.push(ids[299].as_str());
                }
                graph.insert(last, vec![tail]);
                let native: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
                assert_eq!(
                    provider_domain(&native, &graph),
                    reference(&native, &graph),
                    "{length} {blocked} {cyclic}"
                );
            }
        }
    }
}
