//! `uorust prove`: decide every translation of the MIR path with the
//! verifier, with no one in the loop.
//!
//! The prover plans its trials by the dependency graph the candidate listing
//! states (SB-09): batches of at most a budget of undecided translations,
//! each after the batches of what it depends on, a recursive component never
//! divided. For each it projects the workspace with that batch admitted on
//! trial, writes the projection to a scratch directory, and runs
//! `lexlean check` and then `lexlean verify` on its Behavior module and that
//! module's dependency closure. When it verifies, every translation on trial is
//! proved. When it does not, each diagnostic is attributed to the
//! declaration it names (or whose source lines it points at, a line that
//! opens a declaration being that declaration's): a report of the axioms a
//! declaration elaborated with is learned, any other refusal decides that
//! translation refused, with the diagnostic as its cause. A failure no
//! diagnostic attributes splits the trial between its recursive components
//! until one does; a trial that is one component is refused whole. The
//! verdicts are written after every decision, so an interrupted run keeps
//! what it decided.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;
use std::process::Command;

use super::verdict::{Decision, Verdict, Verdicts};
use super::{MirOptions, Trial, CANDIDATES};
use crate::error::io;
use crate::{Options, UorustError};

/// One translation a trial projection lists.
#[derive(Clone, Debug)]
struct Trialled {
    kappa: String,
    function: String,
    digest: String,
    trial: bool,
    decls: Vec<String>,
    /// The κ of the listed translations this one calls (SB-09).
    dependencies: BTreeSet<String>,
}

/// What a run decided.
#[derive(Clone, Debug, Default)]
pub struct Summary {
    /// Translations proved by this run.
    pub proved: usize,
    /// Translations refused by this run.
    pub refused: usize,
    /// Verifier runs.
    pub runs: usize,
}

fn candidates(files: &BTreeMap<String, Vec<u8>>) -> Result<Vec<Trialled>, UorustError> {
    let text = String::from_utf8_lossy(files.get(CANDIDATES).map_or(&[][..], Vec::as_slice));
    let bad = |reason: String| UorustError::Malformed {
        path: CANDIDATES.into(),
        reason,
    };
    let doc: toml::Value = toml::from_str(&text).map_err(|e| bad(format!("{e}")))?;
    let mut out = Vec::new();
    for row in doc
        .get("candidate")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
    {
        let field = |n: &str| {
            row.get(n)
                .and_then(toml::Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| bad(format!("a candidate without {n}")))
        };
        out.push(Trialled {
            kappa: field("kappa")?,
            function: field("function")?,
            digest: field("digest")?,
            trial: row
                .get("trial")
                .and_then(toml::Value::as_bool)
                .unwrap_or(false),
            decls: row
                .get("decls")
                .and_then(toml::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(toml::Value::as_str)
                .map(str::to_string)
                .collect(),
            dependencies: row
                .get("dependencies")
                .and_then(toml::Value::as_array)
                .ok_or_else(|| bad("a candidate without dependencies".into()))?
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::to_string)
                        .ok_or_else(|| bad("a dependency that is not a κ".into()))
                })
                .collect::<Result<_, UorustError>>()?,
        });
    }
    Ok(out)
}

/// A verifier diagnostic.
#[derive(Clone, Debug)]
struct Diagnostic {
    code: String,
    message: String,
    path: String,
    line: usize,
}

/// An unsplittable trial without an attributable verifier decision is a
/// campaign error, not evidence against any member of the trial (SB-31).
fn inconclusive(diagnostics: &[Diagnostic], receipt: &Path) -> UorustError {
    let first = diagnostics
        .first()
        .map(|d| {
            format!(
                "{}: {}",
                d.code,
                d.message.lines().next().unwrap_or_default()
            )
        })
        .unwrap_or_else(|| "the verifier failed without a diagnostic".to_string());
    UorustError::Tool(format!(
        "inconclusive native proof: {first}; no function verdict recorded for this trial; SDK receipt {}",
        receipt.display()
    ))
}

/// Shared-module failures cannot establish a native function verdict.
fn shared_context_error(d: &Diagnostic) -> bool {
    let source = Path::new(&d.path);
    (d.path.ends_with(".lex.tex") && !d.path.ends_with("Behavior.lex.tex"))
        || (source.file_name().is_some_and(|n| n == "lexlean.toml")
            && !d.code.starts_with("LLV")
            && !d.message.contains(".Behavior"))
}

/// Run `lexlean check`, then `lexlean verify` when it succeeds, on the
/// trial's Behavior module and its dependency closure in `dir` (SB-21):
/// success, or the diagnostics of the phase that failed. Each phase's
/// structured result is kept in `uorust-proof-result.json` beside the
/// trial for machine feedback. Full-project acceptance is a separate gate.
fn verify(dir: &Path) -> Result<Option<Vec<Diagnostic>>, UorustError> {
    let mut doc = serde_json::Value::Null;
    for phase in ["check", "verify"] {
        let run = Command::new("lexlean")
            .args([phase, "src/Behavior.lex.tex", "--diagnostic-format", "json"])
            .current_dir(dir)
            .output()
            .map_err(|e| UorustError::Tool(format!("lexlean {phase}: {e}")))?;
        let receipt = dir.join("uorust-proof-result.json");
        std::fs::write(&receipt, &run.stdout).map_err(|e| io(&receipt, e))?;
        doc = serde_json::from_slice(&run.stdout).map_err(|e| {
            UorustError::Tool(format!(
                "lexlean {phase}: {e}: {}",
                String::from_utf8_lossy(&run.stderr)
            ))
        })?;
        if doc.get("success").and_then(serde_json::Value::as_bool) != Some(true) {
            break;
        }
    }
    if doc.get("success").and_then(serde_json::Value::as_bool) == Some(true) {
        return Ok(None);
    }
    let mut out = Vec::new();
    for d in doc
        .get("diagnostics")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
    {
        let s = |v: Option<&serde_json::Value>| {
            v.and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        let primary = d.get("primary");
        out.push(Diagnostic {
            code: s(d.get("code")),
            message: s(d.get("message")),
            path: s(primary.and_then(|p| p.get("path"))),
            line: primary
                .and_then(|p| p.get("line_start"))
                .and_then(serde_json::Value::as_u64)
                .and_then(|l| usize::try_from(l).ok())
                .unwrap_or(0),
        });
    }
    if let Some(diagnostic) = out.iter().find(|d| shared_context_error(d)) {
        return Err(UorustError::Tool(format!(
            "shared proof context {}:{}: {}: {}; SDK receipt {}",
            diagnostic.path,
            diagnostic.line,
            diagnostic.code,
            diagnostic.message,
            dir.join("uorust-proof-result.json").display()
        )));
    }
    Ok(Some(out))
}

/// The declarations a diagnostic names: `` `Prefix.Behavior.name` `` in its
/// message, or the declaration of `Behavior.lex.tex` at its line.
fn named(d: &Diagnostic, behavior: &str) -> Vec<String> {
    let mut out: Vec<String> = d
        .message
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|q| q.contains(".Behavior."))
        .filter_map(|q| q.rsplit('.').next().map(str::to_string))
        .collect();
    if out.is_empty() && d.path.ends_with("Behavior.lex.tex") && d.line > 0 {
        let lines: Vec<&str> = behavior.lines().collect();
        if d.line > lines.len() {
            return out;
        }
        let mut current = None;
        for (i, line) in lines.iter().enumerate() {
            // The canonical emitter also writes short declarations on a
            // single line. Their identity must not leak to the next line.
            let flat = ["definition{name: ", "theorem{name: ", "structure{name: ", "inductive{name: "]
                .iter()
                .find_map(|prefix| line.strip_prefix(*prefix))
                .and_then(|rest| rest.split_once(','))
                .map(|(name, _)| name.to_string());
            if let Some(name) = flat {
                current = None;
                if i + 1 == d.line {
                    out.push(name);
                    break;
                }
                continue;
            }
            if let Some(n) = line.strip_prefix("  name: ") {
                if lines
                    .get(i.wrapping_sub(1))
                    .is_some_and(|p| p.ends_with('{'))
                {
                    current = Some(n.trim_end_matches(',').to_string());
                }
            }
            if i + 1 == d.line {
                // A line that opens a declaration belongs to the declaration
                // it opens, named on the next line, not to the one before
                // (SB-09).
                if !line.starts_with(' ') && line.ends_with('{') {
                    current = lines
                        .get(i + 1)
                        .and_then(|l| l.strip_prefix("  name: "))
                        .map(|n| n.trim_end_matches(',').to_string());
                } else if line.trim().is_empty() {
                    // A blank separator is not a proof obligation.
                    current = None;
                }
                break;
            }
            // A top-level closing brace ends ownership. A later module
            // footer or separator must not inherit the last declaration.
            if *line == "}" {
                current = None;
            }
        }
        out.extend(current);
    }
    out
}

/// The axioms a `LLV7005` report says a declaration elaborated with.
fn observed(d: &Diagnostic) -> Option<Vec<String>> {
    if d.code != "LLV7005" {
        return None;
    }
    let list = d.message.rsplit("observed [").next()?.split(']').next()?;
    Some(
        list.split(',')
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .map(str::to_string)
            .collect(),
    )
}

/// The default number of undecided translations one verifier trial holds.
pub const DEFAULT_PROOF_BATCH_SIZE: usize = 8;

/// The trials a dependency graph of undecided translations is decided in
/// (SB-09): each at most `maximum` translations, each after the trials of
/// what its translations depend on, a recursive component always within
/// one trial, and every translation in exactly one. A zero budget, a
/// dependency the graph does not hold and a recursive component larger
/// than the budget are refused before any verification.
pub fn proof_batches(
    graph: &BTreeMap<String, BTreeSet<String>>,
    maximum: usize,
) -> Result<Vec<BTreeSet<String>>, UorustError> {
    if maximum == 0 {
        return Err(UorustError::Tool(
            "proof batch: the function budget must be positive".to_string(),
        ));
    }
    let dangling = graph.iter().find_map(|(node, dependencies)| {
        dependencies
            .iter()
            .find(|dependency| !graph.contains_key(*dependency))
            .map(|dependency| (node.clone(), dependency.clone()))
    });
    if let Some((node, dependency)) = dangling {
        return Err(UorustError::Tool(format!(
            "proof batch: {node} names absent dependency {dependency}"
        )));
    }
    let mut reach: BTreeMap<String, BTreeSet<String>> = graph.clone();
    // What each translation depends on, directly or through others: each
    // round follows paths twice as long, and a round that adds nothing
    // settles it. Every loop is a plain walk with no loop of its own
    // reading another's state, so the lift takes the planner (UE-18).
    let mut settled = false;
    for _ in graph {
        if !settled {
            let mut wider: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            for (node, seen) in &reach {
                let mut all = seen.clone();
                for dependency in seen {
                    if let Some(more) = reach.get(dependency) {
                        for item in more {
                            all.insert(item.clone());
                        }
                    }
                }
                wider.insert(node.clone(), all);
            }
            settled = wider == reach;
            reach = wider;
        }
    }
    // Each recursive component with the size of what it closes over, in
    // the order of its translations: what a component depends on closes
    // over strictly less, so that size orders every component after its
    // dependencies.
    let mut components: Vec<(usize, BTreeSet<String>)> = Vec::new();
    for (node, seen) in &reach {
        let mut component = BTreeSet::new();
        component.insert(node.clone());
        for other in seen {
            if reach.get(other).is_some_and(|back| back.contains(node)) {
                component.insert(other.clone());
            }
        }
        let mut closed = seen.clone();
        for member in &component {
            closed.insert(member.clone());
        }
        components.push((closed.len(), component));
    }
    let oversized = components
        .iter()
        .find(|(_, component)| component.len() > maximum);
    if let Some((_, component)) = oversized {
        return Err(UorustError::Tool(format!(
            "proof batch: recursive component of {} functions exceeds budget {maximum}: {}",
            component.len(),
            component.iter().cloned().collect::<Vec<_>>().join(", ")
        )));
    }
    let mut ordered: BTreeSet<(usize, BTreeSet<String>)> = BTreeSet::new();
    for entry in components {
        ordered.insert(entry);
    }
    // Components disjoint, the merged batch's size is the two sizes' sum.
    let mut batches = Vec::new();
    let mut batch: BTreeSet<String> = BTreeSet::new();
    for (_, component) in ordered {
        let mut merged = batch.clone();
        for member in &component {
            merged.insert(member.clone());
        }
        if merged.len() > maximum {
            batches.push(batch);
            batch = component;
        } else {
            batch = merged;
        }
    }
    if !batch.is_empty() {
        batches.push(batch);
    }
    Ok(batches)
}

/// Decide every undecided translation of the workspace at `root`, writing
/// the verdict register to `verdicts` after each decision, in trials of at
/// most `maximum` translations (SB-09).
pub fn prove(
    root: &Path,
    options: &Options,
    dumps: &Path,
    verdicts: &Path,
    scratch: &Path,
    maximum: usize,
) -> Result<Summary, UorustError> {
    // A budget no trial can keep is refused before anything is read or run.
    proof_batches(&BTreeMap::new(), maximum)?;
    let mut register = Verdicts::read(verdicts)?;
    let mut summary = Summary::default();
    // Axioms learned for declarations of translations still on trial,
    // starting from those the verifier observed for each proved record
    // (SB-16). They are policy hints for a translation whose digest went
    // stale, never proof of its new bytes: the verifier checks each exact
    // policy again and its observation replaces a wrong hint.
    let mut learned: BTreeMap<String, BTreeMap<String, Vec<String>>> = register
        .rows
        .iter()
        .filter(|(_, v)| v.status == Decision::Proved)
        .map(|(k, v)| (k.clone(), v.axioms.clone()))
        .collect();
    // The plan: one projection with every undecided translation on trial
    // lists each with the translations it calls; the trials follow that
    // graph (SB-09). Planning runs no verifier.
    let trial_graph = |rows: &[Trialled]| -> BTreeMap<String, BTreeSet<String>> {
        let pending: BTreeSet<&str> = rows
            .iter()
            .filter(|c| c.trial)
            .map(|c| c.kappa.as_str())
            .collect();
        rows.iter()
            .filter(|c| c.trial)
            .map(|c| {
                let on: BTreeSet<String> = c
                    .dependencies
                    .iter()
                    .filter(|d| pending.contains(d.as_str()))
                    .cloned()
                    .collect();
                (c.kappa.clone(), on)
            })
            .collect()
    };
    let catalogue = crate::project_workspace(
        root,
        &Options {
            mir: Some(MirOptions {
                dumps: dumps.to_path_buf(),
                verdicts: register.clone(),
                trial: Trial::All,
                learned: learned.clone(),
            }),
            ..options.clone()
        },
    )?;
    let listed = candidates(&catalogue)?;
    let mut groups: VecDeque<Trial> = proof_batches(&trial_graph(&listed), maximum)?
        .into_iter()
        .map(Trial::Only)
        .collect();
    while let Some(trial) = groups.pop_front() {
        let current = register.clone();
        let opts = Options {
            mir: Some(MirOptions {
                dumps: dumps.to_path_buf(),
                verdicts: current,
                trial: trial.clone(),
                // A translation on trial elaborates with what was learned for it.
                learned: learned.clone(),
            }),
            ..options.clone()
        };
        let mut files = crate::project_workspace(root, &opts)?;
        let all = candidates(&files)?;
        // Decisions outside this compiler-input selection are history the
        // register keeps (SB-24): admission still matches the digest, and
        // the frontier, not the register's row count, states eligibility.
        // Only a translation on trial, verifiable now with no decision of
        // its digest, replaces a decision; a caller blocked by a missing
        // callee is not on trial and keeps its record (SB-37).
        let live: BTreeMap<&str, &str> = all
            .iter()
            .filter(|c| c.trial)
            .map(|c| (c.kappa.as_str(), c.digest.as_str()))
            .collect();
        // Preserve superseded evidence rather than deleting it. The current
        // digest is unchanged by this migration-preparation step (SB-30).
        register.retire(&live);
        let on_trial: Vec<&Trialled> = all.iter().filter(|c| c.trial).collect();
        if on_trial.is_empty() {
            continue;
        }
        files.remove(CANDIDATES);
        // Only the trial's obligations and their dependencies are checked
        // here. Full-project acceptance still checks the unreduced model.
        let roots: Vec<String> = on_trial.iter().flat_map(|c| c.decls.clone()).collect();
        let module = files
            .get_mut("src/Behavior.lex.tex")
            .ok_or_else(|| UorustError::Tool("proof closure: missing Behavior module".into()))?;
        let text = std::str::from_utf8(module)
            .map_err(|e| UorustError::Tool(format!("proof closure: invalid UTF-8: {e}")))?;
        *module = crate::lex::proof_closure(text, &roots)?.into_bytes();
        write_scratch(scratch, &files)?;
        summary.runs += 1;
        // Locations are read against the root Behavior module the verifier
        // was given, never a library's whose path sorts first (SB-32).
        let behavior = String::from_utf8_lossy(
            files
                .get("src/Behavior.lex.tex")
                .map_or(&[][..], Vec::as_slice),
        )
        .into_owned();
        let Some(diagnostics) = verify(scratch)? else {
            for c in &on_trial {
                register.rows.insert(
                    c.kappa.clone(),
                    Verdict {
                        model_context_sha256: None,
                        function: c.function.clone(),
                        digest: c.digest.clone(),
                        status: Decision::Proved,
                        // Only declarations of this translation: a hint
                        // for a declaration it no longer has was not observed.
                        axioms: learned
                            .get(&c.kappa)
                            .into_iter()
                            .flatten()
                            .filter(|(d, _)| c.decls.contains(d))
                            .map(|(d, a)| (d.clone(), a.clone()))
                            .collect(),
                    },
                );
                summary.proved += 1;
            }
            std::fs::write(verdicts, register.to_text()).map_err(|e| io(verdicts, e))?;
            continue;
        };
        let owner = |decl: &str| -> Vec<&Trialled> {
            on_trial
                .iter()
                .filter(|c| c.decls.iter().any(|d| d == decl))
                .copied()
                .collect()
        };
        let mut progress = false;
        for d in &diagnostics {
            for decl in named(d, &behavior) {
                for c in owner(&decl) {
                    if let Some(axioms) = observed(d) {
                        let entry = learned.entry(c.kappa.clone()).or_default();
                        if entry.get(&decl) != Some(&axioms) {
                            entry.insert(decl.clone(), axioms);
                            progress = true;
                        }
                    } else if !register.rows.contains_key(&c.kappa) {
                        let first = d.message.lines().next().unwrap_or_default();
                        register.rows.insert(
                            c.kappa.clone(),
                            Verdict {
                                model_context_sha256: None,
                                function: c.function.clone(),
                                digest: c.digest.clone(),
                                status: Decision::Refused(format!("{}: {first}", d.code)),
                                axioms: BTreeMap::new(),
                            },
                        );
                        summary.refused += 1;
                        progress = true;
                    }
                }
            }
        }
        if progress {
            std::fs::write(verdicts, register.to_text()).map_err(|e| io(verdicts, e))?;
            groups.push_front(trial);
            continue;
        }
        // Nothing attributed: split the trial by the smallest budget below
        // its size that keeps each recursive component whole, its parts in
        // dependency order. Splitting a component would leave a member's
        // undecided callee out of its trial and lose that work, so a trial
        // that is one component without an attributable diagnostic remains
        // inconclusive (SB-31), never refused as a whole.
        let graph = trial_graph(&all);
        let mut parts = None;
        for budget in graph.len().div_ceil(2)..graph.len() {
            if parts.is_none() {
                parts = proof_batches(&graph, budget).ok();
            }
        }
        if let Some(parts) = parts {
            for part in parts.into_iter().rev() {
                groups.push_front(Trial::Only(part));
            }
            continue;
        }
        // Previously this path fabricated a refusal for every translation.
        // Prior decided batches have already been written; do not write the
        // in-memory register (including any retired stale rows) on this path.
        return Err(inconclusive(
            &diagnostics,
            &scratch.join("uorust-proof-result.json"),
        ));
    }
    std::fs::write(verdicts, register.to_text()).map_err(|e| io(verdicts, e))?;
    Ok(summary)
}

/// Replace the scratch projection with `files`, keeping the verifier's
/// build cache, whose entries are content-addressed.
fn write_scratch(scratch: &Path, files: &BTreeMap<String, Vec<u8>>) -> Result<(), UorustError> {
    if scratch.is_dir() {
        for entry in std::fs::read_dir(scratch).map_err(|e| io(scratch, e))? {
            let path = entry.map_err(|e| io(scratch, e))?.path();
            if path.file_name().is_some_and(|n| n == ".lexlean") {
                continue;
            }
            if path.is_dir() {
                std::fs::remove_dir_all(&path).map_err(|e| io(&path, e))?;
            } else {
                std::fs::remove_file(&path).map_err(|e| io(&path, e))?;
            }
        }
    }
    for (path, bytes) in files {
        let path = scratch.join(path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
        }
        std::fs::write(&path, bytes).map_err(|e| io(&path, e))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The planner as fd45a3e5 wrote it: the oracle for the rewrite.
    fn reference_batches(
        graph: &BTreeMap<String, BTreeSet<String>>,
        maximum: usize,
    ) -> Result<Vec<BTreeSet<String>>, UorustError> {
        if maximum == 0 {
            return Err(UorustError::Tool(
                "proof batch: the function budget must be positive".to_string(),
            ));
        }
        for (node, dependencies) in graph {
            for dependency in dependencies {
                if !graph.contains_key(dependency) {
                    return Err(UorustError::Tool(format!(
                        "proof batch: {node} names absent dependency {dependency}"
                    )));
                }
            }
        }
        // What each translation depends on, directly or through others: each
        // round follows paths twice as long, so enough rounds reach every one.
        let mut reach: BTreeMap<String, BTreeSet<String>> = graph.clone();
        let mut span = 1;
        for _ in graph {
            if span < graph.len() {
                span *= 2;
                let mut wider: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
                for (node, seen) in &reach {
                    let mut all = seen.clone();
                    for dependency in seen {
                        if let Some(more) = reach.get(dependency) {
                            all.extend(more.iter().cloned());
                        }
                    }
                    wider.insert(node.clone(), all);
                }
                reach = wider;
            }
        }
        // Each recursive component with the size of what it closes over: what a
        // component depends on closes over strictly less, so that order puts
        // every component after its dependencies.
        let mut ordered: BTreeSet<(usize, BTreeSet<String>)> = BTreeSet::new();
        for (node, seen) in &reach {
            let mut component = BTreeSet::new();
            component.insert(node.clone());
            for other in seen {
                if reach.get(other).is_some_and(|back| back.contains(node)) {
                    component.insert(other.clone());
                }
            }
            if component.len() > maximum {
                return Err(UorustError::Tool(format!(
                    "proof batch: recursive component of {} functions exceeds budget {maximum}: {}",
                    component.len(),
                    component.iter().cloned().collect::<Vec<_>>().join(", ")
                )));
            }
            let mut closed = seen.clone();
            closed.extend(component.iter().cloned());
            ordered.insert((closed.len(), component));
        }
        let mut batches = Vec::new();
        let mut batch: BTreeSet<String> = BTreeSet::new();
        for (_, component) in ordered {
            if batch.len() + component.len() > maximum {
                batches.push(batch);
                batch = BTreeSet::new();
            }
            batch.extend(component);
        }
        if !batch.is_empty() {
            batches.push(batch);
        }
        Ok(batches)
    }

    /// The rewrite plans exactly as fd45a3e5's planner, plans and refusals
    /// alike, over pseudo-random graphs with chains, cycles, self loops and
    /// dangling names, for every budget up to past each graph's size.
    #[test]
    fn proof_batches_agree_with_the_reference_planner_sb_09() {
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = |bound: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % bound
        };
        let mut cases = 0;
        for _ in 0..400 {
            let size = next(12);
            let names: Vec<String> = (0..size).map(|i| format!("t{i}")).collect();
            let mut graph: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            for name in &names {
                let mut dependencies = BTreeSet::new();
                for _ in 0..next(4) {
                    if size > 0 {
                        dependencies.insert(names[next(size) as usize].clone());
                    }
                }
                if next(40) == 0 {
                    dependencies.insert("absent".to_string());
                }
                graph.insert(name.clone(), dependencies);
            }
            for maximum in 0..=size as usize + 1 {
                let expected = reference_batches(&graph, maximum).map_err(|e| e.to_string());
                let actual = proof_batches(&graph, maximum).map_err(|e| e.to_string());
                assert_eq!(actual, expected, "{graph:?} at budget {maximum}");
                cases += 1;
            }
        }
        assert!(cases > 2000, "{cases}");
    }

    #[test]
    fn unattributed_terminal_trial_reports_receipt_without_a_verdict_sb_31() {
        let receipt = Path::new("trial/uorust-proof-result.json");
        let diagnostic = Diagnostic {
            code: "LLV7001".into(),
            message: "omega failed\nadditional context".into(),
            path: "src/Behavior.lex.tex".into(),
            line: 99,
        };
        let UorustError::Tool(message) = inconclusive(&[diagnostic], receipt) else {
            panic!("an unattributed failure must be a tool error");
        };
        assert!(message.starts_with("inconclusive native proof: LLV7001: omega failed;"));
        assert!(message.contains("no function verdict recorded for this trial"));
        assert!(message.contains("uorust-proof-result.json"));
        assert!(!message.contains("additional context"));

        let UorustError::Tool(message) = inconclusive(&[], receipt) else {
            panic!("missing diagnostics must be a tool error");
        };
        assert!(message.contains("the verifier failed without a diagnostic"));
    }

    #[test]
    fn diagnostic_locations_do_not_inherit_unrelated_declarations_sb_31() {
        let behavior = "header\ndefinition{\n  name: first,\n  body: 1\n}\n\nfooter\n";
        let diagnostic = Diagnostic {
            code: "LLV7001".into(),
            message: "unattributed module failure".into(),
            path: "src/Behavior.lex.tex".into(),
            line: 0,
        };
        for line in [0, 1, 6, 7, 8, 99] {
            assert!(
                named(&Diagnostic { line, ..diagnostic.clone() }, behavior).is_empty(),
                "line {line} has no declaration"
            );
        }
        for line in [2, 3, 4, 5] {
            assert_eq!(
                named(&Diagnostic { line, ..diagnostic.clone() }, behavior),
                ["first"]
            );
        }
    }

    /// Needs the SDK (`lexlean`): not run where it is absent.
    #[test]
    fn a_shared_model_failure_is_not_a_function_verdict_sb_30() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let opts = Options {
            name: "shared_failure".into(),
            last_modified: "2026-11-11T00:00:00Z".into(),
            advisories: None,
            mir: None,
            limits: None,
            embedding: None,
        };
        let mut files = crate::project_workspace(&root.join("tests/fixtures/thermostat"), &opts)
            .expect("valid generated project");
        let bad = crate::lex::Decl::Definition {
            name: "brokenSharedType".into(),
            type_parameters: Vec::new(),
            parameters: Vec::new(),
            result: "Nat".into(),
            body: crate::lex::Expr::Flat("false".into()),
            axioms: Vec::new(),
            recursive: None,
            termination: None,
            mutual: None,
        };
        let prelude = String::from_utf8(files["src/Prelude.lex.tex"].clone()).expect("UTF-8");
        files.insert(
            "src/Prelude.lex.tex".into(),
            prelude
                .replace(
                    "\\end{semanticmodule}",
                    &format!("{}\\end{{semanticmodule}}", crate::lex::render_decl(&bad)),
                )
                .into_bytes(),
        );
        let dir =
            std::env::temp_dir().join(format!("uorust-shared-failure-{}", std::process::id()));
        write_scratch(&dir, &files).expect("planted owned-model defect");
        assert!(
            matches!(verify(&dir),Err(UorustError::Tool(message)) if message.contains("shared proof context") && message.contains("Prelude.lex.tex"))
        );
        let actual: serde_json::Value = serde_json::from_slice(
            &std::fs::read(dir.join("uorust-proof-result.json")).expect("raw SDK result"),
        )
        .expect("SDK JSON");
        assert_eq!(actual["success"], false);
        std::fs::remove_dir_all(dir).expect("cleanup");
    }

    #[test]
    fn module_behavior_failures_remain_batch_feedback_sb_30() {
        let module = Diagnostic {
            code: "LLV7002".into(),
            message: "Lean rejected `Example.Behavior`: ".into(),
            path: "lexlean.toml".into(),
            line: 1,
        };
        assert!(!shared_context_error(&module));
        let prelude = Diagnostic {
            code: "LLT4001".into(),
            message: "expected Nat, got Bool".into(),
            path: "src/Prelude.lex.tex".into(),
            line: 7,
        };
        assert!(shared_context_error(&prelude));
        // A failure at a line of the Behavior module is its declaration's.
        let behavior = Diagnostic {
            path: "src/Behavior.lex.tex".into(),
            ..prelude
        };
        assert!(!shared_context_error(&behavior));
    }

    #[test]
    fn flat_diagnostics_do_not_inherit_previous_declarations_sb_31() {
        let behavior = "definition{\n  name: first,\n  body: 1\n}\ndefinition{name: second, body: 2}\nfooter\n";
        let diagnostic = Diagnostic {
            code: "LLV7001".into(),
            message: "unattributed failure".into(),
            path: "src/Behavior.lex.tex".into(),
            line: 5,
        };
        assert_eq!(named(&diagnostic, behavior), ["second"]);
        assert!(named(&Diagnostic { line: 6, ..diagnostic }, behavior).is_empty());
    }

    #[test]
    fn diagnostics_name_their_declarations() {
        let d = Diagnostic {
            code: "LLV7005".into(),
            message: "`Uorust.Behavior.mirSum` violates its exact axiom policy: observed [Quot.sound, propext]".into(),
            path: "lexlean.toml".into(),
            line: 1,
        };
        assert_eq!(named(&d, ""), ["mirSum"]);
        assert_eq!(
            observed(&d),
            Some(vec!["Quot.sound".to_string(), "propext".to_string()])
        );
        let behavior = "x\ndefinition{\n  name: a,\n  body: 1\n}\n\ntheorem{\n  name: b,\n  statement: (1 = 1)\n}\n";
        let at = Diagnostic {
            code: "LLV7001".into(),
            message: "omega could not prove the goal".into(),
            path: "src/Behavior.lex.tex".into(),
            line: 9,
        };
        assert_eq!(named(&at, behavior), ["b"]);
        assert_eq!(observed(&at), None);
        // The SDK's diagnostic may point at the line that opens a
        // declaration, before its name: that declaration is the one named,
        // never the one before it (SB-09).
        assert_eq!(
            named(
                &Diagnostic {
                    line: 7,
                    ..at.clone()
                },
                behavior
            ),
            ["b"]
        );
        assert_eq!(named(&Diagnostic { line: 2, ..at }, behavior), ["a"]);
    }
}
