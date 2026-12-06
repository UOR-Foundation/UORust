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
    planned_binding: Option<(String, String)>,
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
    /// Whole-workspace trial projections, including the catalogue.
    pub projections: usize,
    /// Scoped packages reused for SDK-observed policy-only retries.
    pub projection_reuses: usize,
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
        let planned_binding = match (
            row.get("planned_model_context_sha256"),
            row.get("planned_proof_closure_sha256"),
        ) {
            (None, None) => None,
            (Some(model), Some(closure)) => {
                let read = |value: &toml::Value| {
                    value
                        .as_str()
                        .filter(|s| super::verdict::valid_sha256(s))
                        .map(str::to_string)
                        .ok_or_else(|| bad("invalid planned proof binding".into()))
                };
                Some((read(model)?, read(closure)?))
            }
            _ => return Err(bad("incomplete planned proof binding".into())),
        };
        out.push(Trialled {
            planned_binding,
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

/// Only attach a planned identity if the individual closure extracted
/// from the actual trial bytes is identical. A mismatch retains exact-digest
/// evidence only; the planned model never supplies a verifier decision.
fn verified_trial_binding(
    candidate: &Trialled,
    actual: &crate::lex::ProofModule<'_>,
) -> Option<String> {
    let (model, expected) = candidate.planned_binding.as_ref()?;
    let closure = actual.closure(&candidate.decls).ok()?;
    (crate::project::sha(closure.text.as_bytes()) == *expected).then(|| model.clone())
}

/// A verifier diagnostic.
#[derive(Clone, Debug)]
struct Diagnostic {
    code: String,
    message: String,
    path: String,
    line: usize,
}

/// Whether a diagnostic belongs to the shared proof context and to no
/// function: a failure of a module the trial shares (the prelude, a library)
/// that names no declaration, or of the project file apart from a verifier
/// report on the Behavior module. Such a failure says nothing of any one
/// translation (SB-30).
fn shared_context_error(d: &Diagnostic) -> bool {
    let source = Path::new(&d.path);
    // A module-wide Behavior failure may have no declaration location; it
    // still belongs to the bounded trial and is reduced by the splitter, not
    // attributed to the shared prelude.
    (d.path.ends_with(".lex.tex")
        && !d.path.ends_with("Behavior.lex.tex")
        && named(d, "").is_empty())
        || (source.file_name().is_some_and(|n| n == "lexlean.toml")
            && !d.code.starts_with("LLV")
            && !d.message.contains(".Behavior"))
}

/// A child timeout in the root Behavior module is a resource failure, not
/// evidence against a translation. Restrict the cheaper retry path to the
/// SDK's exact module-level timeout form; mixed or other diagnostics still
/// require the ordinary fresh-projection reconciliation.
fn behavior_timeout(diagnostics: &[Diagnostic]) -> bool {
    let [d] = diagnostics else {
        return false;
    };
    d.code == "LLS8002"
        && d.path == "lexlean.toml"
        && d.message
            .strip_prefix("child_timeout_ms exceeded by `lean` in phase ")
            .and_then(|s| s.split_once(": configured "))
            .is_some_and(|(phase, limits)| {
                phase.ends_with(".Behavior") && limits.contains(", observed ")
            })
}

/// The error of a trial that failed without a diagnostic any one translation
/// owns. It is no function's verdict: nothing is recorded, so no
/// counterexample or refusal is fabricated for a function the verifier did
/// not name (SB-31).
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
        "inconclusive native proof: {first}; no function verdict recorded; SDK receipt {}",
        receipt.display()
    ))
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
        if !run.status.success() {
            return Err(UorustError::Tool(format!(
                "lexlean {phase}: inconsistent successful receipt from failed process"
            )));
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
            "shared proof context {}:{}: {}: {}",
            diagnostic.path, diagnostic.line, diagnostic.code, diagnostic.message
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
    if out.is_empty() && d.path.ends_with("Behavior.lex.tex") {
        out.extend(crate::lex::declaration_at_line(behavior, d.line));
    }
    out
}

/// The axioms a `LLV7005` report says a declaration elaborated with.
fn observed(d: &Diagnostic) -> Option<Vec<String>> {
    if d.code != "LLV7005" {
        return None;
    }
    let (_, rest) = d.message.rsplit_once("observed [")?;
    let (list, _) = rest.split_once(']')?;
    Some(
        list.split(',')
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .map(str::to_string)
            .collect(),
    )
}

/// A retry may reuse a package only when every diagnostic is an
/// attributable, compatible policy observation of a declaration on trial.
fn policy_corrections(
    diagnostics: &[Diagnostic],
    behavior: &str,
    allowed: &BTreeSet<String>,
) -> Option<BTreeMap<String, Vec<String>>> {
    if diagnostics.is_empty() {
        return None;
    }
    let mut policies = BTreeMap::new();
    for d in diagnostics {
        if !d.path.ends_with("Behavior.lex.tex") {
            return None;
        }
        let axioms = observed(d)?;
        let names = named(d, behavior);
        if names.len() != 1 {
            return None;
        }
        let name = names.into_iter().next()?;
        if !allowed.contains(&name) {
            return None;
        }
        if policies.get(&name).is_some_and(|prior| prior != &axioms) {
            return None;
        }
        policies.insert(name, axioms);
    }
    Some(policies)
}

/// Exact package and catalogue for a policy-only retry.
struct PolicyRetry {
    trial: Trial,
    files: BTreeMap<String, Vec<u8>>,
    candidates: Vec<Trialled>,
}

/// Select only undecided candidates whose native dependencies are either
/// selected in the same batch or proved at their own original binding.
fn catalogue_selection(rows: &[Trialled], trial: &Trial, register: &Verdicts) -> Vec<Trialled> {
    let decision = |c: &Trialled| {
        register.matching(
            &c.kappa,
            &c.function,
            &c.digest,
            c.planned_binding.as_ref().map(|(model, _)| model.as_str()),
        )
    };
    let proved: BTreeSet<_> = rows
        .iter()
        .filter(|c| decision(c).is_some_and(|v| v.status == Decision::Proved))
        .map(|c| c.kappa.clone())
        .collect();
    let mut selected: BTreeSet<_> = rows
        .iter()
        .filter(|c| c.trial && trial.admits(&c.kappa) && decision(c).is_none())
        .map(|c| c.kappa.clone())
        .collect();
    loop {
        let blocked: Vec<_> = rows
            .iter()
            .filter(|c| {
                selected.contains(&c.kappa)
                    && c.dependencies
                        .iter()
                        .any(|d| !selected.contains(d) && !proved.contains(d))
            })
            .map(|c| c.kappa.clone())
            .collect();
        if blocked.is_empty() {
            break;
        }
        for key in blocked {
            selected.remove(&key);
        }
    }
    rows.iter()
        .cloned()
        .map(|mut c| {
            c.trial = selected.contains(&c.kappa);
            c
        })
        .collect()
}

/// A scoped verifier package and its exact candidate catalogue.
type ScopedTrial = (BTreeMap<String, Vec<u8>>, Vec<Trialled>);

/// The initial model is immutable. A cache slice can propose verifier work,
/// not admit it. A changed projection, refusal or ambiguous policy falls
/// back to the ordinary fresh-projection path.
fn catalogue_trial(
    catalogue: &BTreeMap<String, Vec<u8>>,
    rows: &[Trialled],
    trial: &Trial,
    register: &Verdicts,
    learned: &BTreeMap<String, BTreeMap<String, Vec<String>>>,
) -> Option<ScopedTrial> {
    let selected = catalogue_selection(rows, trial, register);
    let roots: Vec<_> = selected
        .iter()
        .filter(|c| c.trial)
        .flat_map(|c| c.decls.clone())
        .collect();
    if roots.is_empty() {
        return None;
    }
    let text = std::str::from_utf8(catalogue.get("src/Behavior.lex.tex")?).ok()?;
    let closure = crate::lex::rooted_proof_closure(text, &roots).ok()?;
    let mut policies = BTreeMap::new();
    for observations in learned.values() {
        for (name, policy) in observations {
            if closure.names.contains(name) {
                if policies.get(name).is_some_and(|prior| prior != policy) {
                    return None;
                }
                policies.insert(name.clone(), policy.clone());
            }
        }
    }
    let edited = crate::lex::with_axiom_policies(&closure.text, &policies).ok()?;
    let mut files = catalogue.clone();
    files.remove(CANDIDATES);
    files.insert("src/Behavior.lex.tex".into(), edited.into_bytes());
    Some((files, selected))
}

/// Scope a fresh projection once and keep its exact candidate identities.
fn scoped_trial(mut files: BTreeMap<String, Vec<u8>>) -> Result<ScopedTrial, UorustError> {
    let all = candidates(&files)?;
    let roots: Vec<String> = all
        .iter()
        .filter(|c| c.trial)
        .flat_map(|c| c.decls.clone())
        .collect();
    files.remove(CANDIDATES);
    if !roots.is_empty() {
        let module = files
            .get_mut("src/Behavior.lex.tex")
            .ok_or_else(|| UorustError::Tool("proof closure: missing Behavior module".into()))?;
        let input = std::str::from_utf8(module)
            .map_err(|_| UorustError::Tool("proof closure: Behavior is not UTF-8".into()))?;
        *module = crate::lex::proof_closure(input, &roots)?.into_bytes();
    }
    Ok((files, all))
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

/// Reduce a failed batch without separating recursive components or
/// changing dependency order. A single irreducible component has no split.
fn smaller_batches(
    graph: &BTreeMap<String, BTreeSet<String>>,
) -> Option<Vec<BTreeSet<String>>> {
    for budget in graph.len().div_ceil(2)..graph.len() {
        if let Ok(parts) = proof_batches(graph, budget) {
            return Some(parts);
        }
    }
    None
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
    summary.projections += 1;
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
    // A prior current-scheme row without a rooted observation may still
    // answer its exact full digest, but planning is not SDK evidence of
    // its original scoped input. Do not backfill a binding from today's
    // plan. When it actually needs redecision, the trial below can attach
    // a new binding and the register retains the original decision.
    let mut groups: VecDeque<Trial> = proof_batches(&trial_graph(&listed), maximum)?
        .into_iter()
        .map(Trial::Only)
        .collect();
    let mut retry: Option<PolicyRetry> = None;
    let mut seen_retries = BTreeSet::new();
    let mut catalogue_valid = true;
    let mut force_fresh = false;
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
        let (files, all, reused) = if let Some(cached) = retry.take() {
            if cached.trial != trial {
                return Err(UorustError::Tool(
                    "proof policy: retry changed trial identity".into(),
                ));
            }
            summary.projection_reuses += 1;
            (cached.files, cached.candidates, true)
        } else if let Some((files, all)) = (!force_fresh && catalogue_valid)
            .then(|| catalogue_trial(&catalogue, &listed, &trial, &register, &learned))
            .flatten()
        {
            summary.projection_reuses += 1;
            (files, all, true)
        } else {
            force_fresh = false;
            summary.projections += 1;
            let (files, all) = scoped_trial(crate::project_workspace(root, &opts)?)?;
            (files, all, false)
        };
        // Decisions outside this compiler-input selection are history the
        // register keeps (SB-24): admission still matches the digest, and
        // the frontier, not the register's row count, states eligibility.
        // Only a translation on trial, verifiable now with no decision of
        // its digest, replaces a decision; a caller blocked by a missing
        // callee is not on trial and keeps its record (SB-37).
        let on_trial: Vec<&Trialled> = all.iter().filter(|c| c.trial).collect();
        if on_trial.is_empty() {
            continue;
        }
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
        let actual = crate::lex::ProofModule::parse(&behavior)?;
        let bindings: BTreeMap<_, _> = on_trial
            .iter()
            .filter_map(|c| Some((c.kappa.clone(), verified_trial_binding(c, &actual)?)))
            .collect();
        let Some(diagnostics) = verify(scratch)? else {
            // A policy edit can change a rooted binding or canonical layout.
            // Never record the old planned identity on the strength of a
            // modified package. Reconcile against a fresh exact projection.
            let reconciled = if reused {
                summary.projections += 1;
                let (fresh, listed) = scoped_trial(crate::project_workspace(root, &opts)?)?;
                if fresh != files {
                    force_fresh = true;
                    groups.push_front(trial);
                    continue;
                }
                Some(listed)
            } else {
                None
            };
            let selected: Vec<&Trialled> = if let Some(listed) = &reconciled {
                listed.iter().filter(|c| c.trial).collect()
            } else {
                on_trial.clone()
            };
            if selected.len() != on_trial.len()
                || selected.iter().zip(&on_trial).any(|(a, b)| {
                    a.kappa != b.kappa
                        || a.function != b.function
                        || a.digest != b.digest
                        || a.decls != b.decls
                })
            {
                return Err(UorustError::Tool(
                    "proof policy: candidate identity changed during retry".into(),
                ));
            }
            for c in selected {
                register.record(
                    c.kappa.clone(),
                    Verdict {
                        model_context_sha256: verified_trial_binding(c, &actual),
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
        let allowed: BTreeSet<String> = on_trial.iter().flat_map(|c| c.decls.clone()).collect();
        let corrections = policy_corrections(&diagnostics, &behavior, &allowed);
        // A modified package is useful for discovering policy corrections,
        // but it cannot establish a refusal against a stale catalogue.
        // Reproject before attributing a non-policy failure.
        if reused && corrections.is_none() {
            // A verified SDK resource timeout proves nothing, even about
            // cached bytes. Reduce the work before the next fresh projection
            // rather than replaying the same oversized trial to its limit.
            if behavior_timeout(&diagnostics) {
                if let Some(parts) = smaller_batches(&trial_graph(&all)) {
                    for part in parts.into_iter().rev() {
                        groups.push_front(Trial::Only(part));
                    }
                    force_fresh = true;
                    continue;
                }
            }
            force_fresh = true;
            groups.push_front(trial);
            continue;
        }
        // A conflicting or malformed policy-only diagnostic must not be
        // converted to an ordinary semantic refusal.
        if !diagnostics.is_empty()
            && diagnostics.iter().all(|d| d.code == "LLV7005")
            && corrections.is_none()
        {
            return Err(inconclusive(
                &diagnostics,
                &scratch.join("uorust-proof-result.json"),
            ));
        }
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
                    } else if d.code != "LLV7005"
                        && register
                            .matching(
                                &c.kappa,
                                &c.function,
                                &c.digest,
                                bindings.get(&c.kappa).map(String::as_str),
                            )
                            .is_none()
                    {
                        let first = d.message.lines().next().unwrap_or_default();
                        register.record(
                            c.kappa.clone(),
                            Verdict {
                                model_context_sha256: bindings.get(&c.kappa).cloned(),
                                function: c.function.clone(),
                                digest: c.digest.clone(),
                                status: Decision::Refused(format!("{}: {first}", d.code)),
                                axioms: BTreeMap::new(),
                            },
                        );
                        summary.refused += 1;
                        catalogue_valid = false;
                        progress = true;
                    }
                }
            }
        }
        if progress {
            std::fs::write(verdicts, register.to_text()).map_err(|e| io(verdicts, e))?;
            if let Some(policies) = corrections {
                let edited = crate::lex::with_axiom_policies(&behavior, &policies)?;
                let identity = (
                    on_trial.iter().map(|c| c.kappa.clone()).collect::<Vec<_>>(),
                    crate::project::sha(edited.as_bytes()),
                );
                if edited == behavior || !seen_retries.insert(identity) {
                    return Err(inconclusive(
                        &diagnostics,
                        &scratch.join("uorust-proof-result.json"),
                    ));
                }
                let mut cached = files;
                cached.insert("src/Behavior.lex.tex".into(), edited.into_bytes());
                retry = Some(PolicyRetry {
                    trial: trial.clone(),
                    files: cached,
                    candidates: all,
                });
            }
            groups.push_front(trial);
            continue;
        }
        // Nothing attributed: split the trial by the smallest budget below
        // its size that keeps each recursive component whole, its parts in
        // dependency order. Splitting a component would leave a member's
        // undecided callee out of its trial and lose that work, so a trial
        // that is one component is refused whole (SB-09).
        if let Some(parts) = smaller_batches(&trial_graph(&all)) {
            for part in parts.into_iter().rev() {
                groups.push_front(Trial::Only(part));
            }
            continue;
        }
        // Nothing is attributed and the trial cannot be reduced: no function
        // verdict is recorded (SB-31). The decisions made so far stay written.
        return Err(inconclusive(
            &diagnostics,
            &scratch.join("uorust-proof-result.json"),
        ));
    }
    std::fs::write(verdicts, register.to_text()).map_err(|e| io(verdicts, e))?;
    Ok(summary)
}

/// Exact isolated qualification result. Neither result is a normal
/// function verdict; in particular a proved outcome with a failed
/// equivalence check does not authorize normal-return admission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutcomeQualification {
    /// Original source question's content-bound identity.
    pub source_kappa: String,
    /// Original function's source path in the candidate listing.
    pub source_function: String,
    /// Original native translation digest, distinct from the outcome identity.
    pub original_digest: String,
    /// Content-bound identity of the isolated outcome candidate.
    pub identity: String,
    /// SHA-256 of the scoped outcome Behavior module submitted for proof.
    pub outcome_input_sha256: String,
    /// SHA-256 of the scoped original-interface equivalence Behavior module.
    pub equivalence_input_sha256: String,
    /// SHA-256 of the ordered path and file-digest manifest of the outcome project.
    pub outcome_project_sha256: String,
    /// SHA-256 of the ordered path and file-digest manifest of the equivalence project.
    pub equivalence_project_sha256: String,
    /// SHA-256 of the outcome verifier's recorded result bytes.
    pub outcome_receipt_sha256: String,
    /// SHA-256 of the equivalence verifier's recorded result bytes.
    pub equivalence_receipt_sha256: String,
    /// Whether isolated outcome verification succeeded without a proof failure.
    pub outcome_proved: bool,
    /// Whether isolated equivalence verification succeeded without a proof failure.
    pub equivalence_proved: bool,
}

/// Explicitly qualify one computed outcome and its original-interface
/// conversion in two independent scratch projects. Does not mutate the
/// verdict register, lift frontier, or ordinary proof campaign.
pub fn qualify_outcome(
    root: &Path,
    options: &Options,
    dumps: &Path,
    verdicts: &Path,
    scratch: &Path,
    source_kappa: &str,
) -> Result<OutcomeQualification, UorustError> {
    let bad = |reason: &str| UorustError::Tool(format!("outcome qualification: {reason}"));
    if !super::verdict::valid_sha256(source_kappa) {
        return Err(bad("invalid original question identity"));
    }
    let register = Verdicts::read(verdicts)?;
    let mut files = crate::project_workspace(
        root,
        &Options {
            mir: Some(MirOptions {
                dumps: dumps.to_path_buf(),
                verdicts: register,
                trial: Trial::Outcome(source_kappa.to_string()),
                learned: BTreeMap::new(),
            }),
            ..options.clone()
        },
    )?;
    let listing = files
        .remove(CANDIDATES)
        .ok_or_else(|| bad("missing isolated candidate listing"))?;
    let text = std::str::from_utf8(&listing).map_err(|_| bad("candidate listing is not UTF-8"))?;
    let doc: toml::Value = toml::from_str(text).map_err(|_| bad("malformed candidate listing"))?;
    let rows = doc
        .get("outcome_candidate")
        .and_then(toml::Value::as_array)
        .ok_or_else(|| bad("no eligible direct outcome candidate"))?;
    let [candidate] = rows.as_slice() else {
        return Err(bad("ambiguous outcome candidate"));
    };
    let field = |key: &str| {
        candidate
            .get(key)
            .and_then(toml::Value::as_str)
            .ok_or_else(|| bad("incomplete outcome candidate"))
    };
    if field("source_kappa")? != source_kappa {
        return Err(bad("candidate question mismatch"));
    }
    let identity = field("identity")?;
    if !super::verdict::valid_sha256(identity) {
        return Err(bad("invalid outcome identity"));
    }
    let input = |kind: &str| -> Result<(&str, String), UorustError> {
        let text = field(&format!("{kind}_input"))?;
        let digest = field(&format!("{kind}_input_sha256"))?;
        if crate::project::sha(text.as_bytes()) != digest {
            return Err(bad("scoped proof bytes differ from candidate binding"));
        }
        Ok((text, digest.to_string()))
    };
    let (outcome, outcome_input_sha256) = input("outcome")?;
    let (equivalence, equivalence_input_sha256) = input("equivalence")?;
    // Never reuse the ordinary prover's destructive scratch replacement
    // against existing outcome directories or symlinks.
    std::fs::create_dir_all(scratch).map_err(|e| io(scratch, e))?;
    for kind in ["outcome", "equivalence"] {
        let dir = scratch.join(kind);
        std::fs::create_dir(&dir).map_err(|e| io(&dir, e))?;
    }
    let run = |kind: &str, input: &str| -> Result<(bool, String, String), UorustError> {
        let mut isolated = files.clone();
        isolated.insert("src/Behavior.lex.tex".into(), input.as_bytes().to_vec());
        // Ordered path and content digest pairs bind every submitted
        // project file, including SDK assets and project configuration.
        let manifest: Vec<_> = isolated
            .iter()
            .map(|(path, bytes)| (path, crate::project::sha(bytes)))
            .collect();
        let project_sha256 =
            crate::project::sha(serde_json::json!(manifest).to_string().as_bytes());
        let dir = scratch.join(kind);
        crate::write(&dir, &isolated)?;
        let submitted = dir.join("src/Behavior.lex.tex");
        if std::fs::read(&submitted).map_err(|e| io(&submitted, e))? != input.as_bytes() {
            return Err(bad("submitted scoped module differs from its binding"));
        }
        let proved = verify(&dir)?.is_none();
        let receipt = dir.join("uorust-proof-result.json");
        let receipt_sha256 =
            crate::project::sha(&std::fs::read(&receipt).map_err(|e| io(&receipt, e))?);
        Ok((proved, project_sha256, receipt_sha256))
    };
    let (outcome_proved, outcome_project_sha256, outcome_receipt_sha256) = run("outcome", outcome)?;
    let (equivalence_proved, equivalence_project_sha256, equivalence_receipt_sha256) =
        run("equivalence", equivalence)?;
    Ok(OutcomeQualification {
        source_kappa: source_kappa.into(),
        source_function: field("source_function")?.into(),
        original_digest: field("original_digest")?.into(),
        identity: identity.into(),
        outcome_input_sha256,
        equivalence_input_sha256,
        outcome_project_sha256,
        equivalence_project_sha256,
        outcome_receipt_sha256,
        equivalence_receipt_sha256,
        outcome_proved,
        equivalence_proved,
    })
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
    #[test]
    fn catalogue_batch_selection_requires_proved_dependencies_sb_94() {
        let mk = |key: &str, deps: &[&str]| Trialled {
            kappa: key.into(),
            function: key.into(),
            digest: format!(
                "{}:{}",
                super::super::verdict::DIGEST_SCHEME,
                "a".repeat(64)
            ),
            planned_binding: None,
            trial: true,
            decls: vec![key.into()],
            dependencies: deps.iter().map(|d| d.to_string()).collect(),
        };
        let rows = vec![
            mk("leaf", &[]),
            mk("root", &["leaf"]),
            mk("independent", &[]),
        ];
        let trial = Trial::Only(BTreeSet::from(["root".into(), "independent".into()]));
        let mut register = Verdicts::default();
        let select = |register: &Verdicts| {
            catalogue_selection(&rows, &trial, register)
                .iter()
                .filter(|c| c.trial)
                .map(|c| c.kappa.clone())
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(select(&register), BTreeSet::from(["independent".into()]));
        register.record(
            "leaf".into(),
            Verdict {
                function: "leaf".into(),
                digest: rows[0].digest.clone(),
                model_context_sha256: None,
                status: Decision::Proved,
                axioms: BTreeMap::new(),
            },
        );
        assert_eq!(
            select(&register),
            BTreeSet::from(["root".into(), "independent".into()])
        );
        register.rows.get_mut("leaf").unwrap().status = Decision::Refused("no".into());
        assert_eq!(select(&register), BTreeSet::from(["independent".into()]));
    }

    #[test]
    fn policy_retry_requires_every_diagnostic_to_be_attributed_sb_62() {
        let behavior = r#"\begin{semanticmodule}
definition{name: root, result: Nat, body: 1}
\end{semanticmodule}"#;
        let policy = Diagnostic {
            code: "LLV7005".into(),
            message: "observed [propext]".into(),
            path: "src/Behavior.lex.tex".into(),
            line: 2,
        };
        let allowed = BTreeSet::from(["root".into()]);
        let expected = BTreeMap::from([("root".into(), vec!["propext".into()])]);
        assert_eq!(
            policy_corrections(std::slice::from_ref(&policy), behavior, &allowed),
            Some(expected)
        );
        let mut unknown = policy.clone();
        unknown.line = 9;
        assert!(policy_corrections(&[policy.clone(), unknown], behavior, &allowed).is_none());
        let mut wrong = policy.clone();
        wrong.code = "LLV7001".into();
        assert!(policy_corrections(&[policy.clone(), wrong], behavior, &allowed).is_none());
        let mut conflict = policy.clone();
        conflict.message = "observed [Quot.sound]".into();
        assert!(policy_corrections(&[policy.clone(), conflict], behavior, &allowed).is_none());
        let mut malformed = policy.clone();
        malformed.message = "missing policy".into();
        assert!(policy_corrections(&[malformed], behavior, &allowed).is_none());
    }

    use super::*;

    #[test]
    fn planned_binding_requires_exact_actual_trial_bytes_sb_46() {
        let source = r"\begin{semanticmodule}
definition{name: helper, result: Nat, body: 1}
definition{name: root, result: Nat, body: helper}
definition{name: unrelated, result: Nat, body: 2}
\end{semanticmodule}";
        let roots = vec!["root".into()];
        let closure = crate::lex::ProofModule::parse(source)
            .unwrap()
            .closure(&roots)
            .unwrap();
        let model = "a".repeat(64);
        let mut candidate = Trialled {
            kappa: "key".into(),
            function: "c::root".into(),
            digest: "digest".into(),
            planned_binding: Some((model.clone(), crate::project::sha(closure.text.as_bytes()))),
            trial: true,
            decls: roots,
            dependencies: BTreeSet::new(),
        };
        let actual = crate::lex::ProofModule::parse(&closure.text).unwrap();
        assert_eq!(
            verified_trial_binding(&candidate, &actual),
            Some(model.clone())
        );
        let unrelated = source.replace("body: 2", "body: 3");
        let actual = crate::lex::ProofModule::parse(&unrelated).unwrap();
        assert_eq!(verified_trial_binding(&candidate, &actual), Some(model));
        let changed = source.replace("body: 1", "body: 4");
        let actual = crate::lex::ProofModule::parse(&changed).unwrap();
        assert!(verified_trial_binding(&candidate, &actual).is_none());
        candidate.planned_binding = None;
        assert!(verified_trial_binding(&candidate, &actual).is_none());
    }

    #[test]
    fn candidate_bindings_reject_missing_or_malformed_pairs_sb_46() {
        let base = "spec = \"uorust/mir-candidates/1\"\n[[candidate]]\nkappa = \"key\"\nfunction = \"f\"\ndigest = \"d\"\ntrial = true\ndecls = [\"root\"]\ndependencies = []\n";
        let read = |suffix: &str| {
            candidates(&BTreeMap::from([(
                CANDIDATES.into(),
                format!("{base}{suffix}").into_bytes(),
            )]))
        };
        assert!(read("").unwrap()[0].planned_binding.is_none());
        let model = "a".repeat(64);
        let closure = "b".repeat(64);
        assert!(read(&format!("planned_model_context_sha256 = \"{model}\"\n")).is_err());
        assert!(read(&format!(
            "planned_model_context_sha256 = 7\nplanned_proof_closure_sha256 = \"{closure}\"\n"
        ))
        .is_err());
        assert!(read(&format!(
            "planned_model_context_sha256 = \"{model}\"\nplanned_proof_closure_sha256 = \"bad\"\n"
        ))
        .is_err());
        let rows = read(&format!("planned_model_context_sha256 = \"{model}\"\nplanned_proof_closure_sha256 = \"{closure}\"\n")).unwrap();
        assert_eq!(rows[0].planned_binding, Some((model, closure)));
    }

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
    fn behavior_timeout_reduces_only_splittable_dependency_batches() {
        let timeout = Diagnostic {
            code: "LLS8002".into(),
            message: "child_timeout_ms exceeded by `lean` in phase Uorust.Behavior: configured 300000, observed 300005 ms".into(),
            path: "lexlean.toml".into(),
            line: 1,
        };
        assert!(behavior_timeout(std::slice::from_ref(&timeout)));
        assert!(!shared_context_error(&timeout));
        let prelude = Diagnostic {
            message: timeout.message.replace("Uorust.Behavior", "Uorust.Prelude"),
            ..timeout.clone()
        };
        assert!(!behavior_timeout(std::slice::from_ref(&prelude)));
        let semantic = Diagnostic {
            code: "LLV7002".into(),
            ..timeout.clone()
        };
        assert!(!behavior_timeout(std::slice::from_ref(&semantic)));
        assert!(!behavior_timeout(&[timeout, semantic]));
        assert!(!behavior_timeout(&[]));

        let graph = BTreeMap::from([
            ("a".to_string(), BTreeSet::new()),
            ("b".to_string(), BTreeSet::from(["a".into()])),
            ("c".to_string(), BTreeSet::from(["d".into()])),
            ("d".to_string(), BTreeSet::from(["c".into()])),
        ]);
        let batches = smaller_batches(&graph).unwrap();
        assert_eq!(
            batches,
            vec![
                BTreeSet::from(["a".into(), "b".into()]),
                BTreeSet::from(["c".into(), "d".into()]),
            ]
        );
        let cycle = BTreeMap::from([
            ("c".to_string(), BTreeSet::from(["d".into()])),
            ("d".to_string(), BTreeSet::from(["c".into()])),
        ]);
        assert!(smaller_batches(&cycle).is_none());
        assert!(smaller_batches(&BTreeMap::new()).is_none());
    }

    #[test]
    fn an_unattributed_failure_records_no_function_verdict_sb_31() {
        let receipt = Path::new("trial/uorust-proof-result.json");
        let named = Diagnostic {
            code: "LLV7001".into(),
            message: "omega failed".into(),
            path: "src/Behavior.lex.tex".into(),
            line: 3,
        };
        let UorustError::Tool(message) = inconclusive(&[named], receipt) else {
            panic!("an unattributed failure is a tool error, not a verdict");
        };
        assert!(message.starts_with("inconclusive native proof: LLV7001: omega failed;"));
        assert!(message.contains("no function verdict recorded"));
        assert!(message.contains("uorust-proof-result.json"));
        let UorustError::Tool(message) = inconclusive(&[], receipt) else {
            panic!("no diagnostic is a tool error, not a verdict");
        };
        assert!(message.contains("the verifier failed without a diagnostic"));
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
        let behavior = "\\begin{semanticmodule}\ndefinition{\n  name: a,\n  body: 1\n}\n\ntheorem{\n  name: b,\n  statement: (1 = 1)\n}\n\\end{semanticmodule}\n";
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
        assert_eq!(
            named(
                &Diagnostic {
                    line: 2,
                    ..at.clone()
                },
                behavior
            ),
            ["a"]
        );
        for line in [1, 6, 11, 12] {
            assert!(named(&Diagnostic { line, ..at.clone() }, behavior).is_empty());
        }
        let flat = "\\begin{semanticmodule}\ndefinition{name: flat, result: Bool, body: true}\n\\end{semanticmodule}";
        assert_eq!(named(&Diagnostic { line: 2, ..at }, flat), ["flat"]);
    }
}
