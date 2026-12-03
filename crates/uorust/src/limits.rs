//! The limits a projection's LexLean and PrismPM projects state.
//!
//! Neither SDK tool has a default of its own: LexLean's project schema
//! requires every limit ("Every listed positive integer is required. There
//! are no hidden compiler defaults", SPEC, project fields), and PrismPM's
//! project reader requires each of its three (`config.rs`, `required`). So
//! the limits are a fact a projection is given, not one the tool may type.
//!
//! - `--limits FILE` is the workspace's own statement: a TOML file with a
//!   `[lexlean]` and a `[prismpm]` table, each holding exactly the keys the
//!   SDK's project schema lists, each a positive integer. A missing key, a
//!   key the schema does not list, or a value that is not a positive integer
//!   is refused with the key named. The SDK's own upper bounds (PrismPM's
//!   `config.rs`, LexLean's checks) are not copied here: the SDK's checks of
//!   the written project (`prismpm check`, `lexlean verify`) are their one
//!   statement, and a value beyond them is refused there (`prismpm check`
//!   answers `PP1003 project limits are outside fixed bounds`, without
//!   naming which key).
//! - Without it, the projection takes the limits of the SDK's own scaffold
//!   (the `text-request` template of the `prism-code` package, byte copies in
//!   `assets/limits/`), and says so.
//!
//! Either way the frontier's `[limits]` table states which it took and the
//! SHA-256 of the bytes it read, never a path: a declared file is an input
//! of the projection, so its content is part of what the projection is a
//! function of, and its location is not.
//!
//! The file is read where the projection does its other reading
//! (`project_workspace`), before the workspace is ingested, so a refused
//! limits file ends the run before anything else is read; the projection
//! itself only reads the [`Limits`] it is given.
//!
//! Ported from PR #45 (`35a1d2d7`, `031788b3`, `0a91c7bd`), with the reading
//! folded into the run's one reading function instead of functions of its
//! own, so the self lift gains no unlifted function.

/// The SDK scaffold's LexLean project file (`prism-code` v0.5.0,
/// `templates/text-request/lexlean.toml`), byte for byte.
pub(crate) const SDK_LEXLEAN: &str = include_str!("../assets/limits/lexlean.toml");

/// The SDK scaffold's PrismPM project file (`prism-code` v0.5.0,
/// `templates/text-request/prismpm.toml`), byte for byte.
pub(crate) const SDK_PRISMPM: &str = include_str!("../assets/limits/prismpm.toml");

/// Where a projection's limits came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// The workspace's `--limits` file, by the SHA-256 of its bytes.
    Declared(String),
    /// The SDK scaffold's project files, by the SHA-256 of each.
    Sdk,
}

/// The `[limits]` tables of a projection's two project files, each in the
/// order the SDK's scaffold lists its keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    pub(crate) lexlean: Vec<(String, u64)>,
    pub(crate) prismpm: Vec<(String, u64)>,
    pub(crate) source: Source,
}

impl Limits {
    /// The value of the LexLean limit `key`.
    pub fn lexlean(&self, key: &str) -> Option<u64> {
        self.lexlean.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
    }

    /// The `[limits]` table of a project file, `key = value` per line.
    pub(crate) fn table_text(rows: &[(String, u64)]) -> String {
        let mut out = String::from("[limits]\n");
        for (key, value) in rows {
            out.push_str(&format!("{key} = {value}\n"));
        }
        out
    }
}
