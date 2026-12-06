//! The verdict register: what the verifier decided for each translation.
//!
//! A translation is a candidate until `lexlean verify` has elaborated its
//! definitions and proved its theorems (the obligations of its asserts,
//! panics and arithmetic, and the decrease of each loop's measure). The
//! register keeps, by the κ of the Rust function and the SHA-256 of the
//! translation's text, whether it was proved, or refused and why, and the
//! exact axioms each declaration elaborated with as the verifier observed
//! them. A projection admits a translation only on a `proved` row of the same
//! digest, so the gate never meets an obligation that did not discharge, and
//! a translation that changes is a new question. `uorust prove` writes it.

use std::collections::BTreeMap;
use std::path::Path;

use crate::error::io;
use crate::UorustError;

/// The register's schema.
pub const SCHEMA: &str = "uorust/verdicts/1";

/// The digest scheme native translations are bound under now (SB-30): the
/// digest is `<scheme>:<SHA-256>` of a canonical document of the shared
/// proof context (source, type schemas, bundled assets, the pinned SDK lock
/// and limits, and the proof strategy) and of the translation's native
/// dependency closure. A digest without the prefix is the legacy scheme, the
/// bare SHA-256 of the translation's own text.
pub const DIGEST_SCHEME: &str = "uorust/native-proof-digest/2";

/// The version of the scheme a digest was made under: 2 for a digest of
/// [`DIGEST_SCHEME`], 1 for the legacy bare digest. A digest is never read
/// as another version's.
pub fn digest_version(digest: &str) -> u32 {
    match digest.strip_prefix(DIGEST_SCHEME) {
        Some(rest) if rest.starts_with(':') => 2,
        _ => 1,
    }
}

/// What the verifier decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Every declaration elaborated and every theorem was proved.
    Proved,
    /// The verifier refused it: the diagnostic code and message.
    Refused(String),
}

/// One translation's verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    /// The Rust function's path.
    pub function: String,
    /// The SHA-256 of the translation's text.
    pub digest: String,
    /// Producer identity of the reached proof model (SB-46), not an SDK verdict.
    pub model_context_sha256: Option<String>,
    /// The decision.
    pub status: Decision,
    /// The axioms each declaration elaborated with, where the verifier
    /// reported them.
    pub axioms: BTreeMap<String, Vec<String>>,
}

impl Verdict {
    /// Whether this decision answers the translation of `digest`: the same
    /// scheme version and the same digest. A decision made under another
    /// digest scheme or proof context is evidence of its own time, never a
    /// decision of this translation.
    pub fn binds(&self, digest: &str) -> bool {
        digest_version(&self.digest) == digest_version(digest) && self.digest == digest
    }

    /// Match current-scheme observations only. Missing context must not
    /// bypass a recorded rooted binding. The caller supplies an identity
    /// derived from the actual reachable proof input.
    pub fn matches_rooted(&self, digest: &str, model: Option<&str>) -> bool {
        if !current_digest(&self.digest)
            || !current_digest(digest)
            || model.is_some_and(|value| !valid_sha256(value))
        {
            return false;
        }
        match (self.model_context_sha256.as_deref(), model) {
            (Some(original), Some(current)) => {
                valid_sha256(original) && valid_sha256(current) && original == current
            }
            (None, _) => self.binds(digest),
            (Some(_), None) => false,
        }
    }

    /// Test-only observation constructor: exercise the matching invariant.
    /// Production binds a model only with the actual scoped SDK decision,
    /// not by retroactively upgrading an unbound historical record.
    #[cfg(test)]
    fn observe_rooted(&mut self, digest: &str, model: &str) -> bool {
        if self.model_context_sha256.is_some()
            || !current_digest(digest)
            || !self.binds(digest)
            || !valid_sha256(model)
        {
            return false;
        }
        self.model_context_sha256 = Some(model.to_string());
        true
    }
}

pub(crate) fn valid_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn current_digest(value: &str) -> bool {
    value
        .strip_prefix(DIGEST_SCHEME)
        .and_then(|rest| rest.strip_prefix(':'))
        .is_some_and(valid_sha256)
}

/// Every verdict, by the κ of its function.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Verdicts {
    /// Recorded decisions by κ, including functions outside the current
    /// compiler-input selection. Admission always matches the translation
    /// digest; the frontier, not this record's row count, states which
    /// functions are lifted now.
    pub rows: BTreeMap<String, Verdict>,
    /// Decisions a later digest of the same function replaced, by κ, kept
    /// as written under their own digest and scheme: history for the
    /// reader, reusable only at the original compatible binding (SB-52). A row of the legacy scheme is kept here,
    /// not reinterpreted, when its function is decided again.
    pub history: Vec<(String, Verdict)>,
}

impl Verdicts {
    /// Resolve an original verifier observation at its exact question and
    /// compatible current-scheme binding. An active exact decision takes
    /// precedence; disagreeing historical observations require redecision.
    pub(crate) fn matching(
        &self,
        kappa: &str,
        function: &str,
        digest: &str,
        context: Option<&str>,
    ) -> Option<&Verdict> {
        let matches = |v: &Verdict| v.function == function && v.matches_rooted(digest, context);
        if let Some(active) = self.rows.get(kappa).filter(|v| matches(v)) {
            return Some(active);
        }
        let mut prior = self
            .history
            .iter()
            .filter(|(key, v)| key == kappa && matches(v))
            .map(|(_, v)| v);
        let first = prior.next()?;
        prior
            .all(|v| v.status == first.status && v.axioms == first.axioms)
            .then_some(first)
    }

    /// A representation selector is stricter than ordinary rooted reuse:
    /// it requires both the current full digest and the exact rooted model.
    /// A historical decision can select the pair after the alternate is proved,
    /// but conflicting exact observations cannot select it.
    pub(crate) fn exact_rooted(
        &self,
        kappa: &str,
        function: &str,
        digest: &str,
        context: &str,
    ) -> Option<&Verdict> {
        let matches = |v: &Verdict| {
            v.function == function
                && v.binds(digest)
                && v.model_context_sha256.as_deref() == Some(context)
                && v.matches_rooted(digest, Some(context))
        };
        if let Some(active) = self.rows.get(kappa).filter(|v| matches(v)) {
            return Some(active);
        }
        let mut prior = self
            .history
            .iter()
            .filter(|(key, v)| key == kappa && matches(v))
            .map(|(_, v)| v);
        let first = prior.next()?;
        prior
            .all(|v| v.status == first.status && v.axioms == first.axioms)
            .then_some(first)
    }

    /// Read the register at `path`; an absent file is an empty register.
    pub fn read(path: &Path) -> Result<Verdicts, UorustError> {
        if !path.is_file() {
            return Ok(Verdicts::default());
        }
        let text = std::fs::read_to_string(path).map_err(|e| io(path, e))?;
        Self::parse(path, &text)
    }

    /// Move to the history every decision of a function that is decided
    /// again under another digest: `live` gives each such function's current
    /// digest by κ. A decision of the digest stays a decision, and one of
    /// no function in `live` stays where it is. Nothing is dropped, so the
    /// evidence of an earlier digest scheme stays readable (SB-30).
    pub fn retire(&mut self, live: &BTreeMap<&str, &str>) {
        let stale: Vec<String> = self
            .rows
            .iter()
            .filter(|(k, v)| live.get(k.as_str()).is_some_and(|digest| !v.binds(digest)))
            .map(|(k, _)| k.clone())
            .collect();
        for kappa in stale {
            if let Some(old) = self.rows.remove(&kappa) {
                let entry = (kappa, old);
                if !self.history.contains(&entry) {
                    self.history.push(entry);
                }
            }
        }
    }

    /// Preserve any replaced decision, including one whose full digest is
    /// unchanged but whose rooted binding differs. Only actual verifier
    /// results may be passed here; history preserves exact original observations.
    pub fn record(&mut self, kappa: String, verdict: Verdict) {
        if let Some(old) = self.rows.insert(kappa.clone(), verdict.clone()) {
            if old != verdict {
                let entry = (kappa, old);
                if !self.history.contains(&entry) {
                    self.history.push(entry);
                }
            }
        }
    }

    /// Parse a register's text.
    pub fn parse(path: &Path, text: &str) -> Result<Verdicts, UorustError> {
        let bad = |reason: String| UorustError::Malformed {
            path: path.to_path_buf(),
            reason,
        };
        let doc: toml::Value = toml::from_str(text).map_err(|e| bad(format!("{e}")))?;
        let mut out = Verdicts::default();
        let read = |row: &toml::Value| -> Result<(String, Verdict), UorustError> {
            let field = |name: &str| {
                row.get(name)
                    .and_then(toml::Value::as_str)
                    .map(str::to_string)
                    .ok_or_else(|| bad(format!("a verdict without {name}")))
            };
            let status = match field("status")?.as_str() {
                "proved" => Decision::Proved,
                "refused" => Decision::Refused(field("cause")?),
                other => return Err(bad(format!("a verdict of status {other}"))),
            };
            let digest = field("digest")?;
            let model_context_sha256 = row
                .get("model_context_sha256")
                .map(|value| {
                    let value = value
                        .as_str()
                        .ok_or_else(|| bad("a model context binding is not a string".into()))?;
                    if !valid_sha256(value) || !current_digest(&digest) {
                        return Err(bad("invalid rooted model binding or digest scheme".into()));
                    }
                    Ok(value.to_string())
                })
                .transpose()?;
            let mut axioms = BTreeMap::new();
            if let Some(value) = row.get("axioms") {
                let table = value
                    .as_table()
                    .ok_or_else(|| bad("axioms are not a table".into()))?;
                for (decl, list) in table {
                    let list = list
                        .as_array()
                        .ok_or_else(|| bad(format!("axioms of {decl} are not a list")))?;
                    axioms.insert(
                        decl.clone(),
                        list.iter()
                            .map(|item| {
                                item.as_str()
                                    .map(str::to_string)
                                    .ok_or_else(|| bad(format!("axiom of {decl} is not a string")))
                            })
                            .collect::<Result<Vec<_>, UorustError>>()?,
                    );
                }
            }
            Ok((
                field("kappa")?,
                Verdict {
                    function: field("function")?,
                    digest,
                    model_context_sha256,
                    status,
                    axioms,
                },
            ))
        };
        let active = doc
            .get("verdict")
            .map(|value| {
                value
                    .as_array()
                    .ok_or_else(|| bad("active verdicts are not an array".into()))
            })
            .transpose()?;
        for row in active.into_iter().flatten() {
            let (kappa, verdict) = read(row)?;
            if out.rows.insert(kappa.clone(), verdict).is_some() {
                return Err(bad(format!("duplicate active verdict for {kappa}")));
            }
        }
        if let Some(history) = doc.get("superseded") {
            let rows = history
                .as_array()
                .ok_or_else(|| bad("superseded verdicts are not an array".into()))?;
            for row in rows {
                out.history.push(read(row)?);
            }
        }
        Ok(out)
    }

    /// The register's text: rows by κ, the same bytes for the same rows.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "# The verdict register of the MIR path, written by `uorust prove`: for each\n\
             # translated function (by the κ of its question and the SHA-256 of its\n\
             # translation), whether `lexlean verify` proved every theorem of the\n\
             # translation, and the axioms each declaration elaborated with. A\n\
             # projection admits a translation only on a proved row of its digest.\n\n\
             spec = \"{SCHEMA}\"\n"
        );
        for (kappa, v) in &self.rows {
            row_text(&mut out, "verdict", kappa, v);
        }
        for (kappa, v) in &self.history {
            row_text(&mut out, "superseded", kappa, v);
        }
        out
    }
}

/// One decision as a table of `table`: the same bytes for the same row.
fn row_text(out: &mut String, table: &str, kappa: &str, v: &Verdict) {
    out.push_str(&format!(
        "\n[[{table}]]\nkappa = {}\nfunction = {}\ndigest = {}\n",
        verdict_quoted(kappa),
        verdict_quoted(&v.function),
        verdict_quoted(&v.digest)
    ));
    if let Some(model) = &v.model_context_sha256 {
        out.push_str(&format!(
            "model_context_sha256 = {}\n",
            verdict_quoted(model)
        ));
    }
    match &v.status {
        Decision::Proved => out.push_str("status = \"proved\"\n"),
        Decision::Refused(cause) => {
            out.push_str(&format!(
                "status = \"refused\"\ncause = {}\n",
                verdict_quoted(cause)
            ));
        }
    }
    if !v.axioms.is_empty() {
        let parts: Vec<String> = v
            .axioms
            .iter()
            .map(|(d, list)| {
                let items: Vec<String> = list.iter().map(|a| verdict_quoted(a)).collect();
                format!("{d} = [{}]", items.join(", "))
            })
            .collect();
        out.push_str(&format!("axioms = {{ {} }}\n", parts.join(", ")));
    }
}

fn verdict_quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooted_observation_cannot_rebind_or_migrate_an_older_scheme_sb_46() {
        let original = format!("{DIGEST_SCHEME}:{}", "a".repeat(64));
        let changed = format!("{DIGEST_SCHEME}:{}", "b".repeat(64));
        let rooted = "c".repeat(64);
        let mut verdict = row(&original, Decision::Refused("original diagnostic".into()));
        let unchanged = verdict.clone();
        assert!(!verdict.observe_rooted(&changed, &rooted));
        assert!(!verdict.observe_rooted(&original, "bad"));
        assert_eq!(verdict, unchanged);
        assert!(verdict.observe_rooted(&original, &rooted));
        assert!(!verdict.observe_rooted(&original, &"d".repeat(64)));
        assert_eq!(verdict.digest, unchanged.digest);
        assert_eq!(verdict.status, unchanged.status);
        assert_eq!(verdict.axioms, unchanged.axioms);
        assert!(verdict.matches_rooted(&changed, Some(&rooted)));
        assert!(!verdict.matches_rooted(&original, Some(&"d".repeat(64))));
        assert!(!verdict.matches_rooted(&original, None));
        let mut legacy = row(&"a".repeat(64), Decision::Proved);
        assert!(!legacy.observe_rooted(&"a".repeat(64), &rooted));
        assert!(!legacy.matches_rooted(&changed, Some(&rooted)));
        let mut register = Verdicts::default();
        register.rows.insert("key".into(), verdict.clone());
        register.history.push(("old".into(), verdict));
        let text = register.to_text();
        assert_eq!(
            Verdicts::parse(Path::new("v.toml"), &text).unwrap(),
            register
        );
        assert!(Verdicts::parse(Path::new("v.toml"), &text.replace(&rooted, "invalid")).is_err());
    }

    #[test]
    fn an_unbound_current_decision_remains_exact_only_sb_46() {
        let digest = format!("{DIGEST_SCHEME}:{}", "a".repeat(64));
        let changed = format!("{DIGEST_SCHEME}:{}", "b".repeat(64));
        let model = "c".repeat(64);
        for decision in [Decision::Proved, Decision::Refused("original".into())] {
            let original = row(&digest, decision);
            assert!(original.matches_rooted(&digest, Some(&model)));
            assert!(original.matches_rooted(&digest, None));
            assert!(!original.matches_rooted(&changed, Some(&model)));
            assert!(original.model_context_sha256.is_none());
            let mut register = Verdicts::default();
            register.record("key".into(), original);
            let text = register.to_text();
            assert!(!text.contains("model_context_sha256"));
            let parsed = Verdicts::parse(Path::new("v.toml"), &text).unwrap();
            assert_eq!(parsed.to_text(), text);
        }
    }

    #[test]
    fn rooted_replacement_preserves_history_at_the_same_digest_sb_46() {
        let digest = format!("{DIGEST_SCHEME}:{}", "a".repeat(64));
        let mut original = row(&digest, Decision::Proved);
        original
            .axioms
            .insert("root".into(), vec!["propext".into()]);
        assert!(!original.matches_rooted(&digest, Some("bad")));
        assert!(original.observe_rooted(&digest, &"b".repeat(64)));
        let mut replacement = row(&digest, Decision::Refused("new diagnostic".into()));
        assert!(replacement.observe_rooted(&digest, &"c".repeat(64)));
        let mut register = Verdicts::default();
        register.record("key".into(), original.clone());
        register.record("key".into(), replacement.clone());
        register.record("key".into(), replacement);
        assert_eq!(register.history, [("key".into(), original)]);
        let text = register.to_text();
        assert_eq!(
            Verdicts::parse(Path::new("v.toml"), &text).unwrap(),
            register
        );
        assert!(
            Verdicts::parse(Path::new("v.toml"), &text.replace(&digest, &"a".repeat(64))).is_err()
        );
    }

    #[test]
    fn prior_contexts_replay_intact_and_ambiguity_fails_closed_sb_52() {
        let a = format!("{DIGEST_SCHEME}:{}", "a".repeat(64));
        let b = format!("{DIGEST_SCHEME}:{}", "b".repeat(64));
        let c = "c".repeat(64);
        let d = "d".repeat(64);
        let mut first = row(&a, Decision::Proved);
        first.model_context_sha256 = Some(c.clone());
        first.axioms.insert("root".into(), vec!["propext".into()]);
        let mut second = row(&b, Decision::Refused("original refusal".into()));
        second.model_context_sha256 = Some(d.clone());
        let mut register = Verdicts::default();
        register.record("key".into(), first.clone());
        register.record("key".into(), second.clone());
        let bytes = register.to_text();
        let mut register = Verdicts::parse(Path::new("v.toml"), &bytes).unwrap();
        for _ in 0..4 {
            assert_eq!(register.matching("key", "c::f", &a, Some(&c)), Some(&first));
            assert_eq!(
                register.matching("key", "c::f", &b, Some(&d)),
                Some(&second)
            );
        }
        assert_eq!(register.to_text(), bytes);
        assert!(register.matching("key", "other::f", &a, Some(&c)).is_none());
        assert!(register.matching("key", "c::f", &a, None).is_none());
        assert!(register
            .matching("key", "c::f", &a, Some(&"e".repeat(64)))
            .is_none());
        let mut conflict = first.clone();
        conflict.status = Decision::Refused("conflict".into());
        register.history.push(("key".into(), conflict));
        assert!(register.matching("key", "c::f", &a, Some(&c)).is_none());
        assert_eq!(
            register.matching("key", "c::f", &b, Some(&d)),
            Some(&second)
        );
        register
            .history
            .push(("key".into(), row(&"a".repeat(64), Decision::Proved)));
        assert!(register
            .matching("key", "c::f", &a, Some(&"e".repeat(64)))
            .is_none());
    }

    #[test]
    fn verdicts_round_trip() {
        let mut v = Verdicts::default();
        v.rows.insert(
            "k1".into(),
            Verdict {
                model_context_sha256: None,
                function: "c::f".into(),
                digest: "d".into(),
                status: Decision::Proved,
                axioms: [("holds_f_0".to_string(), vec!["propext".to_string()])]
                    .into_iter()
                    .collect(),
            },
        );
        v.rows.insert(
            "k2".into(),
            Verdict {
                model_context_sha256: None,
                function: "c::g".into(),
                digest: "e".into(),
                status: Decision::Refused("LLV7001: \"omega\" failed".into()),
                axioms: BTreeMap::new(),
            },
        );
        let text = v.to_text();
        assert_eq!(Verdicts::parse(Path::new("v.toml"), &text).unwrap(), v);
    }

    fn row(digest: &str, status: Decision) -> Verdict {
        Verdict {
            model_context_sha256: None,
            function: "c::f".into(),
            digest: digest.into(),
            status,
            axioms: BTreeMap::new(),
        }
    }

    #[test]
    fn malformed_active_and_axiom_evidence_are_refused_sb_30() {
        let path = Path::new("v.toml");
        assert!(Verdicts::parse(path, "spec = \"uorust/verdicts/1\"\nverdict = true\n").is_err());
        let row = "spec = \"uorust/verdicts/1\"\n[[verdict]]\nkappa = \"k\"\nfunction = \"f\"\ndigest = \"d\"\nstatus = \"proved\"\n";
        for malformed in ["axioms = true", "axioms = { f = [1] }"] {
            assert!(Verdicts::parse(path, &format!("{row}{malformed}\n")).is_err());
        }
        let malformed = format!("{row}axioms = {{ f = [\"propext\", 1] }}\n");
        assert!(matches!(
            Verdicts::parse(path, &malformed),
            Err(UorustError::Malformed { path: at, reason })
                if at == path && reason == "axiom of f is not a string"
        ));
    }

    #[test]
    fn malformed_history_and_duplicate_active_rows_are_refused_sb_30() {
        let mut register = Verdicts::default();
        register.rows.insert("k".into(), row("d", Decision::Proved));
        let text = register.to_text();
        let active = text.split_once("[[verdict]]").expect("active table").1;
        assert!(
            Verdicts::parse(Path::new("v.toml"), &format!("{text}\n[[verdict]]{active}")).is_err()
        );
        assert!(Verdicts::parse(
            Path::new("v.toml"),
            "spec = \"uorust/verdicts/1\"\nsuperseded = true\n"
        )
        .is_err());
    }

    #[test]
    fn a_legacy_digest_is_version_one_and_never_binds_a_current_one_sb_30() {
        let legacy = "ab".repeat(32);
        let current = format!("{DIGEST_SCHEME}:{}", "ab".repeat(32));
        assert_eq!(digest_version(&legacy), 1);
        assert_eq!(digest_version(&current), 2);
        assert_eq!(digest_version(&format!("{DIGEST_SCHEME}x")), 1);
        let old = row(&legacy, Decision::Proved);
        // The same hex under another scheme is another digest.
        assert!(old.binds(&legacy));
        assert!(!old.binds(&current));
        assert!(!row(&current, Decision::Proved).binds(&legacy));
        // Reading and writing a legacy register changes no byte.
        let mut v = Verdicts::default();
        v.rows.insert("k".into(), old);
        let text = v.to_text();
        assert!(!text.contains("superseded"));
        let read = Verdicts::parse(Path::new("v.toml"), &text).unwrap();
        assert_eq!(read.to_text(), text);
        assert_eq!(digest_version(&read.rows["k"].digest), 1);
    }

    #[test]
    fn a_redecided_function_keeps_its_earlier_decision_as_history_sb_30() {
        let legacy = "cd".repeat(32);
        let current = format!("{DIGEST_SCHEME}:{}", "cd".repeat(32));
        let mut v = Verdicts::default();
        v.rows.insert("k1".into(), row(&legacy, Decision::Proved));
        v.rows.insert("k2".into(), row(&legacy, Decision::Proved));
        v.rows.insert("k3".into(), row(&current, Decision::Proved));
        let live = BTreeMap::from([("k1", current.as_str()), ("k3", current.as_str())]);
        v.retire(&live);
        // k1 is decided again under the current scheme: its legacy decision
        // moves to the history; k2 is not in the selection and stays; k3
        // already binds its digest.
        assert!(!v.rows.contains_key("k1"));
        assert!(v.rows.contains_key("k2") && v.rows.contains_key("k3"));
        assert_eq!(
            v.history,
            [("k1".to_string(), row(&legacy, Decision::Proved))]
        );
        v.retire(&live);
        assert_eq!(v.history.len(), 1, "retiring twice records once");
        v.rows.insert(
            "k1".into(),
            row(&current, Decision::Refused("LLV7001: no".into())),
        );
        let text = v.to_text();
        assert!(text.contains("[[superseded]]"));
        let read = Verdicts::parse(Path::new("v.toml"), &text).unwrap();
        assert_eq!(read, v);
        assert_eq!(read.to_text(), text);
        // A superseded row is history, never a decision of any digest.
        assert!(!read
            .rows
            .values()
            .any(|r| r.digest == legacy && r.binds(&current)));
    }
}
