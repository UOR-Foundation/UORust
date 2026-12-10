//! UORust: any Cargo workspace to a complete, checked Prism project.
//!
//! The pipeline is the Foundry one. Ingest reads `cargo metadata`, the
//! manifests, `Cargo.lock` and every source file (with `syn`, keeping spans)
//! into facts. The router proposes a Prism record for each fact along the
//! [`ROUTES`]. Admission refuses what it cannot decide, with a typed reason
//! recorded as an open claim in `frontier.toml`, and never fills a gap with a
//! default. Projection writes the admitted records as LexLean modules, one per
//! facet, plus the register, scenarios, supply-chain document and lockfile, the
//! same bytes on every run.

#![forbid(unsafe_code)]

mod admit;
mod assets;
mod ast;
pub mod bridge;
pub mod certified;
pub mod certify;
mod convert;
pub mod embed;
mod embedding;
mod error;
mod expand;
mod facts;
pub mod figures;
mod ingest;
pub mod layouts;
mod lex;
pub mod library;
mod lift;
pub mod limits;
mod literal_macros;
pub mod mir;
mod names;
mod order;
mod ownership;
mod project;
pub mod queue;
pub mod register;
mod registered;
pub mod registry;
mod route;
pub mod shard;
mod wf;

use std::collections::BTreeMap;
use std::path::Path;

pub use error::UorustError;
pub use project::{Embedding, Options};
pub use route::{classify, respond, Route, Routing, REQUEST_LIMIT, ROUTES};

/// The name of the file that lists what a projection wrote, with digests.
pub const MANIFEST: &str = "uorust.manifest";

/// Project the workspace at `root`: every file of the Prism project, by path.
pub fn project_workspace(
    root: &Path,
    options: &Options,
) -> Result<BTreeMap<String, Vec<u8>>, UorustError> {
    // The lift and the MIR path recurse on the depth of the code they read,
    // which the workspace, not the caller, sets: the certified adapters
    // overflowed a test thread's 2 MiB. So the projection runs on a thread
    // whose stack is its own, whatever thread asks for it.
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(PROJECTION_STACK)
            .spawn_scoped(scope, || project_workspace_here(root, options))
            .map_err(|e| UorustError::Tool(format!("the projection's thread: {e}")))?
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// The stack [`project_workspace`] runs on: the 64 MiB that holds the
/// projection of this workspace with its certified translator, as the
/// evaluator's deep recursion is held (`mir::float`'s tests).
pub(crate) const PROJECTION_STACK: usize = 1 << 26;

fn project_workspace_here(
    root: &Path,
    options: &Options,
) -> Result<BTreeMap<String, Vec<u8>>, UorustError> {
    if !is_timestamp(&options.last_modified) {
        return Err(UorustError::BadTimestamp(options.last_modified.clone()));
    }
    // The limits the projection states ([`limits`]), read before the
    // workspace so that a refused limits file ends the run before anything
    // else is read. Without `--limits`, the SDK scaffold's.
    let limits = {
        // The `[limits]` table of one of the SDK scaffold's files, in its
        // order. The scaffold is a fixed asset a test reads whole, so a
        // table it lacks is a defect of the asset, not of an input.
        let scaffold = |text: &str| -> Vec<(String, u64)> {
            let value: toml::Value = toml::from_str(text).unwrap_or(toml::Value::Boolean(false));
            let mut keys: Vec<(usize, String, u64)> = value
                .get("limits")
                .and_then(toml::Value::as_table)
                .map(|table| {
                    table
                        .iter()
                        .filter_map(|(key, value)| {
                            let at = text.find(&format!("\n{key} = "))?;
                            Some((at, key.clone(), u64::try_from(value.as_integer()?).ok()?))
                        })
                        .collect()
                })
                .unwrap_or_default();
            keys.sort();
            keys.into_iter()
                .map(|(_, key, value)| (key, value))
                .collect()
        };
        // The largest module a LexLean table admits: its `max_file_bytes`,
        // which the scaffold states and a declared file is required to.
        let max_file_bytes = |lexlean: &[(String, u64)]| {
            lexlean
                .iter()
                .find(|(key, _)| key == "max_file_bytes")
                .and_then(|(_, n)| usize::try_from(*n).ok())
                .unwrap_or(usize::MAX)
        };
        let lexlean = scaffold(limits::SDK_LEXLEAN);
        let sdk = limits::Limits {
            max_file_bytes: max_file_bytes(&lexlean),
            lexlean,
            prismpm: scaffold(limits::SDK_PRISMPM),
            source: limits::Source::Sdk,
        };
        match &options.limits {
            None => sdk,
            // The limits the workspace declares: each of the two tables
            // holds exactly the keys the scaffold lists, each a positive
            // integer, and a refusal names the table and the key.
            Some(path) => {
                let bytes = std::fs::read(path).map_err(|e| error::io(path, e))?;
                let refused = |reason: String| UorustError::Limits {
                    path: path.clone(),
                    reason,
                };
                // TOML is UTF-8: a file that is not is no TOML document, and
                // reading it lossily would take a file no TOML reader takes.
                let text = std::str::from_utf8(&bytes).map_err(|e| {
                    refused(format!("the file is not UTF-8, as TOML requires: {e}"))
                })?;
                let value: toml::Value =
                    toml::from_str(text).map_err(|e| refused(format!("{e}")))?;
                let table = |name: &str,
                             keys: &[(String, u64)]|
                 -> Result<Vec<(String, u64)>, UorustError> {
                    let Some(table) = value.get(name).and_then(toml::Value::as_table) else {
                        return Err(refused(format!("it states no [{name}] table")));
                    };
                    if let Some(key) = table.keys().find(|k| !keys.iter().any(|(s, _)| s == *k)) {
                        return Err(refused(format!(
                            "[{name}] states `{key}`, which the SDK's project schema does not list"
                        )));
                    }
                    keys.iter()
                        .map(|(key, _)| {
                            let stated = table.get(key).ok_or_else(|| {
                                refused(format!(
                                    "[{name}] states no `{key}`, which the SDK requires"
                                ))
                            })?;
                            stated
                                .as_integer()
                                .and_then(|n| u64::try_from(n).ok())
                                .filter(|n| *n > 0)
                                .map(|n| (key.clone(), n))
                                .ok_or_else(|| {
                                    refused(format!(
                                        "[{name}] `{key}` is {stated}, not a positive integer"
                                    ))
                                })
                        })
                        .collect()
                };
                let lexlean = table("lexlean", &sdk.lexlean)?;
                let prismpm = table("prismpm", &sdk.prismpm)?;
                if let Some(other) = value
                    .as_table()
                    .and_then(|top| top.keys().find(|k| *k != "lexlean" && *k != "prismpm"))
                {
                    return Err(refused(format!(
                        "it has a table `{other}`; a limits file has only [lexlean] and [prismpm]"
                    )));
                }
                limits::Limits {
                    max_file_bytes: max_file_bytes(&lexlean),
                    lexlean,
                    prismpm,
                    source: limits::Source::Declared(project::sha(&bytes)),
                }
            }
        }
    };
    // Each module is written in parts beyond the `max_file_bytes` the
    // projection states, which a declared file requires and the scaffold
    // states.
    let part = limits.max_file_bytes;
    let (workspace, syntax) = ingest::workspace(root, options.advisories.as_deref())?;
    let syntax = names::read(root, &workspace, syntax)?;
    let dumps = match &options.mir {
        Some(m) => Some(mir::load(root, &m.dumps)?),
        None => None,
    };
    // The embedding's records, read here at the boundary with the
    // workspace's sources: each must state their digest to be joined (a
    // record of another tree is refused), so the projection joins records
    // and reads no file.
    let records = match &options.embedding {
        Some(e) => Some(embedding::read(&e.records, &shard::source_digest(root)?)?),
        None => None,
    };
    let mut files = project::project(
        &workspace,
        &syntax,
        options,
        dumps.as_ref(),
        &limits,
        part,
        records.as_deref(),
    )?;
    let manifest: String = files
        .iter()
        .map(|(path, bytes)| format!("{}  {path}\n", project::sha(bytes)))
        .collect();
    files.insert(MANIFEST.to_string(), manifest.into_bytes());
    Ok(files)
}

/// The workspace's name, read one of two ways, kept in one function.
///
/// With `declared`, the name a projection takes when no `--name` is given:
/// the `name` of the `[package]` the workspace's root manifest declares, a
/// fact of the workspace that does not change with the directory it is
/// checked out under. A virtual workspace (no root package) declares no
/// name, and [`UorustError::NoName`] asks for one; the directory's name is
/// never taken instead.
///
/// Without it, the workspace's directory name, which the certified export's
/// package name derives from (`certify::profile`); a projection never takes
/// it.
pub fn default_name(root: &Path, declared: bool) -> Result<String, UorustError> {
    if declared {
        let manifest = root.join("Cargo.toml");
        let text = std::fs::read_to_string(&manifest).map_err(|e| error::io(&manifest, e))?;
        let doc: toml::Value = toml::from_str(&text).map_err(|e| UorustError::Malformed {
            path: manifest.clone(),
            reason: format!("{e}"),
        })?;
        return doc
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(toml::Value::as_str)
            .map(str::to_string)
            .ok_or(UorustError::NoName(manifest));
    }
    let root = root.canonicalize().map_err(|e| error::io(root, e))?;
    Ok(root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("workspace")
        .to_string())
}

/// The commit time of `HEAD` in the workspace's git checkout, in UTC.
pub fn commit_time(root: &Path) -> Result<String, UorustError> {
    let output = std::process::Command::new("git")
        .args(["log", "-1", "--format=%ct"])
        .current_dir(root)
        .output()
        .map_err(|_| UorustError::NoTimestamp)?;
    let seconds: i64 = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .map_err(|_| UorustError::NoTimestamp)?;
    if !output.status.success() {
        return Err(UorustError::NoTimestamp);
    }
    Ok(utc(seconds))
}

/// `YYYY-MM-DDThh:mm:ssZ` for seconds since the Unix epoch.
fn utc(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let rem = seconds.rem_euclid(86_400);
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// Is `value` an instant of the form `YYYY-MM-DDThh:mm:ssZ`?
pub fn is_timestamp(value: &str) -> bool {
    let b = value.as_bytes();
    b.len() == 20
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            19 => *c == b'Z',
            _ => c.is_ascii_digit(),
        })
}

/// The lift register of a projection: its frontier's function rows by κ.
pub fn lift_register(files: &BTreeMap<String, Vec<u8>>) -> Result<register::Register, UorustError> {
    let text = String::from_utf8_lossy(files.get("frontier.toml").map_or(&[][..], Vec::as_slice));
    register::Register::parse(Path::new("frontier.toml"), &text)
}

/// Admit a projection against the incumbent register at `path` (a
/// `frontier.toml` or a register file), when there is one: refused when a κ
/// the incumbent records as lifted is decided otherwise.
pub fn admit(path: &Path, files: &BTreeMap<String, Vec<u8>>) -> Result<(), UorustError> {
    if !path.is_file() {
        return Ok(());
    }
    let text = std::fs::read_to_string(path).map_err(|e| error::io(path, e))?;
    let incumbent = register::Register::read(path, &text)?;
    let regressed = register::admit(&incumbent, &lift_register(files)?, false);
    if regressed.is_empty() {
        Ok(())
    } else {
        Err(UorustError::Regressed(regressed))
    }
}

/// Admit a projection against the register file at `path`, then write the
/// projection's register there.
pub fn write_register(path: &Path, files: &BTreeMap<String, Vec<u8>>) -> Result<(), UorustError> {
    admit(path, files)?;
    std::fs::write(path, lift_register(files)?.to_text()).map_err(|e| error::io(path, e))
}

/// Admit a projection against the register file at `path`, and require that
/// file to be the projection's register.
pub fn check_register(path: &Path, files: &BTreeMap<String, Vec<u8>>) -> Result<(), UorustError> {
    admit(path, files)?;
    match std::fs::read_to_string(path) {
        Ok(text) if text == lift_register(files)?.to_text() => Ok(()),
        _ => Err(UorustError::Stale(vec![path.display().to_string()])),
    }
}

/// Write a projection into `out`, replacing an earlier projection there and
/// refusing a directory that holds anything else. The earlier projection's
/// frontier is the incumbent register: a projection that decides one of its
/// lifted κ unlifted is refused and nothing is written.
pub fn write(out: &Path, files: &BTreeMap<String, Vec<u8>>) -> Result<(), UorustError> {
    let manifest = out.join(MANIFEST);
    if manifest.is_file() {
        admit(&out.join("frontier.toml"), files)?;
    }
    if manifest.is_file() {
        let listed = std::fs::read_to_string(&manifest).map_err(|e| error::io(&manifest, e))?;
        for path in owned_outputs(out, &listed)? {
            std::fs::remove_file(&path).map_err(|e| error::io(&path, e))?;
        }
    } else if out.is_dir() {
        let mut entries = std::fs::read_dir(out).map_err(|e| error::io(out, e))?;
        if entries.next().is_some() {
            return Err(UorustError::ForeignOutput(out.to_path_buf()));
        }
    }
    for (path, bytes) in files {
        let path = out.join(path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| error::io(parent, e))?;
        }
        std::fs::write(&path, bytes).map_err(|e| error::io(&path, e))?;
    }
    Ok(())
}

/// The files an earlier projection's manifest `listed` lists under `out` that
/// are still the bytes it wrote, all checked before any is removed. A line
/// that is not `<sha-256>  <path>`, a path that is not plainly inside `out`
/// (absolute, `..`, or through a symlinked directory), or a listed file whose
/// bytes differ from the line's digest means `out` is not only the engine's:
/// nothing is removed. A listed file that is absent is skipped.
fn owned_outputs(out: &Path, listed: &str) -> Result<Vec<std::path::PathBuf>, UorustError> {
    let foreign = || UorustError::ForeignOutput(out.to_path_buf());
    let mut files = Vec::new();
    for line in listed.lines() {
        let (sha, rel) = line.split_once("  ").ok_or_else(foreign)?;
        let plain = !rel.is_empty()
            && Path::new(rel)
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_)));
        if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) || !plain {
            return Err(foreign());
        }
        let mut at = out.to_path_buf();
        for component in Path::new(rel).components() {
            at.push(component);
            if std::fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err(foreign());
            }
        }
        match std::fs::read(&at) {
            Ok(bytes) if project::sha(&bytes) == sha => files.push(at),
            Ok(_) => return Err(foreign()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(error::io(&at, e)),
        }
    }
    Ok(files)
}

/// Compare a fresh projection with the one in `out`, byte for byte, after
/// admitting it against the frontier there.
pub fn check(out: &Path, files: &BTreeMap<String, Vec<u8>>) -> Result<(), UorustError> {
    admit(&out.join("frontier.toml"), files)?;
    let mut stale = Vec::new();
    for (path, bytes) in files {
        match std::fs::read(out.join(path)) {
            Ok(found) if &found == bytes => {}
            _ => stale.push(path.clone()),
        }
    }
    if stale.is_empty() {
        Ok(())
    } else {
        Err(UorustError::Stale(stale))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_renders_the_epoch_and_a_leap_day() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(951_782_400), "2000-02-29T00:00:00Z");
        assert!(is_timestamp(&utc(1_762_884_000)));
        assert!(!is_timestamp("2026-11-11"));
    }

    /// A scratch `out` holding one file the engine wrote, `a.lex`, and a
    /// `victim` beside `out`. Each call gets its own directory.
    fn scratch() -> (std::path::PathBuf, std::path::PathBuf, String) {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("uorust-write-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let out = root.join("out");
        std::fs::create_dir_all(&out).expect("out");
        std::fs::write(out.join("a.lex"), "a").expect("output");
        std::fs::write(root.join("victim"), "v").expect("victim");
        (root, out, project::sha(b"v"))
    }

    /// `write` of an empty projection over `out` whose manifest is `listed`.
    fn write_listed(out: &Path, listed: &str) -> Result<(), UorustError> {
        std::fs::write(out.join(MANIFEST), listed).expect("manifest");
        write(out, &BTreeMap::new())
    }

    // SEC-02: a manifest line never reaches outside `out`.
    #[test]
    fn write_refuses_a_manifest_path_outside_out() {
        let (root, out, victim) = scratch();
        let a = project::sha(b"a");
        let absolute = root.join("victim");
        for listed in [
            format!("{a}  a.lex\n{victim}  ../victim\n"),
            format!("{a}  a.lex\n{victim}  {}\n", absolute.display()),
            format!("{a}  a.lex\nnot a manifest line\n"),
            format!("{a}  a.lex\n{a}  \n"),
        ] {
            assert_eq!(
                write_listed(&out, &listed),
                Err(UorustError::ForeignOutput(out.clone())),
                "{listed:?}"
            );
            assert!(out.join("a.lex").is_file(), "nothing removed: {listed:?}");
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&root, out.join("up")).expect("symlink");
            assert_eq!(
                write_listed(&out, &format!("{victim}  up/victim\n")),
                Err(UorustError::ForeignOutput(out.clone()))
            );
        }
        assert_eq!(
            std::fs::read_to_string(root.join("victim")).expect("kept"),
            "v"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn write_refuses_a_listed_file_it_did_not_write() {
        let (root, out, _) = scratch();
        let other = project::sha(b"not a");
        assert_eq!(
            write_listed(&out, &format!("{other}  a.lex\n")),
            Err(UorustError::ForeignOutput(out.clone()))
        );
        assert_eq!(
            std::fs::read_to_string(out.join("a.lex")).expect("kept"),
            "a"
        );
        let a = project::sha(b"a");
        assert_eq!(
            write_listed(&out, &format!("{a}  a.lex\n{a}  gone.lex\n")),
            Ok(()),
            "a matching file is the engine's; an absent one is skipped"
        );
        assert!(
            !out.join("a.lex").exists(),
            "the engine's output is replaced"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    /// Without `--name` a projection takes the root package's name, the
    /// same under any directory name (the refuter's two copies, `w1` and
    /// `x`), and a virtual workspace has none: the name is asked for, never
    /// taken from the directory.
    #[test]
    fn a_projection_without_a_name_takes_the_root_package_never_the_directory() {
        let base = std::env::temp_dir().join(format!("uorust-name-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        for dir in ["w1", "x"] {
            let root = base.join(dir);
            std::fs::create_dir_all(&root).expect("a workspace");
            std::fs::write(
                root.join("Cargo.toml"),
                "[package]\nname = \"omega\"\nversion = \"0.1.0\"\n\n[workspace]\n",
            )
            .expect("a manifest");
            assert_eq!(default_name(&root, true), Ok("omega".to_string()));
        }
        let virtual_root = base.join("v");
        std::fs::create_dir_all(&virtual_root).expect("a workspace");
        std::fs::write(
            virtual_root.join("Cargo.toml"),
            "[workspace]\nmembers = [\"a\"]\n",
        )
        .expect("a manifest");
        let got = default_name(&virtual_root, true);
        let _ = std::fs::remove_dir_all(&base);
        assert_eq!(
            got,
            Err(UorustError::NoName(virtual_root.join("Cargo.toml")))
        );
        assert!(got
            .expect_err("no name")
            .to_string()
            .starts_with("no project name: pass --name"));
    }
}
