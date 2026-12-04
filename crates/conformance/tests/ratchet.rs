//! UE-18: the hand-written translator may only shrink.
//!
//! The translator (uorust::mir, lift, lex) runs certified where `lexlean
//! production` exported its lifted definitions (crates/certified). A
//! translator function the manifest does not certify is hand-written
//! surface; a commit under which more of them are uncertified than under its
//! parent is refused, naming each new one with its cause. Both the register
//! and the manifest are written only by their generators (generate.yml's `just
//! register`, certified.yml's `just certified`), so their committed states are
//! generated states. The base is the parent commit, or HEAD when the work
//! tree changes either file or the exception inventory (a commit in the
//! making). The only functions left out of the count are those the owner's
//! exception inventory (model/ratchet-exceptions.toml) lists by exact crate
//! path, held to the registers by scripts/ci/ratchet_exceptions.py, the same
//! code `just ratchet` runs; there is no other bypass.

use std::path::{Path, PathBuf};
use std::process::Command;

use uorust::certify::{ratchet, Manifest};
use uorust::register::Register;

const REGISTER: &str = "frontier.toml";
const MANIFEST: &str = "crates/certified/manifest.toml";
const EXCEPTIONS: &str = "model/ratchet-exceptions.toml";
const SCRIPT: &str = "scripts/ci/ratchet_exceptions.py";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/conformance is two below the root")
        .to_path_buf()
}

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The base revision: HEAD when the work tree changes the register or the
/// manifest, else HEAD's first parent; none in a checkout without history.
fn base(root: &Path) -> Option<String> {
    let dirty = git(
        root,
        &[
            "status",
            "--porcelain",
            "--",
            REGISTER,
            MANIFEST,
            EXCEPTIONS,
        ],
    )?;
    let rev = if dirty.trim().is_empty() {
        "HEAD~1"
    } else {
        "HEAD"
    };
    git(root, &["rev-parse", "--verify", "--quiet", rev]).map(|r| r.trim().to_string())
}

fn manifest_at(root: &Path, text: Option<String>) -> Manifest {
    match text {
        Some(text) => Manifest::parse(&root.join(MANIFEST), &text).expect("the manifest parses"),
        None => Manifest::default(),
    }
}

/// Whether the base must be there. CI checks out the whole history
/// (fetch-depth: 0). The Prism factory runs this suite in a closure that is its
/// own repository, whose parent commit holds the base entries `test` declares
/// (`@base:frontier.toml`, `@base:crates/certified/manifest.toml`), and its
/// host names the obligation (`FACTORY_KAPPA`). In either place, a missing base
/// means the comparison cannot be made, so UE-18 fails instead of passing
/// undecided.
fn base_required() -> bool {
    std::env::var_os("CI").is_some() || std::env::var_os("FACTORY_KAPPA").is_some()
}

/// One side of a comparison: its register's, manifest's and exception
/// inventory's texts, a manifest or an inventory absent when `None`.
struct Side<'a> {
    register: &'a str,
    manifest: Option<&'a str>,
    exceptions: Option<&'a str>,
}

/// The two registers without the functions the head's exception inventory
/// lists for UE-18, after scripts/ci/ratchet_exceptions.py has held the
/// inventory to them: refused, with its reasons, when an entry is malformed,
/// absent from the head's register (unless `committed` is the root whose
/// source declares it: a committed register is rewritten only by the
/// generate), certified at the head or by the base, or dropped from the
/// base's inventory while its function is still uncertified.
fn excepted(
    label: &str,
    head: &Side,
    base: &Side,
    committed: Option<&Path>,
) -> Result<(Register, Register), String> {
    // Tests run in parallel and share labels ("committed"): each call
    // takes a scratch directory of its own.
    static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "uorust-ue18-x-{label}-{}-{call}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch");
    let mut args: Vec<String> = vec![
        "-I".into(),
        root().join(SCRIPT).display().to_string(),
        "ue-18".into(),
    ];
    for (side, name) in [(head, "head"), (base, "base")] {
        let path = dir.join(format!("{name}.toml"));
        std::fs::write(&path, side.register).expect("register");
        let manifest = dir.join(format!("{name}-manifest.toml"));
        if let Some(text) = side.manifest {
            std::fs::write(&manifest, text).expect("manifest");
        }
        let exceptions = dir.join(format!("{name}-exceptions.toml"));
        if let Some(text) = side.exceptions {
            std::fs::write(&exceptions, text).expect("inventory");
        }
        let prefix = if name == "head" { "" } else { "base-" };
        args.extend([
            format!("--{prefix}register"),
            path.display().to_string(),
            format!("--{prefix}manifest"),
            manifest.display().to_string(),
        ]);
        if name == "head" || side.exceptions.is_some() {
            args.extend([
                format!("--{prefix}exceptions"),
                exceptions.display().to_string(),
            ]);
        }
    }
    if let Some(root) = committed {
        args.extend(["--committed".into(), root.display().to_string()]);
    }
    let out = dir.join("out");
    args.extend(["--out".into(), out.display().to_string()]);
    let run = Command::new("python3")
        .args(&args)
        .output()
        .expect("python3 runs the exception inventory");
    let result = if run.status.success() {
        let read = |name: &str| {
            let path = out.join(name);
            let text = std::fs::read_to_string(&path).expect("the excepted register");
            Register::parse(&path, &text).expect("the excepted register parses")
        };
        Ok((read("head.toml"), read("base.toml")))
    } else {
        Err(String::from_utf8_lossy(&run.stderr).trim().to_string())
    };
    let _ = std::fs::remove_dir_all(&dir);
    result
}

/// UE-18 on two sides: the ratchet over the registers the exception
/// inventory leaves, each root certified by its own side's manifest.
fn decide(
    label: &str,
    head: &Side,
    base: &Side,
    committed: Option<&Path>,
) -> Result<usize, String> {
    let (head_register, base_register) = excepted(label, head, base, committed)?;
    let manifest = |text: Option<&str>| manifest_at(&root(), text.map(str::to_string));
    ratchet(
        &head_register,
        &manifest(head.manifest),
        &base_register,
        &manifest(base.manifest),
    )
    .map_err(|refusal| refusal.to_string())
}

/// UE-18 at `root`: refused when more translator functions are uncertified
/// than under the base, outside those the exception inventory lists. Without
/// a base it passes only where none is `required` (a checkout without
/// history, outside CI and the factory).
fn ue_18(root: &Path, required: bool) -> Result<(), String> {
    let head_text = std::fs::read_to_string(root.join(REGISTER)).expect("frontier.toml");
    let head_manifest_text = std::fs::read_to_string(root.join(MANIFEST)).ok();
    let head_exceptions = std::fs::read_to_string(root.join(EXCEPTIONS)).ok();
    let Some(rev) = base(root) else {
        if required {
            return Err(
                "UE-18 has no base to compare: CI must check out the parent commit, \
                 and a factory closure must declare @base:frontier.toml and \
                 @base:crates/certified/manifest.toml"
                    .into(),
            );
        }
        return Ok(());
    };
    let Some(base_text) = git(root, &["show", &format!("{rev}:{REGISTER}")]) else {
        if required {
            return Err(format!(
                "UE-18: the base {rev} holds no {REGISTER} to compare"
            ));
        }
        return Ok(());
    };
    let base_manifest_text = git(root, &["show", &format!("{rev}:{MANIFEST}")]);
    let base_exceptions = git(root, &["show", &format!("{rev}:{EXCEPTIONS}")]);
    let head = Side {
        register: &head_text,
        manifest: head_manifest_text.as_deref(),
        exceptions: head_exceptions.as_deref(),
    };
    let base = Side {
        register: &base_text,
        manifest: base_manifest_text.as_deref(),
        exceptions: base_exceptions.as_deref(),
    };
    decide("committed", &head, &base, Some(root))
        .map(|_| ())
        .map_err(|refusal| format!("UE-18 against {rev}: {refusal}"))
}

#[test]
fn the_hand_written_translator_only_shrinks_ue_18() {
    if let Err(refusal) = ue_18(&root(), base_required()) {
        panic!("{refusal}");
    }
}

// The planted defect: the head's register with one more uncertified
// translator function than the base's is refused, the new row named with its
// cause; the base against itself passes.
#[test]
fn a_grown_translator_is_refused_ue_18() {
    let root = root();
    let text = std::fs::read_to_string(root.join(REGISTER)).expect("frontier.toml");
    let base = Register::parse(&root.join(REGISTER), &text).expect("the register parses");
    let manifest = manifest_at(&root, std::fs::read_to_string(root.join(MANIFEST)).ok());
    assert!(ratchet(&base, &manifest, &base, &manifest).is_ok());
    let planted = format!(
        "{text}\n[[residue]]\nkappa = \"{}\"\nfunction = \"uorust::mir::lower::planted\"\nreason = \"mir\"\ndetail = \"mir::Rvalue::Use\"\n",
        "0".repeat(64)
    );
    let grown =
        Register::parse(Path::new(REGISTER), &planted).expect("the planted register parses");
    let refusal =
        ratchet(&grown, &manifest, &base, &manifest).expect_err("a grown translator is refused");
    let message = refusal.to_string();
    assert!(
        message.contains("uorust::mir::lower::planted: residue (mir): mir::Rvalue::Use"),
        "{message}"
    );
}

// Class: the factory's closure (refute-factory-6, UE-18 read the parent from
// history the identity did not cover). In a closure the base is a declared
// input; a closure without it fails UE-18 instead of skipping it, and a closure
// whose parent commit holds the base decides against it.

/// A fresh directory holding the head's register and manifest; with `parent`,
/// a repository of two commits whose first holds `parent` as the register.
fn closure_ue_18(label: &str, parent: Option<&str>, head: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("uorust-ue18-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("crates/certified")).expect("scratch");
    let manifest = std::fs::read_to_string(root().join(MANIFEST)).unwrap_or_default();
    std::fs::write(dir.join(MANIFEST), &manifest).expect("manifest");
    let commit = |message: &str| {
        for args in [
            vec!["add", "--all"],
            vec![
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--quiet",
                "--allow-empty",
                "-m",
                message,
            ],
        ] {
            assert!(git(&dir, &args).is_some(), "git {args:?}");
        }
    };
    if let Some(parent) = parent {
        assert!(git(&dir, &["init", "--quiet"]).is_some());
        std::fs::write(dir.join(REGISTER), parent).expect("base register");
        commit("base");
        std::fs::write(dir.join(REGISTER), head).expect("register");
        commit("closure");
    } else {
        std::fs::write(dir.join(REGISTER), head).expect("register");
    }
    dir
}

#[test]
fn a_closure_without_its_base_fails_ue_18_and_one_with_it_decides() {
    let text = std::fs::read_to_string(root().join(REGISTER)).expect("frontier.toml");
    let grown = format!(
        "{text}\n[[residue]]\nkappa = \"{}\"\nfunction = \"uorust::mir::lower::planted\"\nreason = \"mir\"\ndetail = \"mir::Rvalue::Use\"\n",
        "0".repeat(64)
    );
    // No history: undecided, so it fails where a base is required and passes elsewhere.
    let bare = closure_ue_18("bare", None, &grown);
    let refusal = ue_18(&bare, true).expect_err("a required base that is absent fails");
    assert!(refusal.contains("@base:frontier.toml"), "{refusal}");
    assert!(ue_18(&bare, false).is_ok());
    // The parent holds the base: the same grown head is refused against it,
    // and an unchanged head passes.
    let grew = closure_ue_18("grew", Some(&text), &grown);
    let refusal = ue_18(&grew, true).expect_err("a grown translator is refused against the base");
    assert!(refusal.contains("uorust::mir::lower::planted"), "{refusal}");
    let same = closure_ue_18("same", Some(&text), &text);
    assert!(ue_18(&same, true).is_ok());
    for dir in [bare, grew, same] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

// The exception inventory's planted controls (UE-18, owner decision of
// 2026-12-04): the ratchet leaves out exactly the functions an inventory
// lists, so an unlisted new function still fails, and an entry that is
// stale, certified, a pattern, a count, past its decision's limit, dropped
// while uncertified or covering a function the parent certifies is refused.

/// An inventory of one decision allowing two entries, listing `functions`.
fn inventory(functions: &[&str]) -> String {
    let mut text = String::from(
        "schema = \"uorust/ratchet-exceptions/1\"\n\n[[decision]]\nid = \"T\"\nratchet = \"UE-18\"\n\
         owner = \"owner\"\ndate = \"2026-12-04\"\nsource = \"planted\"\nrows = [\"SB-57\"]\nlimit = 2\n\
         statement = \"planted\"\n",
    );
    for function in functions {
        text.push_str(&format!(
            "\n[[exception]]\nratchet = \"UE-18\"\nfunction = \"{function}\"\n\
             source = \"crates/uorust/src/mir/lower.rs:1\"\nrow = \"SB-57\"\ndecision = \"T\"\n\
             purpose = \"planted\"\nblocker = \"planted\"\nnecessity = \"planted\"\n\
             expiry = \"remove when certified\"\n"
        ));
    }
    text
}

/// A residue row of `function` under a κ of `n`.
fn residue(function: &str, n: u32) -> String {
    format!(
        "\n[[residue]]\nkappa = \"{n:064}\"\nfunction = \"{function}\"\nreason = \"mir\"\ndetail = \"planted\"\n"
    )
}

/// The committed register and manifest.
fn committed() -> (String, Option<String>) {
    let root = root();
    (
        std::fs::read_to_string(root.join(REGISTER)).expect("frontier.toml"),
        std::fs::read_to_string(root.join(MANIFEST)).ok(),
    )
}

/// The decision on a head of `register` and inventory `exceptions` against
/// a base of `base` and `base_exceptions`, both under the committed
/// manifest, on generated registers (an absent entry is never owed).
fn planted(
    label: &str,
    register: &str,
    exceptions: Option<&str>,
    base: &str,
    base_exceptions: Option<&str>,
) -> Result<usize, String> {
    let (_, manifest) = committed();
    let head = Side {
        register,
        manifest: manifest.as_deref(),
        exceptions,
    };
    let base = Side {
        register: base,
        manifest: manifest.as_deref(),
        exceptions: base_exceptions,
    };
    decide(label, &head, &base, None)
}

const LISTED: &str = "uorust::mir::lower::listed";
const UNLISTED: &str = "uorust::mir::lower::planted";

#[test]
fn an_unlisted_function_still_grows_the_translator_ue_18() {
    let (text, _) = committed();
    let listed = inventory(&[LISTED]);
    let one = format!("{text}{}", residue(LISTED, 1));
    let two = format!("{one}{}", residue(UNLISTED, 2));
    // The listed function alone is left out; unlisted, the same head grows.
    let excepted =
        planted("one", &one, Some(&listed), &text, None).expect("the listed function is excepted");
    let plain = planted("none", &text, None, &text, None).expect("the base against itself");
    assert_eq!(excepted, plain);
    let strict = planted("strict", &one, Some(&inventory(&[])), &text, None)
        .expect_err("without its entry the new function grows the translator");
    assert!(
        strict.contains(&format!("{LISTED}: residue (mir): planted")),
        "{strict}"
    );
    // An entry for one function makes no room for another.
    let refusal = planted("two", &two, Some(&listed), &text, None)
        .expect_err("an unlisted new function is refused beside a listed one");
    assert!(
        refusal.contains(&format!("{UNLISTED}: residue (mir): planted")),
        "{refusal}"
    );
    assert!(!refusal.contains(&format!("{LISTED}:")), "{refusal}");
    // Nor does listing a function the base already counts.
    let counted = text
        .split("\n[[residue]]\n")
        .skip(1)
        .filter_map(|block| block.lines().find_map(|l| l.strip_prefix("function = \"")))
        .filter_map(|f| f.strip_suffix('"'))
        .find(|f| uorust::certify::in_scope(f))
        .expect("the committed register counts a residue translator function");
    let grown = format!("{text}{}", residue(UNLISTED, 2));
    let refusal = planted("counted", &grown, Some(&inventory(&[counted])), &text, None)
        .expect_err("listing a counted function makes no room");
    assert!(
        refusal.contains(&format!("{UNLISTED}: residue")),
        "{refusal}"
    );
}

#[test]
fn a_stale_entry_is_refused_ue_18() {
    let (text, manifest) = committed();
    let stale = inventory(&["uorust::mir::lower::gone"]);
    let refusal =
        planted("stale", &text, Some(&stale), &text, None).expect_err("a stale entry is refused");
    assert!(
        refusal.contains("uorust::mir::lower::gone: absent from the register"),
        "{refusal}"
    );
    // On committed registers an absent entry is owed only when its source line declares it.
    let side = Side {
        register: &text,
        manifest: manifest.as_deref(),
        exceptions: Some(&stale),
    };
    let base = Side {
        register: &text,
        manifest: manifest.as_deref(),
        exceptions: None,
    };
    let refusal = decide("stale-committed", &side, &base, Some(&root()))
        .expect_err("an undeclared entry is refused");
    assert!(refusal.contains("does not declare it"), "{refusal}");
}

/// A translator function the committed register lifts and the manifest certifies.
fn certified_function() -> String {
    let (text, manifest) = committed();
    let register = Register::parse(Path::new(REGISTER), &text).expect("the register parses");
    let kappas = manifest_at(&root(), manifest).kappas();
    register
        .rows
        .iter()
        .find(|(k, r)| {
            kappas.contains(*k)
                && matches!(r.status, uorust::register::Status::Lifted(_))
                && uorust::certify::in_scope(&r.function)
        })
        .map(|(_, r)| r.function.clone())
        .expect("the committed register has a certified translator function")
}

#[test]
fn a_certified_entry_is_refused_ue_18() {
    let (text, _) = committed();
    let function = certified_function();
    let refusal = planted(
        "certified",
        &text,
        Some(&inventory(&[&function])),
        &text,
        None,
    )
    .expect_err("an entry for a certified function is refused");
    assert!(
        refusal.contains(&format!("{function}: certified at the head")),
        "{refusal}"
    );
    // A certified function of the parent that no longer lifts is refused, listed or not.
    let lifted = format!("function = \"{function}\"\n");
    let block = text
        .split("\n\n")
        .find(|b| b.starts_with("[[lifted]]") && b.contains(&lifted))
        .expect("the certified function's row");
    let kappa = block
        .lines()
        .find_map(|l| l.strip_prefix("kappa = \""))
        .and_then(|k| k.strip_suffix('"'))
        .expect("its κ");
    let lost = text.replace(
        block,
        &format!("[[residue]]\nkappa = \"{kappa}\"\nfunction = \"{function}\"\nreason = \"mir\"\ndetail = \"planted\""),
    );
    let listed = planted(
        "lost-listed",
        &lost,
        Some(&inventory(&[&function])),
        &text,
        None,
    )
    .expect_err("a lost function is refused listed");
    assert!(
        listed.contains(&format!("{function}: the base certified it")),
        "{listed}"
    );
    let unlisted =
        planted("lost", &lost, None, &text, None).expect_err("a lost function is refused unlisted");
    assert!(unlisted.contains("no longer lift"), "{unlisted}");
}

#[test]
fn patterns_counts_and_unbounded_entries_are_refused_ue_18() {
    let (text, _) = committed();
    let one = format!("{text}{}", residue(LISTED, 1));
    for (label, exceptions, reason) in [
        (
            "glob",
            inventory(&["uorust::mir::lower::*"]),
            "not one exact crate path",
        ),
        (
            "prefix",
            inventory(&["uorust::mir::"]),
            "not one exact crate path",
        ),
        (
            "count",
            inventory(&[LISTED]).replace("expiry = ", "count = 17\nexpiry = "),
            "keys outside the schema",
        ),
        (
            "total",
            format!("allowed = 516\n{}", inventory(&[LISTED])),
            "keys outside the schema",
        ),
        (
            "limit",
            inventory(&[LISTED, UNLISTED, "uorust::mir::lower::third"]),
            "allows 2 entries and 3 are listed",
        ),
        (
            "scope",
            inventory(&["uorust::registry::f"]),
            "outside the translator",
        ),
        (
            "expiry",
            inventory(&[LISTED]).replace("remove when certified", "never"),
            "expiry is not",
        ),
    ] {
        let refusal = planted(label, &one, Some(&exceptions), &text, None)
            .expect_err("a malformed inventory is refused");
        assert!(refusal.contains(reason), "{label}: {refusal}");
    }
}

#[test]
fn an_entry_ends_only_when_its_function_certifies_ue_18() {
    let (text, _) = committed();
    let one = format!("{text}{}", residue(LISTED, 1));
    let listed = inventory(&[LISTED]);
    assert!(planted("kept", &one, Some(&listed), &one, Some(&listed)).is_ok());
    let refusal = planted("dropped", &one, Some(&inventory(&[])), &one, Some(&listed))
        .expect_err("an entry dropped while its function is uncertified is refused");
    assert!(
        refusal.contains(&format!("{LISTED}: its exception was dropped")),
        "{refusal}"
    );
    // Deleted with its function, the entry goes.
    assert!(planted("deleted", &text, Some(&inventory(&[])), &one, Some(&listed)).is_ok());
}
