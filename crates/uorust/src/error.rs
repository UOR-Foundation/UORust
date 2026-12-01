//! The one error type a run of the engine can end in.
//!
//! An ambiguity in the workspace is not an error: admission records it as a
//! typed refusal (an open claim in `frontier.toml`) and the run continues. An
//! error is a condition under which no projection exists at all.

use std::fmt;
use std::path::{Path, PathBuf};

/// Why no projection was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UorustError {
    /// `cargo metadata` could not be run or did not succeed.
    CargoMetadata(String),
    /// A manifest, lockfile or metadata document did not parse.
    Malformed {
        /// The document.
        path: PathBuf,
        /// What the parser reported.
        reason: String,
    },
    /// A file could not be read or written.
    Io {
        /// The file.
        path: PathBuf,
        /// What the operating system reported.
        reason: String,
    },
    /// No `--name` was given and the workspace's root manifest (the path)
    /// declares no package whose name the projection could take: a virtual
    /// workspace. The directory's name is never taken instead.
    NoName(PathBuf),
    /// The control set needs a `lastModified` instant and none was given: no
    /// `--last-modified`, and the workspace is not a git checkout with a commit.
    NoTimestamp,
    /// A `--last-modified` value is not `YYYY-MM-DDThh:mm:ssZ`.
    BadTimestamp(String),
    /// The output directory holds files this engine did not write.
    ForeignOutput(PathBuf),
    /// `uorust check` found the committed projection differs from a fresh one.
    Stale(Vec<String>),
    /// A function of the incumbent lift register is re-decided against the
    /// register's law, by κ: one it records as lifted is decided unlifted,
    /// or, against a parent's register, one it records as stopped by a
    /// construct is counted under another while that construct still stops
    /// a function.
    Regressed(Vec<String>),
    /// A module of the projection is larger than the `max_file_bytes` the
    /// projection's own `lexlean.toml` states, so LexLean would refuse the
    /// project it is part of.
    ModuleTooLarge {
        /// The module's path in the projection.
        module: String,
        /// Its size in bytes.
        bytes: usize,
        /// The limit the projection states.
        limit: usize,
    },
    /// A limits file (`--limits`) the projection cannot take: a table or a
    /// key the SDK's project schema does not list, a key it requires that
    /// the file does not state, or a value that is no positive integer.
    Limits {
        /// The limits file.
        path: PathBuf,
        /// What is wrong, naming the table and the key.
        reason: String,
    },
    /// A tool the engine runs could not be run or failed: `cargo rustc`
    /// dumping MIR, or `lexlean verify` deciding the MIR path's theorems.
    Tool(String),
    /// The ratchet: more translator functions are uncertified than in the
    /// parent commit; the first line counts both, each other names a new
    /// uncertified function and its cause.
    Grown(Vec<String>),
    /// The differential: an output of the certified translator differs from
    /// the hand-written one's, by κ; each names the output and both κ.
    Disagree(Vec<String>),
    /// `uorust figures check` found a numeric literal without a home, a
    /// figure without one, or a register or generated file that is stale;
    /// each line names one.
    Figures(Vec<String>),
}

impl fmt::Display for UorustError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CargoMetadata(reason) => write!(f, "cargo metadata failed: {reason}"),
            Self::Malformed { path, reason } => {
                write!(f, "{} does not parse: {reason}", path.display())
            }
            Self::Io { path, reason } => write!(f, "{}: {reason}", path.display()),
            Self::NoName(manifest) => write!(
                f,
                "no project name: pass --name, since {} declares no [package] whose name \
                 the projection could take",
                manifest.display()
            ),
            Self::NoTimestamp => write!(
                f,
                "no lastModified instant: pass --last-modified YYYY-MM-DDThh:mm:ssZ or run \
                 inside a git checkout with a commit"
            ),
            Self::BadTimestamp(value) => {
                write!(
                    f,
                    "{value} is not an instant of the form YYYY-MM-DDThh:mm:ssZ"
                )
            }
            Self::ForeignOutput(path) => write!(
                f,
                "{} holds files uorust did not write; choose an empty or uorust-owned directory",
                path.display()
            ),
            Self::Stale(paths) => write!(
                f,
                "the projection is stale; these files differ: {}",
                paths.join(", ")
            ),
            Self::Regressed(rows) => write!(
                f,
                "a function is re-decided: a lifted κ stays lifted, and against a parent's register \
                 an unchanged κ stays under its construct until the register shows that construct \
                 gone for it: {}",
                rows.join("; ")
            ),
            Self::ModuleTooLarge {
                module,
                bytes,
                limit,
            } => write!(
                f,
                "the module {module} is {bytes} bytes, beyond the max_file_bytes of {limit} the \
                 projection states in lexlean.toml"
            ),
            Self::Limits { path, reason } => {
                write!(f, "the limits file {} is refused: {reason}", path.display())
            }
            Self::Tool(reason) => write!(f, "{reason}"),
            Self::Disagree(rows) => write!(
                f,
                "the certified and the hand-written translator disagree: {}",
                rows.join("; ")
            ),
            Self::Figures(rows) => write!(f, "the figures do not hold:\n  {}", rows.join("\n  ")),
            Self::Grown(rows) => write!(
                f,
                "the hand-written translator may only shrink: {}",
                rows.join("\n  ")
            ),
        }
    }
}

impl std::error::Error for UorustError {}

pub(crate) fn io(path: &Path, error: std::io::Error) -> UorustError {
    UorustError::Io {
        path: path.to_path_buf(),
        reason: error.to_string(),
    }
}

/// Whether the engine may remove `dir` while running in `cwd`: a directory
/// that does not exist holds nothing to lose; one holding `.git` (a checkout,
/// or a worktree's `.git` file) or holding `cwd` itself is never the engine's.
/// This does not prove the engine wrote `dir`; it rules out the directories
/// whose loss cannot be undone from the repository.
pub(crate) fn owned(dir: &Path, cwd: &Path) -> Result<bool, UorustError> {
    if std::fs::symlink_metadata(dir).is_err() {
        return Ok(true);
    }
    if std::fs::symlink_metadata(dir.join(".git")).is_ok() {
        return Ok(false);
    }
    let dir = dir.canonicalize().map_err(|e| io(dir, e))?;
    let cwd = cwd.canonicalize().map_err(|e| io(cwd, e))?;
    Ok(!cwd.starts_with(&dir))
}

/// Remove `dir` when [`owned`] admits it; otherwise remove nothing and refuse
/// it as not the engine's output.
pub(crate) fn remove_owned(dir: &Path) -> Result<(), UorustError> {
    if std::fs::symlink_metadata(dir).is_err() {
        return Ok(());
    }
    let cwd = std::env::current_dir().map_err(|e| io(dir, e))?;
    if !owned(dir, &cwd)? {
        return Err(UorustError::ForeignOutput(dir.to_path_buf()));
    }
    std::fs::remove_dir_all(dir).map_err(|e| io(dir, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SEC-08, on temporary directories only: the process's current
    /// directory is neither changed nor removed.
    #[test]
    fn owned_refuses_a_checkout_and_the_working_directory() {
        let root = std::env::temp_dir().join(format!("uorust-owned-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let cwd = root.join("work/here");
        let checkout = root.join("checkout");
        let worktree = root.join("worktree");
        let sibling = root.join("work/sibling");
        for d in [&cwd, &checkout.join(".git"), &worktree, &sibling] {
            std::fs::create_dir_all(d).expect("temp tree");
        }
        std::fs::write(worktree.join(".git"), "gitdir: elsewhere\n").expect("worktree");
        assert_eq!(owned(&checkout, &cwd), Ok(false), "a .git directory");
        assert_eq!(owned(&worktree, &cwd), Ok(false), "a .git file");
        assert_eq!(owned(&cwd, &cwd), Ok(false), "the working directory");
        assert_eq!(owned(&root.join("work"), &cwd), Ok(false), "its parent");
        assert_eq!(owned(&sibling, &cwd), Ok(true), "a sibling");
        assert_eq!(
            owned(&root.join("absent"), &cwd),
            Ok(true),
            "an absent path"
        );
        assert!(matches!(
            owned(&sibling, &root.join("no-such-cwd")),
            Err(UorustError::Io { .. })
        ));
        std::fs::remove_dir_all(&root).expect("clean up");
    }

    /// Each variant's message, as the binary prints it after `uorust: `.
    #[test]
    fn every_error_reads_as_documented() {
        let rows = |r: &[&str]| r.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        let table = [
            (
                UorustError::CargoMetadata("exit 101".into()),
                "cargo metadata failed: exit 101",
            ),
            (
                UorustError::Malformed {
                    path: PathBuf::from("ws/Cargo.toml"),
                    reason: "expected `=`".into(),
                },
                "ws/Cargo.toml does not parse: expected `=`",
            ),
            (
                UorustError::Io {
                    path: PathBuf::from("out/frontier.toml"),
                    reason: "permission denied".into(),
                },
                "out/frontier.toml: permission denied",
            ),
            (
                UorustError::NoTimestamp,
                "no lastModified instant: pass --last-modified YYYY-MM-DDThh:mm:ssZ or run \
                 inside a git checkout with a commit",
            ),
            (
                UorustError::BadTimestamp("yesterday".into()),
                "yesterday is not an instant of the form YYYY-MM-DDThh:mm:ssZ",
            ),
            (
                UorustError::ForeignOutput(PathBuf::from("src")),
                "src holds files uorust did not write; choose an empty or uorust-owned directory",
            ),
            (
                UorustError::Stale(rows(&["frontier.toml", "lexlean.toml"])),
                "the projection is stale; these files differ: frontier.toml, lexlean.toml",
            ),
            (
                UorustError::Regressed(rows(&["k1", "k2"])),
                "a function is re-decided: a lifted \u{3ba} stays lifted, and against a parent's register an \
                 unchanged \u{3ba} stays under its construct until the register shows that construct gone \
                 for it: k1; k2",
            ),
            (
                UorustError::ModuleTooLarge {
                    module: "src/Big.lex.tex".into(),
                    bytes: 9,
                    limit: 8,
                },
                "the module src/Big.lex.tex is 9 bytes, beyond the max_file_bytes of 8 the \
                 projection states in lexlean.toml",
            ),
            (
                UorustError::Tool("lexlean: not found".into()),
                "lexlean: not found",
            ),
            (
                UorustError::Grown(rows(&["2 uncertified, 1 in the base", "f: cause"])),
                "the hand-written translator may only shrink: 2 uncertified, 1 in the base\n  f: cause",
            ),
            (
                UorustError::Disagree(rows(&["a: x, y", "b: x, z"])),
                "the certified and the hand-written translator disagree: a: x, y; b: x, z",
            ),
            (
                UorustError::NoName(PathBuf::from("w/Cargo.toml")),
                "no project name: pass --name, since w/Cargo.toml declares no [package] whose \
                 name the projection could take",
            ),
            (
                UorustError::Limits {
                    path: PathBuf::from("limits.toml"),
                    reason: "[sdk] max_file_bytes is not a positive integer".into(),
                },
                "the limits file limits.toml is refused: [sdk] max_file_bytes is not a positive \
                 integer",
            ),
            (
                UorustError::Figures(rows(&["a: 1, recorded 2", "b: missing"])),
                "the figures do not hold:\n  a: 1, recorded 2\n  b: missing",
            ),
        ];
        // An exhaustive match: a new variant does not compile until it has
        // a row.
        let variant = |e: &UorustError| match e {
            UorustError::CargoMetadata(_) => 0,
            UorustError::Malformed { .. } => 1,
            UorustError::Io { .. } => 2,
            UorustError::NoTimestamp => 3,
            UorustError::BadTimestamp(_) => 4,
            UorustError::ForeignOutput(_) => 5,
            UorustError::Stale(_) => 6,
            UorustError::Regressed(_) => 7,
            UorustError::ModuleTooLarge { .. } => 8,
            UorustError::Tool(_) => 9,
            UorustError::Grown(_) => 10,
            UorustError::Disagree(_) => 11,
            UorustError::NoName(_) => 12,
            UorustError::Limits { .. } => 13,
            UorustError::Figures(_) => 14,
        };
        let covered: Vec<usize> = table.iter().map(|(e, _)| variant(e)).collect();
        assert_eq!(covered, (0..15).collect::<Vec<_>>(), "one row per variant");
        for (error, text) in table {
            assert_eq!(error.to_string(), text, "{error:?}");
        }
    }
}
