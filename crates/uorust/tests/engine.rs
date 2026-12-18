//! The engine against its fixture, against this workspace, and against planted
//! defects (`UE-01` .. `UE-17`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use uorust::{Options, UorustError};

const STAMP: &str = "2026-11-11T00:00:00Z";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/uorust is two below the root")
        .to_path_buf()
}

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/thermostat")
}

fn golden() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/thermostat-prism")
}

fn options(name: &str) -> Options {
    Options {
        name: name.to_string(),
        last_modified: STAMP.to_string(),
        advisories: None,
        mir: None,
        limits: None,
        embedding: None,
    }
}

/// A projection; this workspace's runs the MIR path on its committed verdict
/// register, as `just register` and `just uorust` do.
fn project(root: &Path, name: &str) -> BTreeMap<String, Vec<u8>> {
    let mut options = options(name);
    if root == self::root() {
        options.mir = Some(mir_options(
            dumped(root, name),
            verdicts(&root.join("lift-verdicts.toml")),
            uorust::mir::Trial::Off,
        ));
    }
    uorust::project_workspace(root, &options).expect("projects")
}

/// Share the committed self-projection only among assertion-only consumers.
/// The determinism test still performs two independent calls to `project`.
/// Planted and mutable fixtures always project afresh.
fn assertion_project(root: &Path, name: &str) -> BTreeMap<String, Vec<u8>> {
    static SELF_PROJECTION: std::sync::OnceLock<BTreeMap<String, Vec<u8>>> =
        std::sync::OnceLock::new();
    if root == self::root() && name == "uorust" {
        SELF_PROJECTION.get_or_init(|| project(root, name)).clone()
    } else {
        project(root, name)
    }
}

/// The MIR of the workspace at `root`, dumped once per test run.
fn dumped(root: &Path, name: &str) -> PathBuf {
    static DUMPS: std::sync::Mutex<BTreeMap<String, PathBuf>> =
        std::sync::Mutex::new(BTreeMap::new());
    let mut dumps = DUMPS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    dumps
        .entry(name.to_string())
        .or_insert_with(|| {
            let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mir-{name}"));
            uorust::mir::dump(root, &out, &Default::default()).expect("the MIR dumps");
            out
        })
        .clone()
}

fn verdicts(path: &Path) -> uorust::mir::verdict::Verdicts {
    uorust::mir::verdict::Verdicts::read(path).expect("the verdict register parses")
}

fn mir_options(
    dumps: PathBuf,
    verdicts: uorust::mir::verdict::Verdicts,
    trial: uorust::mir::Trial,
) -> uorust::mir::MirOptions {
    uorust::mir::MirOptions {
        dumps,
        verdicts,
        trial,
        learned: BTreeMap::new(),
    }
}

/// The frontier without its lifted rows, which come last: what did not lift.
fn unlifted(files: &BTreeMap<String, Vec<u8>>) -> String {
    let frontier = text(files, "frontier.toml");
    frontier
        .split("\n[[lifted]]")
        .next()
        .unwrap_or_default()
        .to_string()
}

/// The rows of the array of tables `table` in a projection's frontier.
fn frontier_rows(files: &BTreeMap<String, Vec<u8>>, table: &str) -> Vec<toml::Value> {
    let frontier: toml::Value =
        toml::from_str(&text(files, "frontier.toml")).expect("frontier parses");
    frontier
        .get(table)
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default()
}

/// The `[[refusal]]` rows of `reason` in a projection's frontier, and the
/// count the work queue's `[[reason]]` row of that reason carries: read as
/// rows, so a reason text in the queue never counts as a refusal and a
/// refusal row is never stood in for by the queue's summary.
fn refused(files: &BTreeMap<String, Vec<u8>>, reason: &str) -> (usize, Option<i64>) {
    let of = |row: &toml::Value| row.get("reason").and_then(|v| v.as_str()) == Some(reason);
    let rows = frontier_rows(files, "refusal")
        .iter()
        .filter(|r| of(r))
        .count();
    let queued: Vec<i64> = frontier_rows(files, "reason")
        .iter()
        .filter(|r| of(r))
        .map(|r| {
            r.get("refusals")
                .and_then(|v| v.as_integer())
                .expect("a queue row counts its refusals")
        })
        .collect();
    assert!(queued.len() <= 1, "{reason} is queued twice: {queued:?}");
    (rows, queued.first().copied())
}

/// The reasons of the `[[residue]]` rows of `function`.
fn residue_reasons(files: &BTreeMap<String, Vec<u8>>, function: &str) -> Vec<String> {
    frontier_rows(files, "residue")
        .iter()
        .filter(|r| r.get("function").and_then(|v| v.as_str()) == Some(function))
        .filter_map(|r| r.get("reason").and_then(|v| v.as_str()))
        .map(str::to_string)
        .collect()
}

fn text(files: &BTreeMap<String, Vec<u8>>, path: &str) -> String {
    String::from_utf8(files.get(path).cloned().unwrap_or_default()).expect("utf-8")
}

/// A scratch workspace, written fresh for one test.
fn scratch(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("uorust-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, body) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
        std::fs::write(path, body).expect("write");
    }
    dir
}

/// Lock a scratch workspace that has no registry dependency, offline:
/// `uorust mir` dumps only a locked workspace.
fn lock_offline(dir: &Path) {
    let run = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(dir)
        .output()
        .expect("cargo generate-lockfile");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

/// Lock a scratch workspace whose registry dependencies are pinned to exact
/// versions, and fetch them: a test's own pins are not this workspace's
/// locked crates, so no cache holds them unless fetched. Cargo checks each
/// archive against the index checksum the lock records.
fn lock_fetched(dir: &Path) {
    for args in [&["generate-lockfile"][..], &["fetch", "--locked"][..]] {
        let run = std::process::Command::new("cargo")
            .args(args)
            .current_dir(dir)
            .output()
            .expect("cargo");
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
}

#[test]
fn the_fixture_projects_to_the_committed_project_ue_01() {
    let files = project(&fixture(), "thermostat");
    if let Err(error) = uorust::check(&golden(), &files) {
        panic!(
            "{error}\nregenerate with: cargo run -p uorust -- project \
             crates/uorust/tests/fixtures/thermostat --out \
             crates/uorust/tests/fixtures/thermostat-prism --name thermostat \
             --last-modified {STAMP}"
        );
    }
    // And nothing stale lingers beside it: every committed file is projected.
    let manifest = std::fs::read_to_string(golden().join(uorust::MANIFEST)).expect("manifest");
    assert_eq!(manifest.lines().count() + 1, files.len());
}

#[test]
fn projections_are_byte_identical_ue_02() {
    for (root, name) in [(fixture(), "thermostat"), (root(), "uorust")] {
        let first = project(&root, name);
        let second = project(&root, name);
        assert_eq!(first, second, "{name} projects differently twice");
        assert!(first.contains_key("src/Architecture.lex.tex"));
    }
}

#[test]
fn ambiguity_is_refused_with_a_typed_open_claim_ue_03() {
    let dir = scratch(
        "ue03",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"amb\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
            ),
            (
                "src/lib.rs",
                "//! Planted defects.\npub mod a;\npub mod b;\npub use a::*;\n\n/// Calls go.\npub fn run() -> u8 {\n    go()\n}\n\n/// Picks an implementation by its argument's type.\npub fn pick(p: a::Pair) -> a::Wide {\n    a::Wide::from(p.0)\n}\n",
            ),
            (
                "src/a.rs",
                "/// One.\npub fn go() -> u8 {\n    1\n}\n\n/// A byte.\npub struct Pair(pub u8);\n\n/// A wide value.\npub struct Wide(pub u32);\n\nimpl From<u8> for Wide {\n    fn from(x: u8) -> Wide {\n        Wide(u32::from(x))\n    }\n}\n\nimpl From<u16> for Wide {\n    fn from(x: u16) -> Wide {\n        Wide(u32::from(x) + 1)\n    }\n}\n\n/// Both a state and an error.\n#[derive(Debug)]\npub enum LoadState {\n    /// Idle.\n    Idle,\n    /// Done.\n    Done,\n}\n\nimpl std::fmt::Display for LoadState {\n    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n        write!(f, \"{self:?}\")\n    }\n}\n\nimpl std::error::Error for LoadState {}\n",
            ),
            ("src/b.rs", "/// Two.\npub fn go() -> u8 {\n    2\n}\n"),
        ],
    );
    let files = project(&dir, "amb");
    let frontier = text(&files, "frontier.toml");
    // Each reason from a refusal row of its own, an open claim; the queue's
    // [[reason]] counts alone do not show one.
    let refusals: Vec<&str> = frontier
        .split("\n[[")
        .filter_map(|row| row.strip_prefix("refusal]]\n"))
        .collect();
    for reason in [
        "ambiguous-call",
        "ambiguous-fact",
        "feature-without-acceptance",
        "no-msrv",
    ] {
        assert!(
            refusals.iter().any(
                |row| row.lines().any(|l| l == format!("reason = \"{reason}\""))
                    && row.lines().any(|l| l == "status = \"open\"")
            ),
            "{reason} missing:\n{frontier}"
        );
    }
    // The ambiguous call is the one the written code leaves open: `p.0` is
    // a field, whose type the resolution does not read, and both `From`
    // implementations of the workspace can take it.
    let ambiguous = refusals
        .iter()
        .find(|row| row.contains("reason = \"ambiguous-call\""))
        .expect("an ambiguous-call row");
    assert!(
        ambiguous.contains("span = \"src/lib.rs:12\"")
            && ambiguous.contains("Wide::from")
            && ambiguous.contains("src/a.rs:13")
            && ambiguous.contains("src/a.rs:19"),
        "{ambiguous}"
    );
    let interface = text(&files, "src/Interface.lex.tex");
    assert!(
        !interface.contains("Foundation.Arch::Feature {"),
        "an unaccepted feature was emitted:\n{interface}"
    );
    let behavior = text(&files, "src/Behavior.lex.tex");
    assert!(!behavior.contains("LoadStateFailure"), "{behavior}");
    assert!(!text(&files, "src/Design.lex.tex").contains("LoadState"));
    let quality = text(&files, "src/Quality.lex.tex");
    assert!(!quality.contains("MinimumRustMinor"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_call_admission_resolves_lifts_as_the_function_it_resolves_to() {
    // `go` of the root module is `a::go`, through the glob import: one
    // function by the language's name resolution, which admission and the
    // lift both read it by.
    let dir = scratch(
        "glob-call",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"amb\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"1.70\"\n\n[workspace]\n",
            ),
            (
                "src/lib.rs",
                "//! A glob import.\npub mod a;\npub mod b;\npub use a::*;\n\n/// Calls go.\npub fn run() -> u8 {\n    go()\n}\n",
            ),
            ("src/a.rs", "/// One.\npub fn go() -> u8 {\n    1\n}\n"),
            ("src/b.rs", "/// Two.\npub fn go() -> u8 {\n    2\n}\n"),
        ],
    );
    let files = project(&dir, "amb");
    let _ = std::fs::remove_dir_all(&dir);
    let frontier = text(&files, "frontier.toml");
    assert!(!frontier.contains("ambiguous-call"), "{frontier}");
    assert!(
        frontier.contains("[lift]\nfunctions = 3\nlifted = 3\nresidue = 0\n"),
        "{frontier}"
    );
    let behavior = text(&files, "src/Behavior.lex.tex");
    let run = behavior
        .split("definition{")
        .find(|d| d.contains("name: run,"))
        .unwrap_or_else(|| panic!("run is not lifted:\n{behavior}"));
    assert!(run.contains("body: (aGo)}"), "run calls another go:\n{run}");
}

#[test]
fn the_floor_lifts_and_the_rest_is_typed_residue_ue_04() {
    let files = project(&fixture(), "thermostat");
    let behavior = text(&files, "src/Behavior.lex.tex");
    for name in ["shouldHeat", "withinBand", "nextMode", "halt"] {
        assert!(
            behavior.contains(&format!("name: {name},")),
            "{name}:\n{behavior}"
        );
    }
    assert!(behavior.contains("statement: ((shouldHeat 18 21) = true),"));
    assert!(behavior.contains("statement: ((withinBand 10 5 9) = false),"));
    assert!(behavior.contains("proof: decide{}"));
    assert!(behavior.contains("(prim quotient (low + high) 2 0 : Nat)"));
    let frontier = text(&files, "frontier.toml");
    // Arithmetic whose meaning is a build setting stays typed residue.
    let planted = scratch(
        "arith",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"arith\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            (
                "src/lib.rs",
                "/// Overflows.\npub fn mid(a: u32, b: u32) -> u32 {\n    (a + b) / 2\n}\n",
            ),
        ],
    );
    let planted_files = project(&planted, "arith");
    assert_eq!(
        residue_reasons(&planted_files, "arith::mid"),
        ["arithmetic"],
        "{}",
        text(&planted_files, "frontier.toml")
    );
    let _ = std::fs::remove_dir_all(planted);
    // The I/O shell is an effect row, not residue: `load_target` reads a file
    // and `target_from_env` reads the environment, directly or through it.
    let effect = |function: &str, needle: &str| {
        frontier
            .split("[[effect]]")
            .skip(1)
            .any(|row| row.contains(&format!("function = \"{function}\"")) && row.contains(needle))
    };
    assert!(
        effect(
            "thermo_core::config::load_target",
            "Fs effect: fs::read_to_string"
        ),
        "{frontier}"
    );
    assert!(
        residue_reasons(&files, "thermo_core::config::load_target").is_empty(),
        "{frontier}"
    );
}

#[test]
fn every_failure_is_a_typed_variant_ue_06() {
    let missing = std::env::temp_dir().join("uorust-ue06-does-not-exist");
    assert!(matches!(
        uorust::project_workspace(&missing, &options("x")),
        Err(UorustError::Io { .. })
    ));

    let empty = scratch("ue06-empty", &[("README", "no manifest\n")]);
    assert!(matches!(
        uorust::project_workspace(&empty, &options("x")),
        Err(UorustError::CargoMetadata(_))
    ));
    assert!(matches!(
        uorust::commit_time(&empty),
        Err(UorustError::NoTimestamp)
    ));

    let bad_lock = scratch(
        "ue06-lock",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"l\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
            ),
            ("src/lib.rs", "//! L.\n"),
            ("Cargo.lock", "this is = = not toml\n"),
        ],
    );
    assert!(matches!(
        uorust::project_workspace(&bad_lock, &options("x")),
        Err(UorustError::Malformed { .. })
    ));

    let bad_stamp = Options {
        name: "x".into(),
        last_modified: "yesterday".into(),
        advisories: None,
        mir: None,
        limits: None,
        embedding: None,
    };
    assert!(matches!(
        uorust::project_workspace(&fixture(), &bad_stamp),
        Err(UorustError::BadTimestamp(_))
    ));

    let foreign = scratch("ue06-foreign", &[("notes.txt", "mine\n")]);
    let files = project(&fixture(), "thermostat");
    assert!(matches!(
        uorust::write(&foreign, &files),
        Err(UorustError::ForeignOutput(_))
    ));

    let out = std::env::temp_dir().join(format!("uorust-ue06-out-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    uorust::write(&out, &files).expect("writes into an absent directory");
    uorust::write(&out, &files).expect("rewrites its own projection");
    uorust::check(&out, &files).expect("a fresh write is current");
    std::fs::write(out.join("src/Behavior.lex.tex"), "planted\n").expect("plant");
    match uorust::check(&out, &files) {
        Err(UorustError::Stale(paths)) => assert_eq!(paths, vec!["src/Behavior.lex.tex"]),
        other => panic!("expected Stale, got {other:?}"),
    }
    for dir in [empty, bad_lock, foreign, out] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn vv_runs_the_sdk_checks_on_both_projections_ue_07() {
    let justfile = std::fs::read_to_string(root().join("Justfile")).expect("Justfile");
    let vv = justfile
        .lines()
        .find(|l| l.starts_with("vv:"))
        .expect("a vv recipe");
    assert!(vv.split_whitespace().any(|w| w == "uorust"), "{vv}");
    let recipe: String = justfile
        .split("\nuorust:\n")
        .nth(1)
        .expect("a uorust recipe")
        .lines()
        .take_while(|l| l.starts_with("    ") || l.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    for needle in [
        "check crates/uorust/tests/fixtures/thermostat",
        "cd crates/uorust/tests/fixtures/thermostat-prism && lexlean fmt --check && lexlean lock --check && lexlean verify && prismpm check",
        "for lib in crates/uorust/tests/fixtures/thermostat-prism/library/*/; do (cd \"$lib\" && lexlean fmt --check && lexlean lock --check && prismpm check && prismpm verify) || exit 1; done",
        "project . --out target/uorust-self",
        "cd target/uorust-self && lexlean fmt --check && lexlean lock --check && lexlean verify && prismpm check",
        "--advisories crates/uorust/tests/fixtures/advised/advisory-db",
        "cd target/uorust-advised && lexlean fmt --check && lexlean lock --check && lexlean verify && prismpm check",
    ] {
        assert!(recipe.contains(needle), "the uorust recipe lacks `{needle}`:\n{recipe}");
    }
}

#[test]
fn pub_trait_methods_are_interface_calls_ue_08() {
    let files = project(&fixture(), "thermostat");
    let interface = text(&files, "src/Interface.lex.tex");
    for call in ["Read", "Calibrated"] {
        assert!(
            interface.contains(&format!("name: callThermoCoreSensorSensor{call},")),
            "{interface}"
        );
    }
    let feature = interface
        .split("definition{")
        .find(|d| d.contains("name: featureThermoCoreSensor,"))
        .expect("the sensor module is a feature");
    assert!(feature.contains("\"Interface::callThermoCoreSensorSensorRead\""));
    assert!(feature.contains("\"Interface::callThermoCoreSensorSensorCalibrated\""));
    assert!(
        feature
            .contains("\"Interface::acThermoCoreThermoCoreSensorTestsAFixedSensorReadsItsValue\""),
        "{feature}"
    );
}

#[test]
fn each_module_is_an_opm_view_ue_09() {
    let files = project(&fixture(), "thermostat");
    let design = text(&files, "src/Design.lex.tex");
    for view in [
        "opmModuleLibThermoCore",
        "opmModuleLibThermoCoreConfig",
        "opmModuleLibThermoCoreSensor",
        "opmModuleBinThermo",
    ] {
        assert!(design.contains(&format!("name: {view},")), "{view}");
    }
    let zoom = design
        .split("definition{")
        .find(|d| d.contains("name: opmModuleLibThermoCoreConfigZoom"))
        .expect("load_target zooms into parse_target");
    assert!(zoom.contains("process := \"Design::processThermoCoreConfigLoadTarget\""));
    assert!(zoom.contains("subprocess := \"Design::processThermoCoreConfigParseTarget\""));
    assert!(design.contains("name: opmModuleLibThermoCoreConfigInvokesThermoCoreConfigLoadTargetThermoCoreConfigParseTarget,"));
}

#[test]
fn engine_modules_have_their_own_titles_ue_10() {
    let files = project(&fixture(), "thermostat");
    for (module, title) in [
        ("src/Behavior.lex.tex", "Lifted Rust behavior"),
        ("src/SupplyChain.lex.tex", "Locked supply chain"),
    ] {
        let source = text(&files, module);
        assert!(source.contains("\\useglossary{uorust.titles@1.0.0}"));
        assert!(source.contains(&format!("\\title{{{title}}}")), "{source}");
    }
    for path in ["lexlean.toml", "lexlean.lock"] {
        assert!(text(&files, path).contains("language/uorust.titles"));
    }
    let surfaces: String = ["behavior", "supply-chain"]
        .iter()
        .map(|e| text(&files, &format!("language/uorust.titles/entries/{e}.toml")))
        .collect();
    assert!(surfaces.contains("surface = \"Lifted Rust behavior\""));
    assert!(surfaces.contains("surface = \"Locked supply chain\""));
}

#[test]
fn the_widened_lift_covers_the_fixture_ue_11() {
    let files = project(&fixture(), "thermostat");
    let behavior = text(&files, "src/Behavior.lex.tex");
    for (name, needle) in [
        (
            "width",
            "(prim subtract (project band high) (project band low) : Nat)",
        ),
        ("checkedMidpoint", "<? 4294967296)"),
        ("tick", "(prim remainder (counter + 1) 256 0 : Nat)"),
        (
            "shortfall",
            "(prim subtract (project band low) current : Nat)",
        ),
        ("freezing", "(prim less_than (0 : Int64) outdoor : Bool)"),
        (
            "delta",
            "(prim checked_subtract after before : (Option Int64))",
        ),
        ("checkedValue", "(record TupleBandBool {item0 := band"),
        ("isCelsius", "(prim equal unit \"C\" : Bool)"),
        ("holdsOff", "mutual: holdsOffMutual"),
        (
            "steady",
            "(if coldArg then (if occupied then false else true)",
        ),
        ("hasLine", "(let lines : (List String) := (nil String);"),
        ("phasesOff", "measure: (size_of_list_Phase phases)"),
        (
            "phaseOff",
            "(match phase | Phase.mk label step => (holdsOff step))",
        ),
        (
            "clamped",
            "(let state1 : TupleBoolNat := (if (value <? (project band low))",
        ),
        ("above", "recursive_argument: readings"),
        ("firstReading", "(prim index readings 0 : (Option Nat))"),
        ("targetOr", "| Option.some"),
        ("heatFor", "(ctor Result.error [Bool, ConfigError]"),
        ("fanLabel", "(if (speed =? 0) then \"off\""),
        (
            "labelled",
            "(prim join (prim append (cons value (nil String)) (cons \" \" (cons unit (nil String))) : (List String)) \"\" : String)",
        ),
    ] {
        let decl = behavior
            .split("definition{")
            .find(|d| d.contains(&format!("name: {name},")))
            .unwrap_or_else(|| panic!("{name} is lifted:\n{behavior}"));
        assert!(decl.contains(needle), "{name} lacks {needle}:\n{decl}");
    }
    assert!(behavior.contains("name: Band,"));
    assert!(behavior.contains("statement: ((freezing (-3 : Int64)) = true),"));
    assert!(behavior.contains("axioms: [propext]"));
    let frontier = unlifted(&files);
    assert!(!frontier.contains("function = \"thermo_core::midpoint\""));
    assert!(
        !frontier.contains("function = \"thermo_core::band::"),
        "{frontier}"
    );
}

#[test]
fn iterator_chains_methods_and_maps_lift_ue_15() {
    let files = project(&fixture(), "thermostat");
    let behavior = text(&files, "src/Behavior.lex.tex");
    let decl = |name: &str| -> String {
        behavior
            .split("definition{")
            .find(|d| d.contains(&format!("name: {name},")))
            .unwrap_or_else(|| panic!("{name} is lifted:\n{behavior}"))
            .to_string()
    };
    for (name, needle) in [
        ("roomIsCold", "parameters: [selfValue : Room, floor : Nat]"),
        ("roomReread", "result: Room,"),
        ("roomLabel", "then \"unnamed\" else"),
        ("namesMap1", "recursive_argument: items"),
        ("names", "(namesMap1 rooms)"),
        ("coldFilter1", "(roomIsCold room floor)"),
        ("anyColdAny1", "then true else"),
        ("allWithinAll1", "else false"),
        ("firstColdFind1", "(ctor Option.some [Room] room)"),
        ("highestFold1", "| List.nil => best"),
        (
            "coldCount",
            "(prim length (coldCountFilter1 rooms floor) : Nat)",
        ),
        ("scheduledContains1", "(prim equal item"),
        ("roll", "(prim join (names rooms) \", \" : String)"),
        ("pairs", "axioms: [Classical.choice, Quot.sound, propext]"),
        ("targetOf", "| Option.none => 18"),
        ("roomsOf", "(List TupleStringNat)"),
        ("hasTarget", "(hasTargetHas1 targets room)"),
        ("closed", "(closedContains1 rooms room)"),
        ("labelWidth", "(prim length label : Nat)"),
        ("clamp", "(let low : Nat := (project pair"),
        ("blank", "body: \"\""),
        ("nextMode", "coldArg : Bool"),
        ("coldNamesLoop1", "recursive_argument: items"),
        ("coldNames", "(coldNamesLoop1 rooms"),
        ("reportLoop1", "(record TupleStringNat {item0 := "),
        ("report", "(reportLoop1 rooms (record TupleStringNat"),
        ("readingsOfLoop1", "(prim append state"),
        // A mutual family: a struct joins its enum as an inductive of one
        // constructor, read through accessors, and recursion over it is
        // well-founded on its size.
        ("phaseLabel", "(field_Phase_label phase)"),
        ("hold", "(ctor Phase.mk label (ctor Step.Hold target))"),
        ("size_of_Step", "mutual: SizeOfPhase"),
        ("occupiedTarget", "measure: (size_of_Step step)"),
        ("isFinal", "| Menu.Choose"),
        // A lifetime parameter is erased.
        ("labelOr", "parameters: [phase : Phase, fallback : String]"),
        // An ordered set or map is built by a sorted insert.
        ("labels", "(labelsLoop1 phases out)"),
        (
            "labelsInsert1",
            "then (cons head1 rest1) else (if (prim less_than item1 head1 : Bool)",
        ),
        ("heldTargetsInsert1", "then (cons item1 rest1) else"),
        // format! holes of naturals, booleans and constants.
        ("describe", "(Prelude::natDecimal target)"),
        ("describe", "(if sequence then \"true\" else \"false\")"),
        ("describe", "(cons (heldUnit) "),
        // A while loop is a walk measured by its bound less its cursor,
        // with the theorem that each step decreases it.
        (
            "everyOtherLoop1",
            "measure: (prim subtract (prim length rooms : Nat) at1 : Nat)",
        ),
        (
            "everyOtherLoop1",
            "(everyOtherLoop1 (at1 + 2) (everyOtherStep1 at1 state1 rooms) rooms)",
        ),
        ("firstRoomsLoop1", "evidence: [decreases_firstRoomsLoop1_0]"),
        // A family held in an option of a struct of a list is measured through it.
        ("size_of_option_Floor", "(1 + (size_of_Floor x0))"),
        ("annexedRoom", "measure: (size_of_Plan plan)"),
        // A function parameter is applied; a closure passed for one is its
        // lambda, with the captures it reads.
        ("renamedMap1", "(apply name room)"),
        ("prefixed", "(fun [prefix] (room : String) =>"),
        // `m.entry(k).or_default().push(v)` reads the entry, updates it
        // and inserts it back.
        (
            "byReadingPart1",
            "(match (byReadingGet1 state1 (project room reading))",
        ),
        // A struct written through the crate's modules is the crate's.
        (
            "openingBand",
            "(record Band {low := (project room reading), high := target})",
        ),
        // `()` is LexLean's Unit.
        ("validate", "(ctor Result.ok [Unit, String] ())"),
    ] {
        let d = decl(name);
        assert!(d.contains(needle), "{name} lacks {needle}:\n{d}");
    }
    let frontier = unlifted(&files);
    assert!(!frontier.contains("thermo_core::roster::"), "{frontier}");
    assert!(!frontier.contains("thermo_core::schedule::"), "{frontier}");
    // A pair that names a data enum is a product, which the enum may hold.
    assert!(behavior.contains("{name: Submenu, fields: [(List (String * Menu))]}"));
    assert!(behavior.contains("statement: ((step = (ctor Step.Either occupied rest)) -> ((size_of_Step occupied) < (size_of_Step step)))"));
}

#[test]
fn advisories_are_risks_on_the_supply_chain_ue_12() {
    let advised = root().join("crates/uorust/tests/fixtures/advised");
    let db = advised.join("advisory-db");
    let with_db = Options {
        advisories: Some(db.clone()),
        ..options("advised")
    };
    let files = uorust::project_workspace(&advised, &with_db).expect("projects");
    let security = text(&files, "src/Security.lex.tex");
    for id in ["20180018", "20190009", "20190012", "20210003"] {
        assert!(
            security.contains(&format!("name: riskAdvisoryRustsec{id}V0p6p9,")),
            "{id}:\n{security}"
        );
    }
    // 0.6.9 is patched against RUSTSEC-2018-0003.
    assert!(!security.contains("Rustsec20180003"));
    // deny.toml ignores RUSTSEC-2018-0018 with a reason: an accepted risk, no control.
    assert!(security.contains("name: acceptedThreatAdvisoryRustsec20180018V0p6p9,"));
    assert!(!security.contains("name: controlAdvisoryRustsec20180018V0p6p9,"));
    // The others are answered by the advisory gate, which fails today.
    let measurement = security
        .split("definition{")
        .find(|d| d.contains("name: measurementAdvisoryRustsec20190012V0p6p9,"))
        .expect("a measurement");
    assert!(measurement.contains("passed := false"), "{measurement}");
    let frontier = text(&files, "frontier.toml");
    assert!(!frontier.contains("advisories-unconsulted"), "{frontier}");

    // Without a database, the frontier says no advisory was consulted.
    let files = project(&advised, "advised");
    assert_eq!(
        refused(&files, "advisories-unconsulted"),
        (1, Some(1)),
        "{}",
        text(&files, "frontier.toml")
    );
    assert!(!text(&files, "src/Security.lex.tex").contains("Advisory"));

    // Without deny.toml, an advisory nothing answers is refused, not modeled.
    let copy = scratch(
        "ue12",
        &[
            (
                "Cargo.toml",
                &std::fs::read_to_string(advised.join("Cargo.toml")).expect("manifest"),
            ),
            (
                "Cargo.lock",
                &std::fs::read_to_string(advised.join("Cargo.lock")).expect("lock"),
            ),
            (
                "src/lib.rs",
                &std::fs::read_to_string(advised.join("src/lib.rs")).expect("lib"),
            ),
        ],
    );
    let bare = Options {
        advisories: Some(db),
        ..options("advised")
    };
    let files = uorust::project_workspace(&copy, &bare).expect("projects");
    let frontier = text(&files, "frontier.toml");
    // Four refusals, one per advisory, and the work queue counts them.
    assert_eq!(
        refused(&files, "unanswered-advisory"),
        (4, Some(4)),
        "{frontier}"
    );
    assert!(!text(&files, "src/Security.lex.tex").contains("Advisory"));
    let _ = std::fs::remove_dir_all(copy);
}

#[test]
fn every_feature_of_this_workspace_is_accepted_ue_13() {
    let files = assertion_project(&root(), "uorust");
    let frontier = text(&files, "frontier.toml");
    assert!(
        !frontier.contains("feature-without-acceptance"),
        "{frontier}"
    );
    let interface = text(&files, "src/Interface.lex.tex");
    // `uorust mir` and the module `uorust::mir` are two features, told apart.
    for feature in [
        "featureRepoModelCodegen",
        "featureXtaskMain",
        "featureUorustMir",
        "featureUorustCommandMir",
    ] {
        assert!(
            interface.contains(&format!("name: {feature},")),
            "{feature}"
        );
    }
}

/// The `definition{...}` records of the given module texts, by name.
fn records(files: impl IntoIterator<Item = String>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for body in files {
        for chunk in body.split("definition{").skip(1) {
            let first = chunk.lines().next().unwrap_or_default();
            let record = if first.contains("body:") {
                first
            } else {
                chunk.split("\n}").next().unwrap_or_default()
            };
            let Some(name) = record.split("name: ").nth(1) else {
                continue;
            };
            let name: String = name
                .chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect();
            out.insert(name, record.to_string());
        }
    }
    out
}

/// A `key := "value"` field of a rendered record.
fn field<'a>(record: &'a str, key: &str) -> &'a str {
    let start = record
        .find(&format!("{key} := \""))
        .unwrap_or_else(|| panic!("no {key} in {record}"))
        + key.len()
        + 5;
    let end = record[start..].find('"').expect("closing quote");
    &record[start..start + end]
}

#[test]
fn the_self_projection_reproduces_the_hand_model_ue_14() {
    let app = root().join("app/src");
    let hand_files: Vec<String> = std::fs::read_dir(&app)
        .expect("app/src")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.to_string_lossy().ends_with(".lex.tex"))
        .map(|path| std::fs::read_to_string(path).expect("hand module"))
        .collect();
    let hand = records(hand_files);
    let files = assertion_project(&root(), "uorust");
    let derived = records(
        files
            .iter()
            .filter(|(path, _)| path.starts_with("src/") && path.ends_with(".lex.tex"))
            .map(|(_, bytes)| String::from_utf8(bytes.clone()).expect("utf-8")),
    );

    let table: toml::Value = toml::from_str(
        &std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixpoint.toml"),
        )
        .expect("fixpoint.toml"),
    )
    .expect("fixpoint.toml parses");
    let rows = |key: &str| {
        table
            .get(key)
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default()
    };
    let get = |row: &toml::Value, key: &str| -> String {
        row.get(key)
            .and_then(|v| v.as_str())
            .expect(key)
            .to_string()
    };

    // Each pair whose two records do not both state the fact is drift.
    let mut drift = Vec::new();
    let mut accounted = std::collections::BTreeSet::new();
    for row in rows("pair") {
        let (h, d, fact) = (get(&row, "hand"), get(&row, "derived"), get(&row, "fact"));
        accounted.insert(h.clone());
        for (side, name, set) in [("hand", &h, &hand), ("derived", &d, &derived)] {
            match set.get(name) {
                None => drift.push(format!("{side} record {name} is missing")),
                Some(body) if !body.contains(&fact) => {
                    drift.push(format!("{side} record {name} does not state `{fact}`"));
                }
                Some(_) => {}
            }
        }
    }
    for row in rows("outside") {
        let h = get(&row, "hand");
        assert!(
            hand.contains_key(&h),
            "outside row names no hand record: {h}"
        );
        assert!(
            !get(&row, "reason").is_empty(),
            "{h} is outside without a reason"
        );
        // The reason is typed, and what each kind claims is checked.
        let body = &hand[&h];
        match get(&row, "kind").as_str() {
            "external-system" => assert!(
                body.contains("ComponentKind.externalSystem"),
                "{h} is outside as an external system but is not one"
            ),
            "private-stage" => {
                let module = get(&row, "module");
                let lib = std::fs::read_to_string(root().join("crates/uorust/src/lib.rs"))
                    .expect("lib.rs");
                assert!(
                    lib.lines().any(|l| l == format!("mod {module};")),
                    "{h} names {module}, which is not a private module of the library"
                );
            }
            "outside-rust" => {
                let path = root().join(get(&row, "path"));
                assert!(path.exists(), "{h} names a path that does not exist");
                let mut stack = vec![path];
                while let Some(at) = stack.pop() {
                    if at.is_dir() {
                        if at.ends_with("target")
                            || at.file_name().is_some_and(|n| {
                                n.to_string_lossy().starts_with('.') && n != ".github"
                            })
                        {
                            continue;
                        }
                        for entry in std::fs::read_dir(&at).expect("dir") {
                            stack.push(entry.expect("entry").path());
                        }
                    } else {
                        assert!(
                            at.extension().is_none_or(|e| e != "rs"),
                            "{h} is outside the Rust code, but {} is Rust",
                            at.display()
                        );
                    }
                }
            }
            "run-time" => {
                let gate = get(&row, "gate");
                let ids = std::fs::read_to_string(root().join("model/ids.toml")).expect("ids");
                let just = std::fs::read_to_string(root().join("Justfile")).expect("Justfile");
                assert!(
                    ids.contains(&format!("id = \"{gate}\""))
                        || just.lines().any(|l| l.starts_with(&format!("{gate}:"))),
                    "{h} names a gate, {gate}, that is neither a register ID nor a recipe"
                );
            }
            "reviewer-judgement" => assert!(
                h.starts_with("modeledThreat") || h.starts_with("modeledControl"),
                "{h} is a reviewer's judgement but not a modeled threat or control"
            ),
            "this-gate" => assert_eq!(h, "measureSelfModelDrift", "{h} is not this gate's measure"),
            other => panic!("{h} is outside with an untyped kind {other}"),
        }
        assert!(
            accounted.insert(h.clone()),
            "{h} is both paired and outside"
        );
    }
    // Every hand record of a checked kind is accounted for, one way or the other.
    let checked: Vec<String> = rows("checked")
        .iter()
        .map(|v| v.as_str().expect("prefix").to_string())
        .collect();
    for name in hand.keys() {
        let kind = checked.iter().find(|prefix| {
            name.strip_prefix(prefix.as_str())
                .and_then(|rest| rest.chars().next())
                .is_some_and(|c| c.is_ascii_uppercase())
        });
        if kind.is_some() && !accounted.contains(name) {
            drift.push(format!("hand record {name} is neither paired nor outside"));
        }
    }

    // The route table: the hand model's `routes`, in order, is uorust::ROUTES.
    let routes = &hand.get("routes").expect("hand routes")[..];
    let hand_routes: Vec<[String; 4]> = routes
        .split("record Route {")
        .skip(1)
        .map(|r| {
            let r = r.split('}').next().unwrap_or_default();
            ["id", "rustFact", "prismRecord", "facet"].map(|k| field(r, k).to_string())
        })
        .collect();
    let code_routes: Vec<[String; 4]> = uorust::ROUTES
        .iter()
        .map(|r| [r.id, r.rust_fact, r.prism_record, r.facet].map(str::to_string))
        .collect();
    if hand_routes != code_routes {
        drift.push(format!(
            "route table differs:\nhand {hand_routes:?}\ncode {code_routes:?}"
        ));
    }

    assert!(
        hand.get("measureSelfModelDrift")
            .is_some_and(|m| m.contains("threshold := 0")),
        "the hand model's drift threshold is 0"
    );
    assert!(
        drift.is_empty(),
        "self-model drift {}:\n{}",
        drift.len(),
        drift.join("\n")
    );
}

#[test]
fn no_lifted_kappa_turns_unlifted_ue_16() {
    use uorust::register::{admit, Register};
    // The incumbent registers: the committed fixture frontier and this
    // workspace's committed lift register.
    for (root, name, incumbent) in [
        (root(), "uorust", root().join("frontier.toml")),
        (fixture(), "thermostat", golden().join("frontier.toml")),
    ] {
        let files = assertion_project(&root, name);
        // Typed, keyed by κ, every function once.
        let candidate = uorust::lift_register(&files).expect("the frontier is a register");
        let committed = std::fs::read_to_string(&incumbent).expect("the committed register");
        let incumbent =
            Register::parse(&incumbent, &committed).expect("the committed register parses");
        let regressed = admit(&incumbent, &candidate, false);
        assert!(
            regressed.is_empty(),
            "{name}: lifted κ decided otherwise:\n{}",
            regressed.join("\n")
        );
        if name == "uorust" {
            assert!(
                committed == candidate.to_text(),
                "frontier.toml is not this workspace's lift register; run `just register`"
            );
        }
        let frontier: toml::Value =
            toml::from_str(&text(&files, "frontier.toml")).expect("frontier parses");
        let rows = |table: &str| {
            frontier
                .get(table)
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default()
        };
        for row in &rows("residue") {
            for field in ["function", "span", "reason", "detail"] {
                assert!(row.get(field).is_some(), "{name}: untyped residue {row}");
            }
        }
        // A divergence is a lifted row's alone, and it says where the
        // definition parts from the Rust function; the register keeps it.
        for table in ["residue", "foreign", "effect"] {
            for row in rows(table) {
                assert!(row.get("divergence").is_none(), "{name}: {row}");
            }
        }
        for row in rows("lifted") {
            if let Some(divergence) = row.get("divergence") {
                assert!(
                    divergence.as_str().is_some_and(|d| !d.trim().is_empty()),
                    "{name}: an empty divergence {row}"
                );
                let function = row.get("function").and_then(|v| v.as_str());
                assert!(
                    candidate
                        .rows
                        .values()
                        .any(|r| Some(r.function.as_str()) == function
                            && r.divergence.as_deref() == divergence.as_str()),
                    "{name}: the register drops the divergence of {row}"
                );
            }
        }
        for row in &rows("foreign") {
            let detail = row
                .get("detail")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            assert!(
                detail.contains(" crate with no LexLean model"),
                "{name}: {row}"
            );
        }
        // An effect row names the effect it performs or reaches.
        for row in rows("effect") {
            let effect = row
                .get("effect")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            assert!(
                effect.contains(" effect: ") || effect.contains("reaches an effect"),
                "{name}: an effect row without its effect: {row}"
            );
        }
    }
}

/// Every function of product code, counted from the source apart from the
/// engine: free functions, inherent and trait-impl methods and trait methods
/// at item level, outside `#[cfg(test)]` modules (inline, or out of line in
/// their own file or directory) and not `#[test]`, in the `src/` tree of
/// every package of the workspace at `root` ([`members`]).
fn product_functions(root: &Path) -> Vec<String> {
    fn cfg_test(attrs: &[syn::Attribute]) -> bool {
        attrs.iter().any(|a| {
            a.path().is_ident("cfg")
                && quote::ToTokens::to_token_stream(a)
                    .to_string()
                    .contains("test")
        })
    }
    fn is_test(attrs: &[syn::Attribute]) -> bool {
        attrs
            .iter()
            .any(|a| a.path().segments.last().is_some_and(|s| s.ident == "test"))
    }
    /// The functions of `list`, and in `tests` the file and the directory of
    /// each out-of-line `#[cfg(test)] mod name;`, which lie in `dir`.
    fn items(
        list: &[syn::Item],
        at: &str,
        dir: &Path,
        out: &mut Vec<String>,
        tests: &mut Vec<PathBuf>,
    ) {
        for item in list {
            match item {
                syn::Item::Fn(f) if !is_test(&f.attrs) => out.push(format!("{at}{}", f.sig.ident)),
                syn::Item::Impl(i) => {
                    for m in &i.items {
                        if let syn::ImplItem::Fn(f) = m {
                            if !is_test(&f.attrs) {
                                out.push(format!("{at}impl {}", f.sig.ident));
                            }
                        }
                    }
                }
                syn::Item::Trait(t) => {
                    for m in &t.items {
                        if let syn::TraitItem::Fn(f) = m {
                            out.push(format!("{at}trait {}", f.sig.ident));
                        }
                    }
                }
                syn::Item::Mod(m) if !cfg_test(&m.attrs) => {
                    if let Some((_, inner)) = &m.content {
                        items(inner, at, &dir.join(m.ident.to_string()), out, tests);
                    }
                }
                syn::Item::Mod(m) if m.content.is_none() => {
                    assert!(
                        !m.attrs.iter().any(|a| a.path().is_ident("path")),
                        "{at}a #[path] test module this walker does not resolve"
                    );
                    let name = m.ident.to_string();
                    tests.push(dir.join(format!("{name}.rs")));
                    tests.push(dir.join(name));
                }
                _ => {}
            }
        }
    }
    fn walk(dir: &Path, top: bool, out: &mut Vec<PathBuf>) {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
            .expect("dir")
            .map(|e| e.expect("entry").path())
            .collect();
        entries.sort();
        if !top && entries.iter().any(|p| p.ends_with("Cargo.toml")) {
            return;
        }
        for path in entries {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if path.is_dir() {
                if !matches!(name, "target" | "fixtures") {
                    walk(&path, false, out);
                }
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    for package in members(root) {
        assert!(
            package.join("src").is_dir(),
            "{}: a member with no src/ tree",
            package.display()
        );
        let mut files = Vec::new();
        walk(&package.join("src"), true, &mut files);
        let (mut found, mut tests) = (Vec::new(), Vec::new());
        for path in &files {
            let text = std::fs::read_to_string(path).expect("source");
            let file = syn::parse_file(&text).expect("parses");
            // A module's children lie beside a crate root or a `mod.rs`, and
            // in the directory named after any other file.
            let parent = path.parent().expect("a directory");
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let root_file = matches!(stem, "lib" | "main" | "mod") || parent.ends_with("src/bin");
            let dir = if root_file {
                parent.to_path_buf()
            } else {
                parent.join(stem)
            };
            let mut functions = Vec::new();
            items(
                &file.items,
                &format!("{}: ", path.display()),
                &dir,
                &mut functions,
                &mut tests,
            );
            found.push((path, functions));
        }
        for (path, functions) in found {
            if !tests.iter().any(|t| path.starts_with(t)) {
                out.extend(functions);
            }
        }
    }
    out
}

/// The packages of the workspace whose root is `root`, as cargo decides
/// them and read apart from the engine (which asks `cargo metadata`): the
/// root itself when its manifest has a `[package]`, and every directory a
/// `workspace.members` entry names or matches, less `workspace.exclude`. A
/// package below `root` that is not a member is not this workspace's.
fn members(root: &Path) -> Vec<PathBuf> {
    let manifest: toml::Value = toml::from_str(
        &std::fs::read_to_string(root.join("Cargo.toml")).expect("the root manifest"),
    )
    .expect("the root manifest parses");
    let list = |key: &str| -> Vec<String> {
        manifest
            .get("workspace")
            .and_then(|w| w.get(key))
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
            .map(|v| v.as_str().expect("a path").to_string())
            .collect()
    };
    let excluded: Vec<PathBuf> = list("exclude").iter().map(|e| root.join(e)).collect();
    let mut out = Vec::new();
    if manifest.get("package").is_some() {
        out.push(root.to_path_buf());
    }
    for pattern in list("members") {
        let mut found = vec![root.to_path_buf()];
        for part in pattern.split('/').filter(|p| !p.is_empty() && *p != ".") {
            assert!(
                !part.contains("**") && !part.contains('['),
                "{pattern}: a member glob this reader does not expand"
            );
            let mut next = Vec::new();
            for dir in found {
                if !part.contains(['*', '?']) {
                    next.push(dir.join(part));
                    continue;
                }
                let mut matched: Vec<PathBuf> = std::fs::read_dir(&dir)
                    .expect("a member's parent")
                    .map(|e| e.expect("entry").path())
                    .filter(|p| p.is_dir())
                    .filter(|p| {
                        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                        glob_matches(part, name)
                    })
                    .collect();
                matched.sort();
                next.extend(matched);
            }
            found = next;
        }
        for dir in found {
            assert!(
                dir.join("Cargo.toml").is_file(),
                "{pattern}: {} is a member with no manifest",
                dir.display()
            );
            if !excluded.contains(&dir) && !out.contains(&dir) {
                out.push(dir);
            }
        }
    }
    out
}

/// Whether one path component `name` matches the glob component `pattern`
/// (`*` any run of characters, `?` one character), as cargo's member globs.
fn glob_matches(pattern: &str, name: &str) -> bool {
    fn at(p: &[char], n: &[char]) -> bool {
        match p.split_first() {
            None => n.is_empty(),
            Some(('*', rest)) => (0..=n.len()).any(|i| at(rest, &n[i..])),
            Some(('?', rest)) => !n.is_empty() && at(rest, &n[1..]),
            Some((c, rest)) => n.first() == Some(c) && at(rest, &n[1..]),
        }
    }
    let (p, n): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
    at(&p, &n)
}

/// Product code is what cargo makes a member of the workspace: the walker
/// reads the root manifest's `workspace.members` and `exclude` itself, so a
/// member with no row fails this test whatever its directory is called, and a
/// package that is not a member is not counted.
///
/// Left outside by that rule today, as an open row for a later projection of
/// that workspace under its own profile: the three packages the installed
/// Prism factory brings, none a member here. `prism-factory/host` declares
/// its own `[workspace]` and is upstream's factory host, held to upstream's
/// text by `prism-factory/upstream.toml` and `graph.py`; its one adapted file
/// is covered by the factory's own gate (UE-20), not by this lift register.
/// `prism-factory/certified/packages/rust-std/factory_plan` and
/// `factory_reweigh` are Rust that a LexLean production generated and that
/// `verify-artifact` replays byte for byte.
#[test]
fn every_function_of_product_code_has_exactly_one_row_ue_16() {
    // The walker's own rule, on a planted workspace: members by path and by
    // glob count, an excluded directory, a package that is not a member (its
    // own `[workspace]`, beside the members) and an out-of-line test module
    // do not.
    let package = |name: &str| format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n");
    let planted = scratch(
        "ue16-members",
        &[
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"crates/*\", \"tool\"]\nexclude = [\"crates/skipped\"]\n",
            ),
            ("crates/alpha/Cargo.toml", &package("alpha")),
            (
                "crates/alpha/src/lib.rs",
                "/// A.\npub fn alpha() {}\n/// T.\npub struct T;\nimpl T {\n    /// M.\n    pub fn method(&self) {}\n}\n",
            ),
            ("crates/beta/Cargo.toml", &package("beta")),
            (
                "crates/beta/src/lib.rs",
                "/// B.\npub fn beta() {}\nmod inner;\n#[cfg(test)]\nmod tests;\n",
            ),
            ("crates/beta/src/inner.rs", "/// I.\npub fn inner() {}\n"),
            ("crates/beta/src/tests.rs", "/// Only a test's.\npub fn helper() {}\n"),
            ("crates/beta/src/tests/deep.rs", "/// A test's too.\npub fn deep() {}\n"),
            ("crates/skipped/Cargo.toml", &package("skipped")),
            ("crates/skipped/src/lib.rs", "/// S.\npub fn skipped() {}\n"),
            ("tool/Cargo.toml", &package("tool")),
            ("tool/src/main.rs", "fn main() {}\n"),
            (
                "outside/host/Cargo.toml",
                &format!("{}\n[workspace]\n", package("host")),
            ),
            ("outside/host/src/lib.rs", "/// H.\npub fn host() {}\n"),
        ],
    );
    let names: Vec<String> = product_functions(&planted)
        .iter()
        .map(|f| f.rsplit(": ").next().unwrap_or_default().to_string())
        .collect();
    assert_eq!(
        names,
        ["alpha", "impl method", "inner", "beta", "main"],
        "{names:?}"
    );
    let _ = std::fs::remove_dir_all(planted);

    for (root, name) in [(root(), "uorust"), (fixture(), "thermostat")] {
        let files = assertion_project(&root, name);
        let frontier: toml::Value =
            toml::from_str(&text(&files, "frontier.toml")).expect("frontier parses");
        let mut rows: BTreeMap<String, Vec<&str>> = BTreeMap::new();
        for table in ["residue", "foreign", "effect", "lifted"] {
            for row in frontier
                .get(table)
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten()
            {
                let function = row
                    .get("function")
                    .and_then(|v| v.as_str())
                    .expect("a function")
                    .to_string();
                rows.entry(function).or_default().push(table);
            }
        }
        for (function, tables) in &rows {
            assert_eq!(tables.len(), 1, "{name}: {function} has rows in {tables:?}");
        }
        let source = product_functions(&root);
        assert_eq!(
            rows.len(),
            source.len(),
            "{name}: {} functions of product code, {} with a row",
            source.len(),
            rows.len()
        );
    }
}

/// Every function has a row of its own path, the inline modules around it
/// included: three functions of one name, at a file's root, in an inline
/// module and in an inline module inside it, are three rows under three
/// paths and three kappas, none read as another (the clause of PR #11's
/// UE-16,
/// reconciled per docs/plans/id-allocation.md Q18).
#[test]
fn every_function_has_a_row_of_its_own_inline_module_path_ue_16() {
    let root = scratch(
        "ue16-inline-paths",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"paths\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
            ),
            (
                "src/lib.rs",
                "//! P.\n\n/// Root.\npub fn same() -> bool {\n    true\n}\n\n\
                 /// A.\npub mod a {\n    /// In a.\n    pub fn same() -> bool {\n        false\n    }\n\n\
                 \x20   /// B.\n    pub mod b {\n        /// In b.\n        pub fn same() -> u8 {\n            7\n        }\n    }\n}\n",
            ),
        ],
    );
    let files = project(&root, "paths");
    let frontier: toml::Value =
        toml::from_str(&text(&files, "frontier.toml")).expect("frontier parses");
    let mut rows: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for table in ["residue", "foreign", "effect", "lifted"] {
        for row in frontier
            .get(table)
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
        {
            let function = row["function"].as_str().expect("a function").to_string();
            let kappa = row["kappa"].as_str().expect("a kappa").to_string();
            rows.entry(function).or_default().push(kappa);
        }
    }
    let paths = ["paths::same", "paths::a::same", "paths::a::b::same"];
    for path in paths {
        assert_eq!(
            rows.get(path).map(Vec::len),
            Some(1),
            "{path} has exactly one row of its own: {rows:?}"
        );
    }
    let kappas: std::collections::BTreeSet<&String> = paths.iter().map(|p| &rows[*p][0]).collect();
    assert_eq!(kappas.len(), 3, "three questions, not one: {rows:?}");
    let _ = std::fs::remove_dir_all(root);
}

/// The planted defect: a function the incumbent register records as lifted,
/// whose own source is unchanged (so its κ is the same question), is decided
/// unlifted because a function it calls stopped lifting. The gate refuses the
/// projection, by the register and by `uorust::write` into the old output,
/// and leaves the old projection in place.
#[test]
fn a_lifted_kappa_that_turns_unlifted_is_refused_ue_16() {
    use uorust::register::{admit, Status};
    let manifest =
        "[package]\nname = \"ratchet\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n";
    let caller = "/// Calls the test.\npub fn ready(x: u8) -> bool {\n    over(x)\n}\n";
    let before = scratch(
        "ue16-before",
        &[
            ("Cargo.toml", manifest),
            (
                "src/lib.rs",
                &format!("//! R.\n\n/// The test.\npub fn over(x: u8) -> bool {{\n    x > 1\n}}\n\n{caller}"),
            ),
        ],
    );
    let after = scratch(
        "ue16-after",
        &[
            ("Cargo.toml", manifest),
            (
                "src/lib.rs",
                &format!("//! R.\n\n/// The test.\npub fn over(x: u8) -> bool {{\n    x + 1 > 2\n}}\n\n{caller}"),
            ),
        ],
    );
    let old = project(&before, "ratchet");
    let new = project(&after, "ratchet");
    let incumbent = uorust::lift_register(&old).expect("a register");
    let candidate = uorust::lift_register(&new).expect("a register");
    let (kappa, row) = incumbent
        .rows
        .iter()
        .find(|(_, r)| r.function == "ratchet::ready")
        .expect("ready has a row");
    assert!(matches!(row.status, Status::Lifted(_)), "{row:?}");
    // The same question, now decided otherwise.
    assert!(
        !matches!(candidate.rows[kappa].status, Status::Lifted(_)),
        "{:?}",
        candidate.rows[kappa]
    );
    let refused = admit(&incumbent, &candidate, false);
    assert!(
        refused.len() == 1 && refused[0].contains(kappa.as_str()),
        "{refused:?}"
    );
    // The changed function is a new question: no regression of its own.
    assert!(refused.iter().all(|r| !r.starts_with("ratchet::over")));
    // Projecting into the incumbent's output is refused, and writes nothing.
    let out = std::env::temp_dir().join(format!("uorust-ue16-out-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    uorust::write(&out, &old).expect("a first projection");
    match uorust::write(&out, &new) {
        Err(UorustError::Regressed(rows)) => assert_eq!(rows, refused),
        other => panic!("expected Regressed, got {other:?}"),
    }
    assert!(matches!(
        uorust::check(&out, &new),
        Err(UorustError::Regressed(_))
    ));
    assert_eq!(
        std::fs::read(out.join("frontier.toml")).expect("kept"),
        old["frontier.toml"]
    );
    for dir in [before, after, out] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The law per function, on a register the tool wrote: two functions of a
/// synthetic workspace stopped by one construct of their signatures, which
/// the register records among every construct their signatures state. The
/// planted defect moves one of them, unchanged, under another construct
/// while the register still records the first for it: `uorust admit
/// --parent` refuses it, naming the function, whether or not the other
/// moves too. Moving both on where the candidate's signatures no longer
/// state the construct (its blocker shown gone) raises the other cause and
/// is admitted.
#[test]
fn a_function_stays_under_its_construct_while_it_stops_one_ue_16() {
    use uorust::register::{Register, Status};
    let manifest =
        "[package]\nname = \"moves\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n";
    let lib = "//! M.\n\nuse std::cell::RefCell;\n\n\
               /// One.\npub fn one(x: &RefCell<u8>) -> u8 {\n    *x.borrow()\n}\n\n\
               /// Two.\npub fn two(x: &RefCell<u8>) -> u8 {\n    *x.borrow() + 1\n}\n";
    let root = scratch(
        "ue16-moves",
        &[("Cargo.toml", manifest), ("src/lib.rs", lib)],
    );
    let parent = uorust::lift_register(&project(&root, "moves")).expect("a register");
    let stopped = |name: &str| {
        parent
            .rows
            .iter()
            .find(|(_, r)| r.function == format!("moves::{name}"))
            .map(|(k, r)| (k.clone(), r.status.clone()))
            .expect("a row")
    };
    let ((k1, s1), (k2, s2)) = (stopped("one"), stopped("two"));
    let construct = s1.construct().map(|(c, d)| (c, d.to_string()));
    assert!(
        construct.is_some() && construct == s2.construct().map(|(c, d)| (c, d.to_string())),
        "both functions are stopped by one construct: {s1:?} {s2:?}"
    );
    let recorded = |k: &String| {
        let stops = parent.rows[k].stops.clone().unwrap_or_default();
        let (cause, detail) = s1.construct().expect("stopped");
        stops.contains(&(cause, detail.to_string()))
    };
    assert!(recorded(&k1) && recorded(&k2), "{parent:?}");
    let next = Status::Residue("form".into(), "a construct planted as the next".into());
    let with = |moved: &[&String], gone: bool| {
        let mut r: Register = parent.clone();
        for k in moved {
            let row = r.rows.get_mut(*k).expect("a row");
            row.status = next.clone();
            if gone {
                row.stops = Some(Vec::new());
            }
        }
        r
    };
    let dir = scratch("ue16-moves-registers", &[]);
    std::fs::create_dir_all(&dir).expect("dir");
    let file = |name: &str, r: &Register| {
        let path = dir.join(name);
        std::fs::write(&path, r.to_text()).expect("write");
        path
    };
    let admit = |parent: &Path, candidate: &Path| {
        std::process::Command::new(env!("CARGO_BIN_EXE_uorust"))
            .args(["admit", "--parent"])
            .arg(parent)
            .arg(candidate)
            .output()
            .expect("uorust admit runs")
    };
    let at = file("parent.toml", &parent);
    // Both moved on, the construct gone from both signatures: the cause
    // `form` rises, admitted.
    let moved = with(&[&k1, &k2], true);
    let admitted = admit(&at, &file("moved.toml", &moved));
    assert!(admitted.status.success(), "{admitted:?}");
    // One moved while its signature still states the construct: refused,
    // whether the other stays or moves too.
    for planted in [with(&[&k1], false), {
        let mut both = with(&[&k1, &k2], false);
        both.rows.get_mut(&k2).expect("two").stops = Some(Vec::new());
        both
    }] {
        let refused = admit(&at, &file("planted.toml", &planted));
        let stderr = String::from_utf8_lossy(&refused.stderr);
        assert!(!refused.status.success(), "{refused:?}");
        assert!(
            stderr.contains("a function is re-decided")
                && stderr.contains("moves::one ")
                && !stderr.contains("moves::two "),
            "{stderr}"
        );
    }
    for dir in [root, dir] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn mir_fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mir-path")
}

/// The fixture projected through the MIR path on `verdicts`.
fn walk(
    verdicts: uorust::mir::verdict::Verdicts,
    trial: uorust::mir::Trial,
) -> BTreeMap<String, Vec<u8>> {
    let root = mir_fixture();
    let mut options = options("walk");
    options.mir = Some(mir_options(dumped(&root, "walk"), verdicts, trial));
    uorust::project_workspace(&root, &options).expect("projects")
}

/// The detail of the residue row of `function` in a projection's frontier.
fn residue_detail(files: &BTreeMap<String, Vec<u8>>, function: &str) -> Option<String> {
    let frontier: toml::Value = toml::from_str(&text(files, "frontier.toml")).expect("frontier");
    frontier
        .get("residue")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .find(|r| r.get("function").and_then(|v| v.as_str()) == Some(function))
        .and_then(|r| r.get("detail").and_then(|v| v.as_str()))
        .map(str::to_string)
}

fn lifted_functions(files: &BTreeMap<String, Vec<u8>>) -> Vec<String> {
    let frontier: toml::Value = toml::from_str(&text(files, "frontier.toml")).expect("frontier");
    frontier
        .get("lifted")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|r| r.get("function").and_then(|v| v.as_str()))
        .map(str::to_string)
        .collect()
}

/// A CLI-relative capture root must bind actual derived compiler identities
/// just as an absolute capture root does (SB-63).
#[test]
fn relative_mir_capture_root_retains_compiler_definitions_sb_63() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("mir-relative-root-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname=\"neutral\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src/lib.rs"),
        "#[derive(Default)] pub struct Mark { pub flag: bool }\n",
    )
    .unwrap();
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(lock.status.success(), "{lock:?}");
    let capture = std::process::Command::new(env!("CARGO_BIN_EXE_uorust"))
        .args(["mir", ".", "--out", "capture"])
        .env_remove("UORUST_MIR_TARGET_DIR")
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(capture.status.success(), "{capture:?}");
    let catalogue =
        std::fs::read_to_string(root.join("capture/compiler-definitions.toml")).unwrap();
    let catalogue: toml::Value = toml::from_str(&catalogue).unwrap();
    let definitions = catalogue["definition"].as_array().unwrap();
    let derived = definitions
        .iter()
        .find(|row| row["identity"].as_str() == Some("<Mark as std::default::Default>::default"))
        .expect("actual derived method is catalogued");
    let relative = Path::new(derived["mir"].as_str().unwrap());
    assert!(relative
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_))));
    assert!(root.join("capture").join(relative).is_file());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn every_mir_kind_of_the_pinned_toolchain_has_a_coverage_row_ue_17() {
    let toolchain = std::fs::read_to_string(root().join("rust-toolchain.toml")).expect("toolchain");
    let source =
        std::fs::read_to_string(root().join("crates/uorust/mir/SOURCE.toml")).expect("source");
    let channel = |text: &str, key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("{key} = \"")))
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or_default()
            .to_string()
    };
    assert_eq!(
        channel(&source, "toolchain"),
        channel(&toolchain, "channel")
    );
    let report = uorust::mir::coverage::report();
    assert!(report.contains(&format!("at toolchain {}", channel(&toolchain, "channel"))));
    for kind in [
        "StatementKind::Assign: lowered",
        "TerminatorKind::SwitchInt: lowered",
        "TerminatorKind::Assert: lowered",
        "Rvalue::BinaryOp: lowered",
        "BinOp::AddWithOverflow: lowered",
        "Rvalue::RawPtr: residue",
        "TerminatorKind::InlineAsm: residue",
    ] {
        assert!(report.contains(kind), "no coverage row {kind}");
    }
}

#[test]
fn the_mir_path_translates_and_admits_on_verdicts_ue_17() {
    use uorust::mir::verdict::Decision;
    use uorust::mir::Trial;
    // The dump: one file per body of the library.
    let fresh = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("mir-walk-fresh");
    uorust::mir::dump(&mir_fixture(), &fresh, &Default::default()).expect("the MIR dumps");
    assert!(std::fs::read_dir(fresh.join("lib-walk"))
        .expect("the library's dumps")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .any(|n| n.starts_with("walk.count.")));
    // The trial run: every translation is admitted, with its loop helper,
    // the helper's measure and decrease theorems, and a theorem per
    // obligation; the prover reads the listing of candidates.
    let trial = walk(Default::default(), Trial::All);
    let behavior = text(&trial, "src/Behavior.lex.tex");
    for decl in [
        "name: walkCappedSumLoop1,",
        "name: decreases_walkCappedSumLoop1_0,",
        "name: holds_walkCappedSum_0,",
        "name: walkCappedSum,",
        "name: walkCount,",
        "termination: {",
        // `floor.unwrap_or(7)` in `walk::above` is admitted through the
        // source model of `Option::unwrap_or` (SB-42, D-1204-22), not
        // through std's own MIR lift; the lift remains where no source
        // model applies (the `find` closure below).
        "name: walkAboveSourceModel,",
        "name: walkAbove,",
        // `BTreeSet::insert` by its model, a backward function of the
        // mutable borrow; `str::trim` by its model over the prelude.
        "name: stdInsertString,",
        "(stdInsertString (stdInsertString (nil String) a) b)",
        "(Prelude::textTrim ",
        // A `for` loop over a slice: its iterator a cursor, the loop's
        // measure the distance between the cursor's positions, which its
        // guarded `next` is `Some` within.
        "name: walkFirstRiseLoop2,",
        "measure: (prim subtract (project iter item2) (project iter item1) : Nat)",
        "name: stdAtNat,",
        // A closure: a definition over the value of its captures, called
        // from std's `find`, which is lifted from std's own MIR.
        "name: closureFirstNamed0,",
        "name: stdSliceIterIterFindClosure",
    ] {
        assert!(behavior.contains(decl), "the trial projection lacks {decl}");
    }
    let listing = text(&trial, uorust::mir::CANDIDATES);
    for function in ["walk::capped_sum", "walk::count"] {
        assert!(
            listing.contains(&format!("function = \"{function}\"\ndigest = ")),
            "{function} is not a candidate"
        );
    }
    // Shared-cell reference transport does not admit content access.
    // The first unsupported operation is the read, not the carrier type.
    assert_eq!(
        residue_detail(&trial, "walk::bump").as_deref(),
        Some("mir::TerminatorKind::Call: std::cell::Cell::get")
    );
    assert!(!listing.contains("function = \"walk::bump\""));
    assert!(!lifted_functions(&trial).contains(&"walk::bump".to_string()));
    assert!(!behavior.contains("name: walkBump,"));

    // The committed verdicts: the proved translation lifts, the refused one
    // is residue naming the verifier's diagnostic.
    let committed = verdicts(&mir_fixture().join("lift-verdicts.toml"));
    let decided = walk(committed.clone(), Trial::Off);
    for f in [
        "walk::capped_sum",
        "walk::distinct",
        "walk::first_blank",
        // Re-proved source-model translation (SB-42, Q-A2).
        "walk::above",
        // `for` loops over a slice and a set, `break`, and `?` on an option.
        "walk::first_rise",
        "walk::sum_until",
        "walk::second_known",
        // A closure passed to std's `find`.
        "walk::first_named",
        // Signed integers compared as their bit patterns.
        "walk::first_negative",
        // A loop helper whose fixed parameter only a closure's capture uses,
        // proved by the pinned SDK in the committed register.
        "walk::any_above",
    ] {
        assert!(
            lifted_functions(&decided).contains(&f.to_string()),
            "{f} does not lift"
        );
    }
    assert!(text(&decided, "src/Behavior.lex.tex").contains("name: walkCappedSumLoop1,"));
    assert!(text(&decided, "src/Behavior.lex.tex").contains("name: walkAboveSourceModel,"));
    assert!(!lifted_functions(&decided).contains(&"walk::bump".to_string()));
    assert!(!decided.contains_key(uorust::mir::CANDIDATES));
    let count = residue_detail(&decided, "walk::count").expect("count is residue");
    assert!(count.starts_with("mir::Verdict: LLV"), "{count}");
    // The MIR path only adds: whatever lifts without it lifts with it.
    let surface = project(&mir_fixture(), "walk");
    for f in lifted_functions(&surface) {
        assert!(
            lifted_functions(&decided).contains(&f),
            "{f} stopped lifting"
        );
    }

    // A verdict of another digest admits nothing: a changed translation is a
    // new question.
    let mut stale = committed;
    for v in stale.rows.values_mut() {
        if v.status == Decision::Proved {
            v.digest = "0".repeat(64);
        }
    }
    let planted = walk(stale, Trial::Off);
    assert!(!lifted_functions(&planted).contains(&"walk::capped_sum".to_string()));
    assert_eq!(
        residue_detail(&planted, "walk::capped_sum").as_deref(),
        Some("mir::Verdict: a translation the verifier has not decided yet")
    );
    assert!(!text(&planted, "src/Behavior.lex.tex").contains("name: walkCappedSum,"));
}

/// A method of a type with a lifetime parameter is lowered like any other
/// residue function: the register names it by its owner with the lifetime
/// (`Cursor<'a>::step`, `Cursor<'_>::record`), the dump keys its body by
/// the owner without it (`Cursor::step`), and the MIR path finds the body by that key. With the
/// lookup by the register's name alone the method never reaches the MIR
/// path, is no candidate on trial, and this test fails there.
///
/// The reach takes effect for a function only where its translation
/// completes and is admitted (complete-or-revert): a method the MIR path
/// does not translate, and one translated without a verdict outside the
/// trial, keep the surface lift's row, so the first construct a row states
/// is the one the lift met before the reach.
#[test]
fn a_method_of_a_lifetime_parameterised_type_reaches_the_mir_path_ue_17() {
    use uorust::mir::Trial;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mir-lifetime-owner");
    let run = |trial: Trial| {
        let mut options = options("cursor");
        options.mir = Some(mir_options(
            dumped(&root, "cursor"),
            Default::default(),
            trial,
        ));
        uorust::project_workspace(&root, &options).expect("projects")
    };
    let surface = uorust::project_workspace(&root, &options("cursor")).expect("projects");
    let (step, record) = ("cursor::Cursor<'a>::step", "cursor::Cursor<'_>::record");
    for f in [step, record] {
        assert!(
            residue_detail(&surface, f).is_some(),
            "{f} is not residue of the surface lift"
        );
    }
    // On trial the method is translated and admitted: a candidate whose
    // result is the pair of its value and the cursor's new state.
    let trial = run(Trial::All);
    let listing = text(&trial, uorust::mir::CANDIDATES);
    assert!(
        listing.contains(&format!("function = \"{step}\"\ndigest = ")),
        "{step} is not a candidate:\n{listing}"
    );
    assert!(lifted_functions(&trial).contains(&step.to_string()));
    assert!(!listing.contains(&format!("function = \"{record}\"")));
    // The method the MIR path does not translate keeps its surface row.
    assert_eq!(
        residue_detail(&trial, record),
        residue_detail(&surface, record)
    );
    // Without a verdict, outside the trial, neither moves.
    let decided = run(Trial::Off);
    for f in [step, record] {
        assert_eq!(
            residue_detail(&decided, f),
            residue_detail(&surface, f),
            "{f} moved"
        );
    }
}

/// `prove` on a register that decides every translation runs no verifier and
/// writes the same register back.
#[test]
fn the_prover_keeps_a_decided_register_ue_17() {
    let root = mir_fixture();
    let committed = std::fs::read_to_string(root.join("lift-verdicts.toml")).expect("verdicts");
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("mir-walk-prove");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch");
    let verdicts = dir.join("lift-verdicts.toml");
    std::fs::write(&verdicts, &committed).expect("verdicts");
    let summary = uorust::mir::prove(
        &root,
        &options("walk"),
        &dumped(&root, "walk"),
        &verdicts,
        &dir.join("scratch"),
        uorust::mir::DEFAULT_PROOF_BATCH_SIZE,
    )
    .expect("proves");
    assert_eq!((summary.proved, summary.refused, summary.runs), (0, 0, 0));
    assert_eq!(
        std::fs::read_to_string(&verdicts).expect("verdicts"),
        committed
    );
}

/// A copy of the dumps at `all` holding only the bodies whose text passes
/// `keep`, with the dump's configuration and layouts.
fn selected_dumps(all: &Path, library: &str, to: &Path, keep: impl Fn(&str) -> bool) -> usize {
    let _ = std::fs::remove_dir_all(to);
    std::fs::create_dir_all(to.join(library)).expect("selected input");
    for name in ["configuration.toml", "layouts.toml"] {
        std::fs::copy(all.join(name), to.join(name)).expect("compiler metadata");
    }
    let mut count = 0;
    for entry in std::fs::read_dir(all.join(library)).expect("actual compiler bodies") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|x| x == "mir")
            && keep(&std::fs::read_to_string(&path).expect("body"))
        {
            std::fs::copy(
                &path,
                to.join(library).join(path.file_name().expect("name")),
            )
            .expect("exact compiler bytes");
            count += 1;
        }
    }
    count
}

/// SB-24 (ported from #11 UE-46): narrowing the compiler inputs keeps the
/// actual SDK decisions of every other translation, so the full selection
/// replays them with no verifier run.
#[test]
fn verdicts_survive_compiler_input_selections_sb_24() {
    let source = mir_fixture();
    let all = dumped(&source, "walk");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("selection-history-sb-24");
    let _ = std::fs::remove_dir_all(&work);
    let selected = work.join("selected");
    // Leave out one decided body that changes no other translation's scope
    // (dump-derived closures and imported schemas, SB-46/SB-83): its refused
    // verdict must survive a selection without it.
    let bodies = std::fs::read_dir(all.join("lib-walk"))
        .expect("compiler bodies")
        .filter(|e| {
            e.as_ref()
                .expect("entry")
                .path()
                .extension()
                .is_some_and(|x| x == "mir")
        })
        .count();
    let count = selected_dumps(&all, "lib-walk", &selected, |body| {
        !body.contains("fn count(")
    });
    assert_eq!(count, bodies - 1);
    let register = work.join("verdicts.toml");
    std::fs::copy(source.join("lift-verdicts.toml"), &register)
        .expect("actual committed SDK verdicts");
    let before = verdicts(&register);
    assert!(before
        .rows
        .values()
        .any(|r| matches!(r.status, uorust::mir::verdict::Decision::Refused(_))));
    assert!(before.rows.len() > 1);
    for inputs in [&all, &selected, &all] {
        let replay = uorust::mir::prove(
            &source,
            &options("walk"),
            inputs,
            &register,
            &work.join("trial"),
            uorust::mir::DEFAULT_PROOF_BATCH_SIZE,
        )
        .expect("cached selection replay");
        assert_eq!((replay.proved, replay.refused, replay.runs), (0, 0, 0));
        assert_eq!(
            verdicts(&register).rows,
            before.rows,
            "a selection discarded reusable proof history"
        );
    }
    let _ = std::fs::remove_dir_all(work);
}

/// SB-37 (ported from #11 UE-59): a caller whose callee is missing from a
/// partial compiler selection is blocked, not on trial, so its record (even
/// one of another digest) survives and is never admitted; restoring the
/// complete inputs replays without a verifier run, and a changed digest of
/// an eligible translation is put back on trial. The decisions are planted
/// refusals, which admit nothing; no proof status is stated.
#[test]
fn blocked_partial_callers_keep_their_records_sb_37() {
    let dir = scratch(
        "blocked-history-sb-37",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"blocked_history\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n",
            ),
            (
                "src/lib.rs",
                "pub fn leaf(xs: &[u8], needle: u8) -> usize {\n    let mut n = 0usize;\n    let mut i = 0usize;\n    while i < xs.len() {\n        if xs[i] == needle {\n            n += 1;\n        }\n        i += 1;\n    }\n    n\n}\n\npub fn middle(xs: &[u8], needle: u8) -> usize {\n    let mut i = 0usize;\n    while i < xs.len() {\n        i += 1;\n    }\n    leaf(xs, needle)\n}\n\npub fn caller(xs: &[u8], needle: u8) -> usize {\n    let mut i = 0usize;\n    while i < xs.len() {\n        i += 1;\n    }\n    middle(xs, needle)\n}\n",
            ),
        ],
    );
    assert!(std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .status()
        .expect("cargo")
        .success());
    let all = dumped(&dir, "blocked-history-sb-37");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("blocked-history-sb-37");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).expect("work");
    let listed = |dumps: &Path, register: &uorust::mir::verdict::Verdicts| {
        let mut opts = options("blocked_history");
        opts.mir = Some(mir_options(
            dumps.to_path_buf(),
            register.clone(),
            uorust::mir::Trial::All,
        ));
        let files = uorust::project_workspace(&dir, &opts).expect("projects");
        let doc: toml::Value =
            toml::from_str(&text(&files, uorust::mir::CANDIDATES)).expect("listing");
        let rows: BTreeMap<String, (String, String, bool)> = doc["candidate"]
            .as_array()
            .expect("candidates")
            .iter()
            .map(|r| {
                (
                    r["function"].as_str().expect("function").to_string(),
                    (
                        r["kappa"].as_str().expect("kappa").to_string(),
                        r["digest"].as_str().expect("digest").to_string(),
                        r["trial"].as_bool().expect("trial"),
                    ),
                )
            })
            .collect();
        (files, rows)
    };
    let (_, complete) = listed(&all, &Default::default());
    let (caller, middle, leaf) = (
        "blocked_history::caller",
        "blocked_history::middle",
        "blocked_history::leaf",
    );
    assert!(
        complete[caller].2 && complete[middle].2 && complete[leaf].2,
        "{complete:?}"
    );
    let planted = |function: &str, digest: &str| uorust::mir::verdict::Verdict {
        model_context_sha256: None,
        function: function.to_string(),
        digest: digest.to_string(),
        status: uorust::mir::verdict::Decision::Refused(
            "planted decision of this test, not a verifier verdict".to_string(),
        ),
        axioms: BTreeMap::new(),
    };
    let mut decided = uorust::mir::verdict::Verdicts::default();
    for f in [caller, middle, leaf] {
        decided
            .rows
            .insert(complete[f].0.clone(), planted(f, &complete[f].1));
    }
    let register = work.join("verdicts.toml");
    let selected = work.join("selected");
    let count = selected_dumps(&all, "lib-blocked_history", &selected, |body| {
        body.contains("fn caller(") || body.contains("fn middle(")
    });
    assert_eq!(count, 2);
    let (partial, rows) = listed(&selected, &decided);
    assert!(!rows[caller].2, "a blocked caller is on trial: {rows:?}");
    assert!(!rows.contains_key(leaf));
    assert!(residue_detail(&partial, caller).is_some());
    let prove = |dumps: &Path| {
        uorust::mir::prove(
            &dir,
            &options("blocked_history"),
            dumps,
            &register,
            &work.join("trial"),
            uorust::mir::DEFAULT_PROOF_BATCH_SIZE,
        )
        .expect("replays")
    };
    std::fs::write(&register, decided.to_text()).expect("register");
    for dumps in [&selected, &all] {
        let replay = prove(dumps);
        assert_eq!((replay.proved, replay.refused, replay.runs), (0, 0, 0));
        assert_eq!(verdicts(&register), decided);
    }
    // A record of another digest of the blocked caller survives the partial
    // selection and admits nothing there.
    let mut stale = decided.clone();
    let key = complete[caller].0.clone();
    stale.rows.get_mut(&key).expect("caller").digest = "0".repeat(64);
    std::fs::write(&register, stale.to_text()).expect("register");
    let replay = prove(&selected);
    assert_eq!((replay.proved, replay.refused, replay.runs), (0, 0, 0));
    assert_eq!(
        verdicts(&register),
        stale,
        "a blocked caller's digest erased its record"
    );
    let (partial, _) = listed(&selected, &stale);
    assert!(residue_detail(&partial, caller).is_some());
    // With complete inputs a translation whose record is of another digest
    // and whose callees are decided is eligible: on trial, awaiting an
    // actual verifier decision.
    let mut changed = decided.clone();
    let key = complete[leaf].0.clone();
    changed.rows.get_mut(&key).expect("leaf").digest = "0".repeat(64);
    let (_, restored) = listed(&all, &changed);
    assert!(
        restored[leaf].2 && !restored[middle].2 && !restored[caller].2,
        "{restored:?}"
    );
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_dir_all(work);
}

/// SB-58 (ported from #11 UE-80): a kernel two translations share is
/// declared once, with the policy the verifier observed for it whichever of
/// its owners is emitted first. The observations here are trial hints
/// (`MirOptions::learned`), which state no proof.
#[test]
fn shared_kernel_observations_survive_owner_order_sb_58() {
    let dir = scratch(
        "shared-kernel-sb-58",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"kernels\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n",
            ),
            (
                "src/lib.rs",
                "pub fn one(a: &str) -> usize {\n    let mut seen = std::collections::BTreeSet::new();\n    seen.insert(a.to_string());\n    seen.len()\n}\n\npub fn two(a: &str, b: &str) -> usize {\n    let mut seen = std::collections::BTreeSet::new();\n    seen.insert(a.to_string());\n    seen.insert(b.to_string());\n    seen.len()\n}\n",
            ),
        ],
    );
    assert!(std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .status()
        .expect("cargo")
        .success());
    let dumps = dumped(&dir, "shared-kernel-sb-58");
    let project = |learned: BTreeMap<String, BTreeMap<String, Vec<String>>>| {
        let mut opts = options("kernels");
        let mut mir = mir_options(dumps.clone(), Default::default(), uorust::mir::Trial::All);
        mir.learned = learned;
        opts.mir = Some(mir);
        uorust::project_workspace(&dir, &opts).expect("projects")
    };
    let plain = project(BTreeMap::new());
    let doc: toml::Value = toml::from_str(&text(&plain, uorust::mir::CANDIDATES)).expect("listing");
    let owners: Vec<(String, Vec<String>)> = doc["candidate"]
        .as_array()
        .expect("candidates")
        .iter()
        .map(|r| {
            (
                r["kappa"].as_str().expect("kappa").to_string(),
                r["decls"]
                    .as_array()
                    .expect("decls")
                    .iter()
                    .filter_map(|d| d.as_str().map(str::to_string))
                    .collect(),
            )
        })
        .collect();
    assert_eq!(owners.len(), 2, "{owners:?}");
    let shared: Vec<&String> = owners[0]
        .1
        .iter()
        .filter(|d| owners[1].1.contains(d) && d.starts_with("std"))
        .collect();
    let kernel = shared.first().expect("a shared kernel").to_string();
    let observed = vec![
        "Classical.choice".to_string(),
        "Quot.sound".to_string(),
        "propext".to_string(),
    ];
    let policy = format!("axioms: [{}]", observed.join(", "));
    let declared = |files: &BTreeMap<String, Vec<u8>>| {
        let behavior = text(files, "src/Behavior.lex.tex");
        let at = behavior
            .find(&format!("name: {kernel},"))
            .expect("the kernel is declared");
        assert_eq!(
            behavior.matches(&format!("name: {kernel},")).count(),
            1,
            "the kernel is declared twice"
        );
        let end = behavior[at..]
            .find("\n}")
            .map_or(behavior.len(), |e| at + e);
        behavior[at..end].to_string()
    };
    assert!(!declared(&plain).contains(&policy));
    for (owner, _) in &owners {
        let learned = BTreeMap::from([(
            owner.clone(),
            BTreeMap::from([(kernel.clone(), observed.clone())]),
        )]);
        let text = declared(&project(learned));
        assert!(
            text.contains(&policy),
            "the observation of the owner {owner} was lost:\n{text}"
        );
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// The MIR candidates of the workspace at `dir` translated from `dumps`,
/// by Rust path: each one's body declaration name and translation digest.
fn candidate_names(dir: &Path, name: &str, dumps: &Path) -> BTreeMap<String, (String, String)> {
    let mut opts = options(name);
    opts.mir = Some(mir_options(
        dumps.to_path_buf(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(dir, &opts).expect("trial projection");
    let doc: toml::Value = toml::from_str(&text(&files, uorust::mir::CANDIDATES)).expect("listing");
    doc.get("candidate")
        .and_then(toml::Value::as_array)
        .unwrap_or_else(|| panic!("no MIR candidates: {}", unlifted(&files)))
        .iter()
        .map(|row| {
            let body = row["decls"]
                .as_array()
                .and_then(|d| d.last())
                .and_then(toml::Value::as_str)
                .expect("a body declaration");
            (
                row["function"].as_str().expect("function").to_string(),
                (
                    body.to_string(),
                    row["digest"].as_str().expect("digest").to_string(),
                ),
            )
        })
        .collect()
}

/// A scratch library of `modules`, its lockfile generated offline.
fn owners_crate(test: &str, modules: &str) -> PathBuf {
    let dir = scratch(
        test,
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"owners\"\nversion = \"0.0.0\"\nedition = \"2021\"\n[workspace]\n",
            ),
            ("src/lib.rs", modules),
        ],
    );
    assert!(std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .status()
        .expect("cargo")
        .success());
    dir
}

/// SB-08 (ported from #11 UE-28): methods of one owner name and short name
/// in several modules are each translated under a name their source
/// identity fixes, whichever compiler bodies are selected; a method no
/// other candidate shares a name with keeps its name. Its digest binds
/// its crate's whole source and type context (SB-30), which the homonyms
/// beside it change.
#[test]
fn mir_method_homonyms_have_stable_names_sb_08() {
    let method = |module: &str, owner: &str, name: &str| {
        format!("pub mod {module} {{ pub struct {owner}; impl {owner} {{ pub fn {name}(mut value: u32) -> u32 {{ while value > 0 {{ value -= 1; }} value }} }} }}\n")
    };
    let solo = method("d", "Solo", "reduce");
    let mut code: String = ["a", "b", "c"]
        .iter()
        .map(|m| method(m, "Token", "convert"))
        .collect();
    code.push_str(&solo);
    let dir = owners_crate("homonyms-sb-08", &code);
    let all = dumped(&dir, "homonyms-sb-08");
    let full = candidate_names(&dir, "owners", &all);
    let tokens: Vec<&String> = full
        .iter()
        .filter(|(f, _)| f.ends_with("::Token::convert"))
        .map(|(_, (name, _))| name)
        .collect();
    assert_eq!(tokens.len(), 3, "a homonym was lost: {full:?}");
    assert_eq!(
        tokens
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        3,
        "{full:?}"
    );
    // Only the last module's body selected: the same name and bytes.
    let selected = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("homonyms-sb-08-selected");
    let count = selected_dumps(&all, "lib-owners", &selected, |body| {
        body.contains("fn c::<impl at ")
    });
    assert_eq!(count, 1, "the selected compiler body");
    let one = candidate_names(&dir, "owners", &selected);
    assert_eq!(one.len(), 1, "{one:?}");
    assert_eq!(
        one["owners::c::Token::convert"],
        full["owners::c::Token::convert"]
    );
    // A method alone of its name: the name it has without any homonym
    // beside it.
    let alone_dir = owners_crate("homonyms-sb-08-alone", &solo);
    let alone = candidate_names(
        &alone_dir,
        "owners",
        &dumped(&alone_dir, "homonyms-sb-08-alone"),
    );
    assert_eq!(
        full["owners::d::Solo::reduce"].0,
        alone["owners::d::Solo::reduce"].0
    );
    let _ = std::fs::remove_dir_all(selected);
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_dir_all(alone_dir);
}

/// SB-09 (ported from #11 UE-29): bounded trial plans keep every
/// translation once, after its dependencies, with recursive components
/// whole; invalid budgets and graphs are refused before verification; the
/// listing states each translation's dependencies by κ.
#[test]
fn mir_proof_batches_keep_dependencies_and_refuse_invalid_budgets_sb_09() {
    use std::collections::BTreeSet;
    let set =
        |names: &[&str]| -> BTreeSet<String> { names.iter().map(|n| n.to_string()).collect() };
    let graph = BTreeMap::from([
        ("leaf".to_string(), set(&[])),
        ("middle".to_string(), set(&["leaf"])),
        ("top".to_string(), set(&["middle", "cycle-a"])),
        ("cycle-a".to_string(), set(&["cycle-b"])),
        ("cycle-b".to_string(), set(&["cycle-a", "leaf"])),
    ]);
    for maximum in [2, 3, 5, 8] {
        let plan = uorust::mir::proof_batches(&graph, maximum).expect("bounded plan");
        let mut done = BTreeSet::new();
        for batch in &plan {
            assert!(!batch.is_empty() && batch.len() <= maximum, "{plan:?}");
            assert!(batch.is_disjoint(&done), "work was repeated: {plan:?}");
            for node in batch {
                assert!(
                    graph[node]
                        .iter()
                        .all(|d| done.contains(d) || batch.contains(d)),
                    "a dependency was scheduled later: {plan:?}"
                );
            }
            done.extend(batch.iter().cloned());
        }
        assert_eq!(done, graph.keys().cloned().collect(), "{plan:?}");
        assert!(
            plan.iter()
                .any(|b| b.contains("cycle-a") && b.contains("cycle-b")),
            "{plan:?}"
        );
    }
    assert_eq!(
        uorust::mir::proof_batches(&graph, 1)
            .expect_err("a two-function cycle exceeds budget 1")
            .to_string(),
        "proof batch: recursive component of 2 functions exceeds budget 1: cycle-a, cycle-b"
    );
    assert!(matches!(
        uorust::mir::proof_batches(&graph, 0),
        Err(UorustError::Tool(_))
    ));
    let dangling = BTreeMap::from([("caller".to_string(), set(&["absent"]))]);
    assert!(matches!(
        uorust::mir::proof_batches(&dangling, 2),
        Err(UorustError::Tool(_))
    ));
    assert!(uorust::mir::proof_batches(&BTreeMap::new(), 2)
        .expect("no translations")
        .is_empty());
    // An actual compiler chain: each candidate lists the κ of the one it
    // calls, and budget 1 decides them callee first.
    let dir = scratch(
        "proof-batches-sb-09",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"chain\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n",
            ),
            (
                "src/lib.rs",
                "pub fn leaf(xs: &[u8], needle: u8) -> usize {\n    let mut n = 0usize;\n    let mut i = 0usize;\n    while i < xs.len() {\n        if xs[i] == needle {\n            n += 1;\n        }\n        i += 1;\n    }\n    n\n}\n\npub fn middle(xs: &[u8], needle: u8) -> usize {\n    let mut i = 0usize;\n    while i < xs.len() {\n        i += 1;\n    }\n    leaf(xs, needle)\n}\n\npub fn top(xs: &[u8], needle: u8) -> usize {\n    let mut i = 0usize;\n    while i < xs.len() {\n        i += 1;\n    }\n    middle(xs, needle)\n}\n",
            ),
        ],
    );
    assert!(std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .status()
        .expect("cargo")
        .success());
    let mut opts = options("chain");
    opts.mir = Some(mir_options(
        dumped(&dir, "proof-batches-sb-09"),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).expect("projects");
    let doc: toml::Value = toml::from_str(&text(&files, uorust::mir::CANDIDATES)).expect("listing");
    let rows: BTreeMap<String, (String, BTreeSet<String>)> = doc["candidate"]
        .as_array()
        .expect("candidates")
        .iter()
        .map(|r| {
            (
                r["function"].as_str().expect("function").to_string(),
                (
                    r["kappa"].as_str().expect("kappa").to_string(),
                    r["dependencies"]
                        .as_array()
                        .expect("dependencies")
                        .iter()
                        .map(|d| d.as_str().expect("a kappa").to_string())
                        .collect(),
                ),
            )
        })
        .collect();
    let kappa = |f: &str| rows[f].0.clone();
    assert_eq!(rows["chain::leaf"].1, BTreeSet::new(), "{rows:?}");
    assert_eq!(
        rows["chain::middle"].1,
        BTreeSet::from([kappa("chain::leaf")])
    );
    assert_eq!(
        rows["chain::top"].1,
        BTreeSet::from([kappa("chain::middle")])
    );
    let listed: BTreeMap<String, BTreeSet<String>> = rows.values().cloned().collect();
    assert_eq!(
        uorust::mir::proof_batches(&listed, 1).expect("plan"),
        ["chain::leaf", "chain::middle", "chain::top"]
            .map(|f| BTreeSet::from([kappa(f)]))
            .to_vec()
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// A planted defect: a shard whose rust-src is absent. Its census refuses,
/// so the shard and the run are red, rather than translating every body
/// against no declarations and recording what it got.
#[test]
fn a_census_without_its_library_sources_refuses() {
    use uorust::mir::core;
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/core");
    let missing = fixture.join("absent/library");
    assert!(!missing.exists());
    assert!(
        core::core_census(&missing, &fixture.join("mir")).is_err(),
        "a census with no rust-src must refuse"
    );
}

/// Each library workflow's shards read rust-src before translating, and
/// its merge writes the register only when every shard succeeded.
#[test]
fn library_shards_read_their_sources_and_merge_only_whole() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    for workflow in ["core.yml", "std.yml"] {
        let text = std::fs::read_to_string(root.join(".github/workflows").join(workflow))
            .expect("workflow");
        let translate = text
            .lines()
            .find(|l| l.contains("--only '$MODULE'"))
            .expect("the shard's census");
        let fetch = translate
            .find("scripts/mir/dump-lib.sh")
            .expect("rust-src fetched");
        assert!(fetch < translate.find("target/bin/uorust").expect("census"));
        let merge = &text[text.find("\n  merge:").expect("merge job")..];
        let refuse = merge
            .find("Refuse a partial set of shards")
            .expect("refusal");
        assert!(merge[refuse..].contains("needs.shard.result != 'success'"));
        assert!(refuse < merge.find("uorust merge").expect("merge step"));
        // The merged register leaves only as a proposal packaged after the
        // refusal and the merge; nothing is pushed.
        let package = merge
            .find("scripts/ci/proposal_producer.py")
            .expect("proposal step");
        assert!(merge.find("uorust merge").expect("merge step") < package);
        assert!(!merge.contains("scripts/ci/land-register.sh"));
        assert!(!merge.contains("contents: write"));
    }
}

/// The witness of `crates/uorust/core/retracted.toml`'s row: a switch on
/// `cmp::Ordering`'s discriminant reads the discriminants core declares
/// (-1, 0, 1; a switch prints -1 as its `i8` bits, 255), not the variants'
/// indices. Read by index, the arm on 255 matched no variant and its call
/// was never lowered, so the body translated as if `Less` took the
/// otherwise arm (and `then_with`'s arm on 0 ran its closure on `Less`).
#[test]
fn a_switch_on_ordering_reads_its_declared_discriminants() {
    use uorust::mir::core;
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ordering");
    let shards = core::core_census(&fixture.join("library"), &fixture.join("mir")).expect("census");
    let row = shards
        .iter()
        .flat_map(|s| &s.rows)
        .find(|r| r.path == "core::cmp::less_reaches")
        .expect("less_reaches");
    // `Less` reaches the call this fixture leaves undefined.
    assert!(row.digest.is_none(), "{row:?}");
    let cause = row.cause.as_deref().unwrap_or_default();
    assert!(cause.contains("absent"), "{cause}");
    let row = |path: &str| {
        shards
            .iter()
            .flat_map(|s| &s.rows)
            .find(|r| r.path == path)
            .unwrap_or_else(|| panic!("{path}"))
    };
    // An arm on each declared discriminant leaves the otherwise arm
    // unreached; read by index, `Greater` (2) fell to it.
    let every = row("core::cmp::every_arm");
    assert!(every.digest.is_some(), "{every:?}");
    // `Less`, the first variant, takes the otherwise arm, not the arm on 0.
    let equal = row("core::cmp::equal_arm");
    let cause = equal.cause.as_deref().unwrap_or_default();
    assert!(cause.contains("on_other"), "{cause}");
}

/// The witness of `crates/uorust/core/retracted.toml`'s `int_sqrt` rows:
/// rustc prints two constant items of `u32_stages`, `middle_stage!`'s
/// `HALF_BITS` (`u16::BITS >> 1`) and `last_stage!`'s (`u32::BITS >> 1`),
/// and every use of either, under one path; only the dumps' file names
/// tell them apart (`HALF_BITS#1`). The census took the first dump it read
/// for the path, `last_stage!`'s, so `middle_stage!`'s `u16`
/// `LOWER_HALF_1_BITS` read 16 where its own item is 8. A use of such a
/// path is now residue.
#[test]
fn a_constant_path_rustc_prints_for_two_items_is_refused() {
    use uorust::mir::core;
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/twins");
    // The two items have other values: `u32`'s `BITS` and `u16`'s.
    let mut names: Vec<PathBuf> = std::fs::read_dir(fixture.join("mir/num"))
        .expect("dumps")
        .map(|e| e.expect("dump").path())
        .filter(|p| p.to_string_lossy().contains("-HALF_BITS"))
        .collect();
    names.sort();
    let texts: Vec<String> = names
        .iter()
        .map(|p| std::fs::read_to_string(p).expect("dump"))
        .collect();
    assert_eq!(texts.len(), 2);
    // The first read, the one the old census took, is `u32`'s; the `u16`
    // constant that uses it is `middle_stage!`'s, whose own is `u16`'s.
    assert!(
        texts[0].contains("const num::<impl u32>::BITS"),
        "{}",
        texts[0]
    );
    assert!(
        texts[1].contains("const num::<impl u16>::BITS"),
        "{}",
        texts[1]
    );
    let lower = std::fs::read_to_string(
        fixture.join("mir/num/core.num-imp-int_sqrt-u32_stages-LOWER_HALF_1_BITS.2-2-012.ElaborateBoxDerefs.before.mir"),
    )
    .expect("lower");
    assert!(lower.contains("const u32_stages::LOWER_HALF_1_BITS: u16"));
    let shards = core::core_census(&fixture.join("library"), &fixture.join("mir")).expect("census");
    let rows: Vec<&core::CoreRow> = shards.iter().flat_map(|s| &s.rows).collect();
    let half: Vec<&&core::CoreRow> = rows
        .iter()
        .filter(|r| r.path.contains("::HALF_BITS"))
        .collect();
    assert_eq!(half.len(), 2, "{rows:?}");
    assert!(half.iter().all(|r| r.digest.is_some()), "{half:?}");
    assert_ne!(
        half[0].digest, half[1].digest,
        "the two items' values differ"
    );
    let user = rows
        .iter()
        .find(|r| r.path.ends_with("::LOWER_HALF_1_BITS"))
        .expect("LOWER_HALF_1_BITS");
    let cause = user.cause.as_deref().unwrap_or_default();
    assert!(cause.contains("more than one constant item"), "{user:?}");
}

/// Every retraction of a library register names its body by a κ and path
/// the register holds, and its witness is a test of these tests, which
/// `cargo test` runs: a retraction whose witness fails is a red run.
#[test]
fn every_retraction_is_witnessed() {
    let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut tests = String::new();
    for entry in std::fs::read_dir(crate_dir.join("tests")).expect("tests") {
        let p = entry.expect("entry").path();
        if p.extension().is_some_and(|x| x == "rs") {
            tests.push_str(&std::fs::read_to_string(&p).expect("test source"));
        }
    }
    for register in ["core", "std"] {
        let dir = crate_dir.join(register);
        for r in uorust::queue::retractions(&dir).expect("retractions") {
            let test = format!("#[test]\nfn {}() {{", r.witness);
            assert!(tests.contains(&test), "{}: no test {}", r.path, r.witness);
            let held = std::fs::read_dir(&dir)
                .expect("register")
                .filter_map(Result::ok)
                .filter(|e| {
                    e.path()
                        .file_stem()
                        .is_some_and(|n| n != uorust::queue::RETRACTED)
                })
                .filter_map(|e| std::fs::read_to_string(e.path()).ok())
                .any(|t| t.contains(&format!("path = {:?}\nkappa = \"{}\"", r.path, r.kappa)));
            assert!(held, "{} is no row of the {register} register", r.path);
        }
    }
}

/// Core's register: each body of a module shard translated at the canonical
/// instantiation and recorded by κ; a body recorded as translated that is
/// residue later is a regression the register refuses.
#[test]
fn core_bodies_are_translated_into_a_monotone_register() {
    use uorust::mir::core;
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/core");
    let shards = core::core_census(&fixture.join("library"), &fixture.join("mir")).expect("census");
    assert_eq!(shards.len(), 1);
    let bool_shard = &shards[0];
    assert_eq!(bool_shard.module, "bool");
    let status = |path: &str| {
        bool_shard
            .rows
            .iter()
            .find(|r| r.path == path)
            .map(|r| r.digest.is_some())
    };
    // The impl is named by the type its source implements; a generic body
    // is translated with its parameters at the canonical type.
    assert_eq!(status("core::bool::bool::then_some"), Some(true));
    assert_eq!(status("core::bool::bool::ok_or"), Some(true));
    // `then` calls its closure parameter, which the canonical type is not.
    assert_eq!(status("core::bool::bool::then"), Some(false));
    let row = bool_shard
        .rows
        .iter()
        .find(|r| r.path == "core::bool::bool::then_some")
        .expect("then_some");
    assert_eq!(row.at, format!("T={}", core::CANONICAL));

    let dir = std::env::temp_dir().join(format!("uorust-core-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    core::write_core_register(&dir, &shards).expect("writes");
    let summary = std::fs::read_to_string(dir.join("frontier.toml")).expect("summary");
    assert!(summary.contains("[module.bool]\nbodies = 4\ntranslated = 2\nresidue = 2"));
    assert!(core::core_regressions(&dir, &shards).is_empty());
    // A register that records `then` as translated refuses the census that
    // leaves it residue.
    let rows = std::fs::read_to_string(dir.join("bool.toml")).expect("rows");
    let then = rows
        .split("\n\n")
        .find(|r| r.contains("path = \"core::bool::bool::then\""))
        .expect("then's row");
    let forged = then
        .lines()
        .take_while(|l| !l.starts_with("status"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\nstatus = \"translated\"\ndigest = \"0\"";
    std::fs::write(dir.join("bool.toml"), rows.replace(then, &forged)).expect("forges");
    let regressed = core::core_regressions(&dir, &shards);
    assert_eq!(regressed.len(), 1, "{regressed:?}");
    assert!(regressed[0].starts_with("core::bool::bool::then:"));
    // Retracted by its κ and path, it may be residue; under another path,
    // or with no witness, it still refuses.
    let kappa = then
        .lines()
        .find_map(|l| l.strip_prefix("kappa = "))
        .expect("then's kappa");
    let retract = |path: &str, witness: &str| {
        std::fs::write(
            dir.join("retracted.toml"),
            format!("[[retracted]]\npath = {path:?}\nkappa = {kappa}\nreason = \"r\"\nwitness = {witness:?}\n"),
        )
        .expect("retracts");
        core::core_regressions(&dir, &shards)
    };
    assert!(retract("core::bool::bool::then", "w").is_empty());
    assert_eq!(retract("core::bool::bool::then_some", "w").len(), 1);
    assert_eq!(retract("core::bool::bool::then", "").len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Every body of the core fixture is embedded as a value of the MIR
/// datatype beside the semantics, with its census; dumps that do not say
/// the target they were built for are refused, since an integer's width
/// depends on it.
#[test]
fn every_core_body_is_embedded_ue_19() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/core");
    let work = std::env::temp_dir().join(format!("uorust-embed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    let out = work.join("out");
    let refused = uorust::embed::embed(
        "core",
        &fixture.join("library"),
        &fixture.join("mir"),
        &out,
        &[],
        &uorust::embed::Outputs::default(),
    );
    assert!(
        matches!(refused, Err(UorustError::Malformed { .. })),
        "{refused:?}"
    );
    // The fixture's dumps with the target the bodies were built for.
    let dumps = work.join("mir");
    std::fs::create_dir_all(dumps.join("bool")).expect("the dumps");
    for entry in std::fs::read_dir(fixture.join("mir/bool")).expect("the fixture") {
        let entry = entry.expect("a dump");
        std::fs::copy(entry.path(), dumps.join("bool").join(entry.file_name())).expect("copied");
    }
    std::fs::write(
        dumps.join("target.toml"),
        "triple = \"x86_64-unknown-linux-gnu\"\npointer_width = 64\n",
    )
    .expect("the target");
    let harness = work.join("harness");
    let census = uorust::embed::embed(
        "core",
        &fixture.join("library"),
        &dumps,
        &out,
        &[],
        &uorust::embed::Outputs {
            harness: Some(&harness),
            ..Default::default()
        },
    )
    .expect("the embedding");
    assert_eq!(census.bodies, 4);
    assert!(census.evaluable <= census.bodies);
    let rendered = census.render();
    assert!(rendered.contains("bodies = 4"), "{rendered}");
    let part =
        std::fs::read_to_string(out.join("src/CoreMir/BoolPart0.lex.tex")).expect("the bodies");
    assert_eq!(part.matches("result: Mir::Body").count(), 4);
    assert!(part.contains("\\importmodule{Mir}"));
    assert!(out.join("src/Mir.lex.tex").exists());
    let config = std::fs::read_to_string(out.join("lexlean.toml")).expect("the project");
    assert!(config.contains("\"src/CoreMir/BoolPart0.lex.tex\", \"src/Mir.lex.tex\""));
    assert_eq!(
        std::fs::read_to_string(out.join("census.toml")).expect("the census"),
        rendered
    );
    // No body of `bool` is a scalar method of an integer, so there is
    // nothing for a harness to call.
    assert!(!harness.exists());
    let _ = std::fs::remove_dir_all(&work);
}

#[test]
fn a_method_writing_its_struct_threads_it_ut_01() {
    let planted = scratch(
        "ue21-threading",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"mint\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            (
                "src/lib.rs",
                "/// A mint.\npub struct Mint {\n    /// Its supply.\n    pub supply: u64,\n    \
                 /// Whether it is initialized.\n    pub is_initialized: u8,\n}\n\nimpl Mint {\n    \
                 /// Marks it initialized.\n    pub fn set_initialized(&mut self) {\n        \
                 self.is_initialized = 1;\n    }\n\n    /// Writes the supply twice.\n    \
                 pub fn reset(&mut self, supply: u64) {\n        self.supply = supply;\n        \
                 self.is_initialized = 0;\n        self.supply = 7;\n    }\n\n    \
                 /// Reads through a mutable borrow.\n    pub fn take(&mut self) -> u64 {\n        \
                 self.supply\n    }\n}\n",
            ),
        ],
    );
    let files = project(&planted, "mint");
    let lifted = lifted_functions(&files);
    for setter in ["mint::Mint::set_initialized", "mint::Mint::reset"] {
        assert!(
            lifted.iter().any(|f| f == setter),
            "{setter} lifts: {lifted:?}"
        );
    }
    let behavior = text(&files, "src/Behavior.lex.tex");
    // The record the model's threadedRecord gives: the written field holds
    // the value, every other is projected from the value before the write.
    assert!(
        behavior
            .contains("(record Mint {supply := (project selfValue supply), isInitialized := 1})"),
        "{behavior}"
    );
    // The last write to supply wins: 7 is bound after the parameter.
    assert!(behavior.contains("supply := 7"), "{behavior}");
    let detail = residue_detail(&files, "mint::Mint::take").expect("take is a residue row");
    assert!(detail.contains("takes &mut self of"), "{detail}");
}

#[test]
fn a_write_through_a_nested_place_threads_it_ue_22() {
    let planted = scratch(
        "ue22-places",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"places\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            (
                "src/lib.rs",
                "/// An optional value: a tag and the value.\npub type COption<T> = ([u8; 4], T);\n\n\
                 /// An account.\npub struct Account {\n    /// Its mint.\n    pub mint: [u8; 32],\n    \
                 /// Its delegate.\n    pub delegate: COption<[u8; 32]>,\n    \
                 /// Its flags.\n    pub flags: [u8; 4],\n}\n\nimpl Account {\n    \
                 /// Clears the delegate.\n    pub fn clear_delegate(&mut self) {\n        \
                 self.delegate.0[0] = 0;\n    }\n\n    /// Sets the delegate.\n    \
                 pub fn set_delegate(&mut self, delegate: &[u8; 32]) {\n        \
                 self.delegate.0[0] = 1;\n        self.delegate.1 = *delegate;\n    }\n\n    \
                 /// Sets a flag it computes.\n    pub fn set_flag(&mut self, at: usize) {\n        \
                 self.flags[at] = 1;\n    }\n}\n",
            ),
        ],
    );
    let files = project(&planted, "places");
    let lifted = lifted_functions(&files);
    for setter in [
        "places::Account::clear_delegate",
        "places::Account::set_delegate",
    ] {
        assert!(
            lifted.iter().any(|f| f == setter),
            "{setter} lifts: {lifted:?}"
        );
    }
    let behavior = text(&files, "src/Behavior.lex.tex");
    // The index write keeps the tail and writes the head; the item write
    // projects the other item from the tuple before the write.
    assert!(behavior.contains("=> (cons 0 "), "{behavior}");
    assert!(behavior.contains("=> (cons 1 "), "{behavior}");
    assert!(behavior.contains("item1 := delegate"), "{behavior}");
    let detail = residue_detail(&files, "places::Account::set_flag").expect("set_flag is residue");
    assert!(detail.contains("place"), "{detail}");
}

#[test]
fn bytes_flags_and_unit_enums_convert_by_the_prelude_ue_23() {
    let planted = scratch(
        "ue23-conversions",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"bytes\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            (
                "src/lib.rs",
                "//! Bytes.\n/// A state.\n#[repr(u8)]\npub enum State {\n    /// Not yet.\n    Uninitialized,\n    \
                 /// Ready.\n    Initialized,\n    /// Stopped.\n    Frozen,\n}\n\n\
                 /// A code whose source sets its values.\npub enum Code {\n    /// Five.\n    A = 5,\n    /// Eight, as an expression.\n    B = 1 << 3,\n}\n\n\
                 /// A mint.\npub struct Mint {\n    /// Its supply.\n    pub supply: [u8; 8],\n    \
                 /// Its state.\n    pub state: u8,\n    /// Whether it is native.\n    pub native: u8,\n    /// Its flag bytes.\n    pub flags: [u8; 4],\n}\n\n\
                 impl Mint {\n    /// The supply.\n    pub fn supply(&self) -> u64 {\n        u64::from_le_bytes(self.supply)\n    }\n\n    \
                 /// Sets the supply.\n    pub fn set_supply(&mut self, supply: u64) {\n        self.supply = supply.to_le_bytes();\n    }\n\n    \
                 /// Sets the state.\n    pub fn set_state(&mut self, state: State) {\n        self.state = state as u8;\n    }\n\n    \
                 /// Sets the flag.\n    pub fn set_native(&mut self, value: bool) {\n        self.native = value as u8;\n    }\n\n    \
                 /// Sets the first flag byte, as SPL Token's set_native does.\n    pub fn set_flag(&mut self, value: bool) {\n        self.flags[0] = value as u8;\n    }\n}\n\n\
                 /// A code's value.\npub fn code(c: Code) -> u8 {\n    c as u8\n}\n",
            ),
        ],
    );
    let files = project(&planted, "bytes");
    let lifted = lifted_functions(&files);
    for f in [
        "bytes::Mint::supply",
        "bytes::Mint::set_supply",
        "bytes::Mint::set_state",
        "bytes::Mint::set_native",
        "bytes::Mint::set_flag",
    ] {
        assert!(lifted.iter().any(|l| l == f), "{f} lifts: {lifted:?}");
    }
    let behavior = text(&files, "src/Behavior.lex.tex");
    for needle in [
        "(Prelude::fromLeBytes (project selfValue supply))",
        "(Prelude::leBytes 8 supply)",
        "(Prelude::bitOf value)",
        "| State.Frozen => 2",
    ] {
        assert!(behavior.contains(needle), "{needle}: {behavior}");
    }
    let detail = residue_detail(&files, "bytes::code").expect("code is a residue row");
    assert!(detail.contains("discriminant"), "{detail}");
}

#[test]
fn a_crate_reads_the_types_of_the_crates_it_depends_on_ue_24() {
    let package = |name: &str, deps: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{deps}")
    };
    let planted = scratch(
        "ue24-crates",
        &[
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"iface\", \"prog\", \"other\"]\nresolver = \"2\"\n",
            ),
            ("iface/Cargo.toml", &package("iface", "")),
            ("iface/src/lib.rs", "//! Iface.\n/// Errors.\npub mod error;\n"),
            (
                "iface/src/error.rs",
                "//! Errors.\n/// An error.\n#[derive(Clone, Debug, Eq, PartialEq)]\npub enum TokenError {\n    \
                 /// Bad.\n    InvalidInstruction,\n    /// Worse.\n    Other,\n}\n",
            ),
            ("prog/Cargo.toml", &package("prog", "iface = { path = \"../iface\" }\n")),
            (
                "prog/src/lib.rs",
                "//! Prog.\nuse {\n    iface::{\n        error::TokenError,\n    },\n};\n\n\
                 /// Through the import.\npub fn grouped(x: u64) -> Result<u64, TokenError> {\n    \
                 if x > 0 {\n        Ok(x)\n    } else {\n        Err(TokenError::InvalidInstruction)\n    }\n}\n\n\
                 /// Through the full path.\npub fn pathed(x: u64) -> Result<u64, iface::error::TokenError> {\n    \
                 if x > 0 {\n        Ok(x)\n    } else {\n        Err(iface::error::TokenError::Other)\n    }\n}\n",
            ),
            ("other/Cargo.toml", &package("other", "")),
            (
                "other/src/lib.rs",
                "//! Other.\n/// A crate that does not depend on iface.\npub fn apart(x: u64) -> Result<u64, TokenError> {\n    \
                 Ok(x)\n}\n",
            ),
        ],
    );
    let files = project(&planted, "crates");
    let lifted = lifted_functions(&files);
    for f in ["prog::grouped", "prog::pathed"] {
        assert!(lifted.iter().any(|l| l == f), "{f} lifts: {lifted:?}");
    }
    let detail = residue_detail(&files, "other::apart").expect("apart is a residue row");
    assert!(detail.contains("TokenError"), "{detail}");
}

#[test]
fn an_error_converts_by_its_from_implementation_ue_25() {
    let planted = scratch(
        "ue25-from",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"errors\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            (
                "src/lib.rs",
                "//! Errors.\n/// A token error.\npub enum TokenError {\n    /// Bad.\n    InvalidInstruction,\n    /// Worse.\n    Other,\n}\n\n\
                 /// A program error.\npub enum ProgramError {\n    /// A custom code.\n    Custom(u32),\n    /// Bad input.\n    InvalidArgument,\n}\n\n\
                 impl From<TokenError> for ProgramError {\n    fn from(e: TokenError) -> Self {\n        ProgramError::Custom(e as u32)\n    }\n}\n\n\
                 /// Unpacks.\npub fn unpack(x: u64) -> Result<u64, TokenError> {\n    \
                 if x > 0 {\n        Ok(x)\n    } else {\n        Err(TokenError::InvalidInstruction)\n    }\n}\n\n\
                 /// Through `?`.\npub fn process(x: u64) -> Result<u64, ProgramError> {\n    let a = unpack(x)?;\n    Ok(a)\n}\n\n\
                 /// Through `into`.\npub fn reject() -> Result<u64, ProgramError> {\n    Err(TokenError::Other.into())\n}\n\n\
                 /// No conversion.\npub fn mismatch(x: u64) -> Result<u64, u32> {\n    let a = unpack(x)?;\n    Ok(a)\n}\n",
            ),
        ],
    );
    let files = project(&planted, "errors");
    let lifted = lifted_functions(&files);
    for f in ["errors::process", "errors::reject"] {
        assert!(lifted.iter().any(|l| l == f), "{f} lifts: {lifted:?}");
    }
    let behavior = text(&files, "src/Behavior.lex.tex");
    assert!(
        behavior
            .contains("(ctor Result.error [Nat, ProgramError] (programErrorFromTokenErrorFrom "),
        "{behavior}"
    );
    let detail = residue_detail(&files, "errors::mismatch").expect("mismatch is a residue row");
    assert!(detail.contains("? of another type"), "{detail}");
}

#[test]
fn self_and_its_associated_types_name_the_impl_ue_26() {
    let planted = scratch(
        "ue26-self",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"states\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            (
                "src/lib.rs",
                "//! States.\n/// A state.\npub enum State {\n    /// Not yet.\n    Uninitialized,\n    /// Ready.\n    Initialized,\n}\n\n\
                 /// An error.\npub enum Error {\n    /// Bad.\n    Invalid,\n}\n\n\
                 impl TryFrom<u8> for State {\n    type Error = Error;\n\n    \
                 fn try_from(value: u8) -> Result<Self, Self::Error> {\n        match value {\n            \
                 0 => Ok(State::Uninitialized),\n            1 => Ok(State::Initialized),\n            _ => Err(Error::Invalid),\n        }\n    }\n}\n\n\
                 /// A holder.\npub struct Holder {\n    /// Its state byte.\n    pub state: u8,\n}\n\n\
                 impl Holder {\n    /// Its state.\n    pub fn state(&self) -> Result<State, Error> {\n        State::try_from(self.state)\n    }\n\n    \
                 /// Its state from a flag, which no impl takes.\n    pub fn flagged(&self, f: bool) -> Result<State, Error> {\n        State::try_from(f)\n    }\n}\n",
            ),
        ],
    );
    let files = project(&planted, "states");
    let lifted = lifted_functions(&files);
    for f in ["states::State::try_from", "states::Holder::state"] {
        assert!(lifted.iter().any(|l| l == f), "{f} lifts: {lifted:?}");
    }
    let detail =
        residue_detail(&files, "states::Holder::flagged").expect("flagged is a residue row");
    assert!(detail.contains("try_from"), "{detail}");
}

#[test]
fn an_integer_read_as_a_fieldless_enum_is_its_variant_ue_27() {
    let planted = scratch(
        "ue27-transmute",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"codes\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            (
                "src/lib.rs",
                "//! Codes.\n/// A code whose source sets its values.\n#[repr(u8)]\npub enum Code {\n    /// Five.\n    A = 5,\n    /// Nine.\n    B = 9,\n    /// Ten.\n    C,\n}\n\n\
                 /// The code of a byte.\npub fn code(v: u8) -> Option<Code> {\n    match v {\n        \
                 5 | 9..=10 => Some(unsafe { core::mem::transmute::<u8, Code>(v) }),\n        _ => None,\n    }\n}\n\n\
                 /// A byte no variant has.\npub fn wide(v: u8) -> Option<Code> {\n    match v {\n        \
                 5..=6 => Some(unsafe { core::mem::transmute::<u8, Code>(v) }),\n        _ => None,\n    }\n}\n\n\
                 /// A code's value.\npub fn value(c: Code) -> u8 {\n    c as u8\n}\n\n\
                 impl Default for Code {\n    fn default() -> Code {\n        Code::A\n    }\n}\n\n\
                 /// Not the intrinsic, only its name.\npub mod local {\n    /// Always the default.\n    \
                 pub unsafe fn transmute<A, B: Default>(_a: A) -> B {\n        B::default()\n    }\n}\n\n\
                 /// A same-named function, which returns `Code::A` for 9.\npub fn shadowed(v: u8) -> Option<Code> {\n    \
                 match v {\n        9 => Some(unsafe { local::transmute::<u8, Code>(v) }),\n        _ => None,\n    }\n}\n",
            ),
        ],
    );
    let files = project(&planted, "codes");
    let lifted = lifted_functions(&files);
    for f in ["codes::code", "codes::value"] {
        assert!(lifted.iter().any(|l| l == f), "{f} lifts: {lifted:?}");
    }
    let behavior = text(&files, "src/Behavior.lex.tex");
    for needle in ["| Code.B => 9", "| Code.C => 10"] {
        assert!(behavior.contains(needle), "{needle}: {behavior}");
    }
    let detail = residue_detail(&files, "codes::wide").expect("wide is a residue row");
    assert!(detail.contains("unsafe"), "{detail}");
    // A function only named `transmute` is not read as the intrinsic: the
    // lift would otherwise state `Code.B` for 9, where Rust returns
    // `Code::A`.
    assert!(
        !lifted.iter().any(|l| l == "codes::shadowed"),
        "shadowed lifts: {lifted:?}"
    );
    assert!(
        residue_detail(&files, "codes::shadowed").is_some(),
        "shadowed is a residue row"
    );
    // The intrinsic's identity is established, or the arm is not read: a
    // crate that can make `core` or `std` name something else, or that
    // holds code a macro or an attribute writes, lifts no transmute, nor
    // does a transmute into an enum without a `#[repr(uN)]` of the source's
    // width.
    let code =
        "/// The code of a byte.\npub fn code(v: u8) -> Option<Code> {\n    match v {\n        \
                5 | 9..=10 => Some(unsafe { core::mem::transmute::<u8, Code>(v) }),\n        \
                _ => None,\n    }\n}\n";
    let unread_with = |name: &str, head: &str, enum_repr: &str, code: &str| {
        let src = format!(
            "//! Codes.\n{head}\n/// A code whose source sets its values.\n{enum_repr}pub enum Code {{\n    \
             /// Five.\n    A = 5,\n    /// Nine.\n    B = 9,\n    /// Ten.\n    C,\n}}\n\n{code}"
        );
        let planted = scratch(
            name,
            &[
                (
                    "Cargo.toml",
                    "[package]\nname = \"codes\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
                ),
                ("src/lib.rs", src.as_str()),
            ],
        );
        let files = project(&planted, "codes");
        let lifted = lifted_functions(&files);
        assert!(
            !lifted.iter().any(|l| l == "codes::code"),
            "{name}: code lifts: {lifted:?}"
        );
    };
    let unread = |name: &str, head: &str, enum_repr: &str| unread_with(name, head, enum_repr, code);
    let shadow = "/// Not core.\npub mod core {\n    /// Not mem.\n    pub mod mem {\n        \
                  /// Always the default.\n        \
                  pub unsafe fn transmute<A, B: Default>(_a: A) -> B {\n            B::default()\n        }\n    }\n}\n\
                  impl Default for Code {\n    fn default() -> Code {\n        Code::A\n    }\n}\n";
    unread("ue27-local-core", shadow, "#[repr(u8)]\n");
    unread(
        "ue27-renamed-core",
        "extern crate alloc as core;\n",
        "#[repr(u8)]\n",
    );
    unread(
        "ue27-use-as-std",
        "use alloc_shim as std;\n",
        "#[repr(u8)]\n",
    );
    unread(
        "ue27-macro",
        "macro_rules! made {\n    () => {};\n}\nmade!();\n",
        "#[repr(u8)]\n",
    );
    unread(
        "ue27-attribute",
        "",
        "#[repr(u8)]\n#[some_crate::rewrite]\n",
    );
    unread("ue27-no-repr", "", "");
    unread("ue27-other-width", "", "#[repr(u16)]\n");
    unread("ue27-c-repr", "", "#[repr(C, u8)]\n");
    // A `use` inside the function's own block that makes `core` another
    // module, which the crate's module scope does not show.
    unread_with(
        "ue27-block-core",
        "/// Not core.\npub mod fake {\n    /// Not mem.\n    pub mod mem {\n        \
         /// Always zero.\n        pub unsafe fn transmute<A, B>(_a: A) -> B {\n            \
         panic!(\"not mem\")\n        }\n    }\n}\n",
        "#[repr(u8)]\n",
        "/// The code of a byte.\npub fn code(v: u8) -> Option<Code> {\n    use crate::fake as core;\n    \
         match v {\n        5 | 9..=10 => Some(unsafe { core::mem::transmute::<u8, Code>(v) }),\n        \
         _ => None,\n    }\n}\n",
    );
}

#[test]
fn account_metas_and_branch_hints_lift_by_their_models_ue_28() {
    let planted = scratch(
        "ue28-builders",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"builder\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
                 [dependencies]\nsolana-instruction = \"2\"\nsolana-pubkey = \"2\"\npinocchio = \"0.9\"\n",
            ),
            // The packages the models pin, locked on the crate's own edges:
            // a model is bound to its locked package, not to a name (UE-28).
            (
                "Cargo.lock",
                "version = 4\n\n\
                 [[package]]\nname = \"builder\"\nversion = \"0.1.0\"\n\
                 dependencies = [\n \"pinocchio\",\n \"solana-instruction\",\n \"solana-pubkey\",\n]\n\n\
                 [[package]]\nname = \"pinocchio\"\nversion = \"0.9.3\"\n\
                 source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
                 checksum = \"b8afe4f39c0e25cc471b35b89963312791a5162d45a86578cbeaad9e5e7d1b3b\"\n\n\
                 [[package]]\nname = \"solana-instruction\"\nversion = \"2.3.3\"\n\
                 source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
                 checksum = \"bab5682934bd1f65f8d2c16f21cb532526fcc1a09f796e2cacdb091eee5774ad\"\n\n\
                 [[package]]\nname = \"solana-pubkey\"\nversion = \"2.4.0\"\n\
                 source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
                 checksum = \"9b62adb9c3261a052ca1f999398c388f1daf558a1b492f60a6d9e64857db4ff1\"\n",
            ),
            (
                "src/lib.rs",
                "//! Builders.\nuse pinocchio::hint::{likely, unlikely};\nuse solana_instruction::AccountMeta;\nuse solana_pubkey::Pubkey;\n\n\
                 /// The metas of a writable source and a read-only signer.\n\
                 pub fn metas(source: Pubkey, owner: Pubkey) -> Vec<AccountMeta> {\n    \
                 let mut accounts = Vec::with_capacity(2);\n    \
                 accounts.push(AccountMeta::new(source, false));\n    \
                 accounts.push(AccountMeta::new_readonly(owner, true));\n    accounts\n}\n\n\
                 /// A hinted test.\npub fn hinted(a: bool, b: bool) -> bool {\n    likely(a) && !unlikely(b)\n}\n",
            ),
        ],
    );
    let files = project(&planted, "builder");
    let lifted = lifted_functions(&files);
    for f in ["builder::metas", "builder::hinted"] {
        assert!(lifted.iter().any(|l| l == f), "{f} lifts: {lifted:?}");
    }
    let behavior = text(&files, "src/Behavior.lex.tex");
    assert!(behavior.contains("isWritable := true"), "{behavior}");
    assert!(behavior.contains("isWritable := false"), "{behavior}");
}

/// The `[[refusal]]` details of `reason` in a projection's frontier.
fn refusal_details(files: &BTreeMap<String, Vec<u8>>, reason: &str) -> Vec<String> {
    frontier_rows(files, "refusal")
        .iter()
        .filter(|r| r.get("reason").and_then(|v| v.as_str()) == Some(reason))
        .filter_map(|r| r.get("detail").and_then(|v| v.as_str()))
        .map(str::to_string)
        .collect()
}

#[test]
fn a_foreign_model_binds_only_its_pinned_package_ue_28() {
    const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";
    const GIT: &str = "git+https://example.invalid/solana-pubkey?rev=0";
    const PINNED: &str = "9b62adb9c3261a052ca1f999398c388f1daf558a1b492f60a6d9e64857db4ff1";
    const OTHER: &str = "16bcff57fc2a096f6c57851e22587a7a36b6fdaa567eab75bb0bcd06f449fcbc";
    const UNBOUND: &str = "unbound-foreign-model";
    let source = "//! Keys.\nuse solana_pubkey::Pubkey;\n\n\
                  /// A key, unchanged.\npub fn same(key: Pubkey) -> Pubkey {\n    key\n}\n";
    let manifest = |deps: &str| {
        format!("[package]\nname = \"keys\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n{deps}")
    };
    let locked = |edges: &str, packages: &[(&str, &str, &str)]| {
        let mut out = format!(
            "version = 4\n\n[[package]]\nname = \"keys\"\nversion = \"0.1.0\"\n\
             dependencies = [{edges}]\n"
        );
        for (version, from, checksum) in packages {
            out.push_str(&format!(
                "\n[[package]]\nname = \"solana-pubkey\"\nversion = \"{version}\"\n\
                 source = \"{from}\"\n"
            ));
            if !checksum.is_empty() {
                out.push_str(&format!("checksum = \"{checksum}\"\n"));
            }
        }
        out
    };
    let run = |name: &str, deps: &str, lock: Option<String>, src: &str| {
        let manifest = manifest(deps);
        let mut files = vec![("Cargo.toml", manifest.as_str()), ("src/lib.rs", src)];
        if let Some(lock) = &lock {
            files.push(("Cargo.lock", lock.as_str()));
        }
        project(&scratch(name, &files), "keys")
    };
    let plain = "[dependencies]\nsolana-pubkey = \"2\"\n";
    let pinned = [("2.4.0", REGISTRY, PINNED)];

    // Positive: the locked package is the one the model pins.
    let files = run(
        "ue28-bound",
        plain,
        Some(locked("\"solana-pubkey\"", &pinned)),
        source,
    );
    let lifted = lifted_functions(&files);
    assert!(
        lifted.iter().any(|l| l == "keys::same"),
        "same lifts: {lifted:?}"
    );
    assert_eq!(
        refused(&files, UNBOUND).0,
        0,
        "{:?}",
        refusal_details(&files, UNBOUND)
    );

    // Negatives: the model is not read, the function does not lift through
    // it, and one open refusal names the dependency and why.
    let git = "[dependencies]\n\
               solana-pubkey = { git = \"https://example.invalid/solana-pubkey\", rev = \"0\" }\n"
        .to_string();
    let patched = format!(
        "{plain}\n[patch.crates-io]\n\
         solana-pubkey = {{ git = \"https://example.invalid/solana-pubkey\", rev = \"0\" }}\n"
    );
    let git_locked = format!("{GIT}#0000000000000000000000000000000000000000");
    let cases: [(&str, String, Option<String>, &str); 14] = [
        (
            "ue28-wrong-source",
            git,
            Some(locked(
                "\"solana-pubkey\"",
                &[("2.4.0", git_locked.as_str(), "")],
            )),
            "the manifest names its source",
        ),
        (
            "ue28-wrong-version",
            plain.to_string(),
            Some(locked("\"solana-pubkey\"", &[("2.1.21", REGISTRY, OTHER)])),
            "not the model's solana-pubkey 2.4.0",
        ),
        (
            "ue28-patched",
            patched,
            Some(locked(
                "\"solana-pubkey\"",
                &[("2.4.0", git_locked.as_str(), "")],
            )),
            "is patched or replaced in the workspace manifest",
        ),
        (
            // A patch the manifest does not show (a cargo configuration's):
            // the locked package is not the pinned one.
            "ue28-lock-patched",
            plain.to_string(),
            Some(locked(
                "\"solana-pubkey\"",
                &[("2.4.0", git_locked.as_str(), "")],
            )),
            "not the model's solana-pubkey 2.4.0",
        ),
        (
            "ue28-renamed",
            "[dependencies]\npk = { package = \"solana-pubkey\", version = \"2\" }\n".to_string(),
            Some(locked("\"solana-pubkey\"", &pinned)),
            "renames it to pk",
        ),
        (
            "ue28-optional",
            "[dependencies]\nsolana-pubkey = { version = \"2\", optional = true }\n".to_string(),
            Some(locked("\"solana-pubkey\"", &pinned)),
            "it is optional",
        ),
        (
            "ue28-inactive-cfg",
            "[target.'cfg(any())'.dependencies]\nsolana-pubkey = \"2\"\n".to_string(),
            Some(locked("\"solana-pubkey\"", &pinned)),
            "declared only for cfg(any())",
        ),
        (
            "ue28-no-default-features",
            "[dependencies]\nsolana-pubkey = { version = \"2\", default-features = false }\n"
                .to_string(),
            Some(locked("\"solana-pubkey\"", &pinned)),
            "disables its default features",
        ),
        (
            "ue28-ambiguous",
            plain.to_string(),
            Some(locked(
                "\"solana-pubkey 2.4.0\"",
                &[("2.1.21", REGISTRY, OTHER), ("2.4.0", REGISTRY, PINNED)],
            )),
            "resolves 2 packages named solana-pubkey",
        ),
        (
            "ue28-unlocked",
            plain.to_string(),
            None,
            "has no record of keys 0.1.0",
        ),
        (
            // The manifest changed after the lock was written: the lock
            // records another version of the crate itself.
            "ue28-stale-package",
            plain.to_string(),
            Some(locked("\"solana-pubkey\"", &pinned).replacen(
                "version = \"0.1.0\"",
                "version = \"0.0.9\"",
                1,
            )),
            "has no record of keys 0.1.0",
        ),
        (
            // The manifest's requirement changed after the lock was written:
            // the locked release no longer satisfies it.
            "ue28-stale-requirement",
            "[dependencies]\nsolana-pubkey = \"3\"\n".to_string(),
            Some(locked("\"solana-pubkey\"", &pinned)),
            "does not satisfy the manifest's requirement ^3",
        ),
        (
            "ue28-no-edge",
            plain.to_string(),
            Some(locked("", &pinned)),
            "records no edge from keys 0.1.0",
        ),
        (
            "ue28-edge-mismatch",
            plain.to_string(),
            Some(locked("\"solana-pubkey 2.1.21\"", &pinned)),
            "its edge names solana-pubkey 2.1.21",
        ),
    ];
    for (name, deps, lock, why) in cases {
        let files = run(name, &deps, lock, source);
        let lifted = lifted_functions(&files);
        assert!(
            !lifted.iter().any(|l| l == "keys::same"),
            "{name}: same lifts through an unbound model: {lifted:?}"
        );
        let details = refusal_details(&files, UNBOUND);
        assert_eq!(details.len(), 1, "{name}: {details:?}");
        assert!(details[0].contains("solana-pubkey"), "{name}: {details:?}");
        assert!(details[0].contains(why), "{name}: {why}: {details:?}");
    }

    // A model that names another model's type is bound only with it:
    // solana-instruction's AccountMeta holds solana-pubkey's Pubkey.
    let alone = scratch(
        "ue28-requires",
        &[
            (
                "Cargo.toml",
                manifest("[dependencies]\nsolana-instruction = \"2\"\n").as_str(),
            ),
            (
                "Cargo.lock",
                "version = 4\n\n[[package]]\nname = \"keys\"\nversion = \"0.1.0\"\n\
                 dependencies = [\"solana-instruction\"]\n\n\
                 [[package]]\nname = \"solana-instruction\"\nversion = \"2.3.3\"\n\
                 source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
                 checksum = \"bab5682934bd1f65f8d2c16f21cb532526fcc1a09f796e2cacdb091eee5774ad\"\n",
            ),
            (
                "src/lib.rs",
                "//! Keys.\nuse solana_instruction::AccountMeta;\n\n\
                 /// A meta, unchanged.\npub fn meta(m: AccountMeta) -> AccountMeta {\n    m\n}\n",
            ),
        ],
    );
    let files = project(&alone, "keys");
    let details = refusal_details(&files, UNBOUND);
    assert_eq!(details.len(), 1, "{details:?}");
    assert!(details[0].contains("solana-instruction"), "{details:?}");
    assert!(details[0].contains("names solana_pubkey"), "{details:?}");

    // No model is attributed to a local type: a crate's own `Pubkey`, with
    // the model bound beside it or with no modeled dependency at all, keeps
    // its own fields, and a crate without a modeled dependency is refused
    // nothing.
    let local = "//! Keys.\n/// Local keys.\npub mod local {\n    /// A local key.\n    \
                 pub struct Pubkey(pub u64);\n}\n\n\
                 /// A local key's value.\npub fn width(key: local::Pubkey) -> u64 {\n    key.0\n}\n";
    let files = run(
        "ue28-local-bound",
        plain,
        Some(locked("\"solana-pubkey\"", &pinned)),
        local,
    );
    let lifted = lifted_functions(&files);
    assert!(
        lifted.iter().any(|l| l == "keys::width"),
        "width lifts: {lifted:?}"
    );
    let files = run(
        "ue28-local-alone",
        "[dependencies]\nserde = \"1\"\n",
        Some(locked("", &[])),
        local,
    );
    let lifted = lifted_functions(&files);
    assert!(
        lifted.iter().any(|l| l == "keys::width"),
        "width lifts: {lifted:?}"
    );
    assert_eq!(refused(&files, UNBOUND).0, 0);
    // A file of the crate's own whose path spells a model is refused, not
    // read as the model.
    let bare = manifest("");
    let sneaky = scratch(
        "ue28-spelled",
        &[
            ("Cargo.toml", bare.as_str()),
            (
                "src/lib.rs",
                "//! Keys.\n#[path = \"<model of solana_pubkey>.rs\"]\npub mod sneaky;\n",
            ),
            (
                "src/<model of solana_pubkey>.rs",
                "//! Not a model.\n/// A key.\npub struct Pubkey(pub u64);\n",
            ),
        ],
    );
    let refused_whole = uorust::project_workspace(&sneaky, &options("keys"));
    let error = refused_whole.expect_err("a file spelling a model is refused");
    assert!(
        error.to_string().contains("spells a dependency model"),
        "{error}"
    );
}

/// A path two cfg variants define, of which the dump compiles one body
/// (#37): one residue `Collision` row, and no translation or declaration of
/// either body, even on the trial that admits every translation.
#[test]
fn a_cfg_pair_reaches_no_mir_translation() {
    let trial = walk(Default::default(), uorust::mir::Trial::All);
    assert_eq!(
        residue_detail(&trial, "walk::split").as_deref(),
        Some("another function of the crate is also named walk::split")
    );
    let behavior = text(&trial, "src/Behavior.lex.tex");
    // The name the MIR path gives a free function (project.rs, the residue
    // loop): `split`, or `walkSplit` where another definition took `split`.
    // Both are absent.
    for name in ["split", "walkSplit"] {
        assert!(
            !behavior.contains(&format!("name: {name},")),
            "{name} is declared"
        );
    }
    let listing = text(&trial, uorust::mir::CANDIDATES);
    assert!(!listing.contains("function = \"walk::split\""), "{listing}");
}

/// UE-17, T5 of the `&mut` slice: the translation of core's
/// `impl AddAssign<&u8> for u8` (`forward_ref_op_assign!`, whose body passes
/// its `&mut self` on) agrees with the translation of the by-value
/// `impl AddAssign for u8` it calls, on concrete inputs, as `lexlean verify`
/// decides. Both come from the census of the `core-mut-borrow` fixture (real
/// dumps of the pinned toolchain), as `uorust core` translates them, and are
/// checked in the project the bridge writes for those dumps (its `Mir` and
/// `Prelude`), with one module of their declarations and a theorem per
/// input, proved by reduction.
///
/// Core builds these bodies with overflow checks on, so `u8 += u8` panics
/// past 255 and the by-value translation carries that as its overflow
/// theorem: the inputs stay within `u8` (0+0, 1+2, 255+0, 200+55). At each,
/// the forwarder equals the by-value impl and equals core's sum written
/// independently (0, 3, 255, 255) in the result the translation returns,
/// `TupleUnitNat` with the new `self` as `item1`. The control: the same
/// project with one false theorem added (1+2 as 4+0) must be refused, and
/// only by Lean rejecting that theorem's proof (`LLV7002`) at its lines,
/// after `lexlean lock` succeeds; the identical project without it
/// verifies, so syntax, imports, configuration and the lock are not the
/// cause. With the slice's fix reverted the forwarder is residue
/// (`mir::Ty: mut u8`) and this test fails there.
#[test]
fn a_translated_mut_forwarder_agrees_with_the_by_value_impl_ue_17() {
    use uorust::mir::core;
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/core-mut-borrow");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("mut-forwarder-agrees");
    let _ = std::fs::remove_dir_all(&work);
    let dumps = work.join("mir");
    std::fs::create_dir_all(dumps.join("ops")).expect("the dumps");
    for entry in std::fs::read_dir(fixture.join("mir/ops")).expect("the fixture") {
        let entry = entry.expect("a dump");
        std::fs::copy(entry.path(), dumps.join("ops").join(entry.file_name())).expect("copied");
    }
    std::fs::write(
        dumps.join("target.toml"),
        "triple = \"x86_64-unknown-linux-gnu\"\npointer_width = 64\n",
    )
    .expect("the target");
    let scope = core::Scope::library("core", uorust::mir::TOOLCHAIN);
    let shards = core::census(&scope, &fixture, &dumps, &[]).expect("the census");
    let rows: Vec<&core::CoreRow> = shards.iter().flat_map(|s| s.rows.iter()).collect();
    // The forwarder translates: with the fix reverted its row is residue at
    // the instance name `mut u8`.
    let forwarder = rows
        .iter()
        .find(|r| {
            r.path
                .contains("internal_macros.rs:61:9: 61:36>::add_assign")
        })
        .expect("the forwarder's row");
    let forwarded = forwarder.shallow.as_ref().unwrap_or_else(|| {
        panic!(
            "the forwarder does not translate: {:?}",
            forwarder.cause.as_deref()
        )
    });
    // The by-value impl of `u8`: of the two bodies at its path, the one whose
    // overflow theorem bounds a `u8`.
    let by_value = rows
        .iter()
        .filter(|r| r.path.contains("ops/arith.rs:786:9: 786:36>::add_assign"))
        .filter_map(|r| r.shallow.as_ref())
        .find(|s| s.decls.iter().any(|(_, d)| d.contains("(255 <? ")))
        .expect("the by-value impl of u8 translates, with its overflow theorem");
    for s in [forwarded, by_value] {
        let types: Vec<&str> = s.parameters.iter().map(|(_, t)| t.as_str()).collect();
        assert_eq!(types, ["Nat", "Nat"], "{}'s parameters", s.function);
    }
    assert_eq!(forwarded.result, by_value.result, "one result type");
    // Their definitions, each after those it names; theorems (the overflow
    // obligations) are left out: the inputs below are within them.
    let mut decls: Vec<(String, String)> = Vec::new();
    for (n, d) in forwarded.decls.iter().chain(&by_value.decls) {
        if !d.trim_start().starts_with("theorem{") && !decls.iter().any(|(m, _)| m == n) {
            decls.push((n.clone(), d.clone()));
        }
    }
    let names: Vec<String> = decls.iter().map(|(n, _)| n.clone()).collect();
    let mentions = |text: &str, name: &str| {
        text.match_indices(name).any(|(i, _)| {
            let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
            !word(text[..i].chars().next_back()) && !word(text[i + name.len()..].chars().next())
        })
    };
    let mut ordered: Vec<(String, String)> = Vec::new();
    while ordered.len() < decls.len() {
        let next = decls
            .iter()
            .find(|(n, d)| {
                !ordered.iter().any(|(m, _)| m == n)
                    && names
                        .iter()
                        .all(|m| m == n || !mentions(d, m) || ordered.iter().any(|(o, _)| o == m))
            })
            .unwrap_or_else(|| panic!("a cycle among {names:?}"))
            .clone();
        ordered.push(next);
    }
    // The bridge's project of the dumps: the evaluator and the prelude the
    // shallow translations are written against.
    let (shallow, project) = (work.join("shallow"), work.join("bridge"));
    uorust::bridge::write_shallow(&shallow, &shards).expect("the shallow translations");
    uorust::embed::embed(
        "core",
        &fixture.join("library"),
        &dumps,
        &work.join("embedding"),
        &[],
        &uorust::embed::Outputs {
            bridge: Some((&shallow, &project)),
            ..Default::default()
        },
    )
    .expect("the embedding and its bridge project");
    let (f, g) = (&forwarded.function, &by_value.function);
    // The result both take is `((), u8)` threaded as the tuple the
    // translation names `TupleUnitNat` (`Ty::Tuple([Unit, Nat])`, rendered
    // by `Ty::render`), whose value `lift::tuple_value` writes as a record
    // of `item0` and `item1`: the expected results are written in it.
    assert_eq!(forwarded.result, "TupleUnitNat", "the forwarder's result");
    let state = |n: u32| format!("(record TupleUnitNat {{item0 := (), item1 := {n}}})");
    let theorem = |name: &str, statement: String| {
        format!("theorem{{\n  name: {name},\n  parameters: [],\n  statement: {statement},\n  proof: reflexivity{{}}\n}}")
    };
    let mut agreements = Vec::new();
    // The forwarder against the by-value impl, and against core's own sum
    // written independently: 0+0 = 0, 1+2 = 3, 255+0 = 255, 200+55 = 255.
    for (tag, a, b, sum) in [
        ("Zero", 0, 0, 0),
        ("OneTwo", 1, 2, 3),
        ("Max", 255, 0, 255),
        ("ToMax", 200, 55, 255),
    ] {
        agreements.push(theorem(
            &format!("t5Agree{tag}"),
            format!("(({f} {a} {b}) = ({g} {a} {b}))"),
        ));
        agreements.push(theorem(
            &format!("t5Result{tag}"),
            format!("(({f} {a} {b}) = {})", state(sum)),
        ));
    }
    let module = "BridgePart900000";
    let path = format!("src/{module}.lex.tex");
    // The module's text, and the lines `[start, end)` of the theorem named
    // `refuted`, if it holds one.
    let render = |theorems: &[(String, String)]| -> (String, Option<(usize, usize)>) {
        let mut text = format!(
            "\\begin{{lexlean}}{{{module}}}\n\\useglossary{{lexlean.std.bool@1.2.0}}\n\
             \\useglossary{{lexlean.std.nat@1.2.0}}\n\\useglossary{{uorust.mir@1.0.0}}\n\
             \\importmodule{{Mir}}\n\\importmodule{{Prelude}}\n\\title{{Embedded MIR checks}}\n\\begin{{semanticmodule}}\n"
        );
        for (_, d) in &ordered {
            text.push_str(d);
            text.push_str("\n\n");
        }
        let mut lines = None;
        for (name, t) in theorems {
            let start = text.matches('\n').count() + 1;
            text.push_str(t);
            text.push_str("\n\n");
            if name == "t5Refuted" {
                lines = Some((start, text.matches('\n').count() + 1));
            }
        }
        text.push_str("\\end{semanticmodule}\n\\end{lexlean}\n");
        (text, lines)
    };
    let config = project.join("lexlean.toml");
    let toml_text = std::fs::read_to_string(&config).expect("the project's config");
    let toml_text: String = toml_text
        .lines()
        .map(|l| match l.strip_prefix("entrypoints = [") {
            Some(rest) if !l.contains(&path) => format!("entrypoints = [\"{path}\", {rest}\n"),
            _ => format!("{l}\n"),
        })
        .collect();
    std::fs::write(&config, toml_text).expect("the config");
    let lexlean = |args: &[&str]| {
        std::process::Command::new("lexlean")
            .args(args)
            .current_dir(&project)
            .output()
            .expect("lexlean runs (the pinned SDK puts it on PATH)")
    };
    // lock, then verify with JSON diagnostics: (lock succeeded, the report).
    let check = |theorems: &[(String, String)]| {
        let (text, lines) = render(theorems);
        std::fs::write(project.join(&path), text).expect("the module");
        let lock = lexlean(&["lock"]);
        assert!(
            lock.status.success(),
            "lexlean lock: {}",
            String::from_utf8_lossy(&lock.stderr)
        );
        let out = lexlean(&["verify", "--diagnostic-format", "json"]);
        let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "lexlean verify's report: {e}: {}",
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (out.status.success(), report, lines)
    };
    let named: Vec<(String, String)> = agreements
        .iter()
        .map(|t| {
            let name = t
                .lines()
                .find_map(|l| l.trim().strip_prefix("name: "))
                .expect("a theorem's name")
                .trim_end_matches(',')
                .to_string();
            (name, t.clone())
        })
        .collect();
    // Every agreement and every expected result verifies.
    let (ok, report, _) = check(&named);
    assert!(
        ok && report.get("success").and_then(serde_json::Value::as_bool) == Some(true),
        "the forwarder disagrees: {report}"
    );
    // The control: the same project with one false theorem added, 1+2 as
    // 4+0, is refused, and only by Lean rejecting that theorem's proof
    // (LLV7002, "Lean rejected", as `uorust prove` records the verifier's
    // refusals in lift-verdicts.toml), at its lines of the module.
    let mut planted = named.clone();
    planted.push((
        "t5Refuted".to_string(),
        theorem("t5Refuted", format!("(({f} 1 2) = ({g} 4 0))")),
    ));
    let (ok, report, lines) = check(&planted);
    let (start, end) = lines.expect("the planted theorem's lines");
    assert!(!ok, "a false agreement verified: {report}");
    assert_eq!(
        report.get("success").and_then(serde_json::Value::as_bool),
        Some(false),
        "{report}"
    );
    let errors: Vec<&serde_json::Value> = report
        .get("diagnostics")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter(|d| d.get("severity").and_then(serde_json::Value::as_str) == Some("error"))
        .collect();
    assert!(!errors.is_empty(), "a refusal without an error: {report}");
    for d in &errors {
        let code = d.get("code").and_then(serde_json::Value::as_str);
        let message = d
            .get("message")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        let primary = d.get("primary");
        let at = primary
            .and_then(|p| p.get("path"))
            .and_then(serde_json::Value::as_str);
        let line = primary
            .and_then(|p| p.get("line_start"))
            .and_then(serde_json::Value::as_u64)
            .and_then(|l| usize::try_from(l).ok());
        assert_eq!(code, Some("LLV7002"), "not a proof refusal: {d}");
        assert!(message.contains("Lean rejected"), "not Lean's refusal: {d}");
        let on_theorem = message.contains("t5Refuted")
            || (at == Some(path.as_str()) && line.is_some_and(|l| (start..end).contains(&l)));
        assert!(
            on_theorem,
            "a refusal not of the planted theorem (lines {start}..{end}): {d}"
        );
    }
    let _ = std::fs::remove_dir_all(&work);
}

/// SB-78: a registered number type keeps the reading its locked archive
/// admits, and a lock that names another archive leaves it unlifted.
/// Ported-from: 5522629b (`registered_number_alias_keeps_its_admitted_model_ue_30`).
#[test]
fn registered_number_alias_keeps_its_admitted_model_sb_78() {
    let dir = scratch("registered-number-alias", &[
        ("Cargo.toml", "[package]\nname = \"number_alias\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"1.97\"\n[dependencies]\nnum-bigint = \"=0.4.8\"\nnum-rational = \"=0.4.2\"\n"),
        ("src/lib.rs", "use num_rational::BigRational;\nuse num_bigint::BigInt;\npub fn keep(r: BigRational) -> BigRational { r }\npub fn whole(n: BigInt) -> BigInt { n }\npub fn path(n: &::num_bigint::BigInt) -> num_bigint::BigInt { n.clone() }\npub fn both(r: BigRational, n: BigInt) -> (BigRational, BigInt) { (r, n) }\npub fn equal(a: BigRational, b: BigRational) -> bool { a == b }\n"),
    ]);
    let locked = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("Cargo lock");
    assert!(
        locked.status.success(),
        "{}",
        String::from_utf8_lossy(&locked.stderr)
    );
    let lifted = |files: &BTreeMap<String, Vec<u8>>| -> Vec<String> {
        frontier_rows(files, "lifted")
            .iter()
            .filter_map(|row| row["function"].as_str().map(str::to_string))
            .collect()
    };
    let files = project(&dir, "number_alias");
    let read = lifted(&files);
    for name in ["keep", "whole", "path", "both"] {
        assert!(
            read.contains(&format!("number_alias::{name}")),
            "the registered type lost its model: {name}: {read:?}"
        );
    }
    // The stored pair of a ratio is not its value: no equality is read.
    assert!(
        !read.contains(&"number_alias::equal".to_string()),
        "a ratio's stored pairs were compared as its values"
    );
    let lock = dir.join("Cargo.lock");
    let original = std::fs::read_to_string(&lock).expect("lock");
    let checksum = "f83d14da390562dca69fc84082e73e548e1ad308d24accdedd2720017cb37824";
    assert!(
        original.contains(checksum),
        "the fixture did not lock the registered archive"
    );
    std::fs::write(
        &lock,
        original.replace(checksum, &"0".repeat(checksum.len())),
    )
    .expect("planted wrong checksum");
    let read = lifted(&project(&dir, "number_alias"));
    assert!(
        !read.contains(&"number_alias::keep".to_string()),
        "a different archive acquired the registered model"
    );
    // The integer's own archive is still the one read.
    assert!(read.contains(&"number_alias::whole".to_string()));
    std::fs::write(&lock, &original).expect("restored lock");
    // A configuration that replaces the source: no reading holds, and the
    // projection says why.
    std::fs::create_dir_all(dir.join(".cargo")).expect("config dir");
    std::fs::write(
        dir.join(".cargo/config.toml"),
        "[source.crates-io]\nreplace-with = \"vendored\"\n[source.vendored]\ndirectory = \"vendor\"\n",
    )
    .expect("replacing configuration");
    let files = project(&dir, "number_alias");
    assert!(lifted(&files).iter().all(|f| f != "number_alias::whole"));
    let frontier = text(&files, "frontier.toml");
    assert!(
        frontier.contains("reason = \"source-replaced\""),
        "{frontier}"
    );
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-11: locked JSON values pass through formal functions in Prelude's
/// recursive carriers, and no comparison is read without a faithful
/// equality model. Ported-from: 3970cdc3
/// (`locked_json_carriers_preserve_data_and_refuse_unmodeled_equality_ue_33`);
/// the source's `lexlean verify` of the projection needs the pinned SDK and
/// is not run here.
#[test]
fn locked_json_carriers_preserve_data_and_refuse_unmodeled_equality_sb_11() {
    let dir = scratch("registered-json-carrier", &[
        ("Cargo.toml", "[package]\nname = \"json_carrier\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\nserde_json = \"=1.0.114\"\n"),
        ("src/lib.rs", "use serde_json::{Value, Number};\n#[derive(PartialEq)] pub struct Held { pub payload: Value, pub id: u8 }\npub fn keep(v: Value) -> Value { v }\npub fn number(n: Number) -> Number { n }\npub fn pair(v: Value, n: u8) -> (Value, u8) { (v, n) }\npub fn id(h: &Held) -> u8 { h.id }\npub fn compared(a: Value, b: Value) -> bool { a == b }\npub fn numbers_equal(a: Number, b: Number) -> bool { a == b }\npub fn held_equal(a: Held, b: Held) -> bool { a == b }\n"),
    ]);
    let locked = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock");
    assert!(
        locked.status.success(),
        "{}",
        String::from_utf8_lossy(&locked.stderr)
    );
    let files = project(&dir, "json_carrier");
    let functions = |files: &BTreeMap<String, Vec<u8>>| -> Vec<String> {
        frontier_rows(files, "lifted")
            .iter()
            .filter_map(|row| row["function"].as_str().map(str::to_string))
            .collect()
    };
    let lifted = functions(&files);
    for function in [
        "json_carrier::keep",
        "json_carrier::number",
        "json_carrier::pair",
        "json_carrier::id",
    ] {
        assert!(
            lifted.iter().any(|name| name == function),
            "carrier function did not lift: {function}: {lifted:?}"
        );
    }
    for function in [
        "json_carrier::compared",
        "json_carrier::numbers_equal",
        "json_carrier::held_equal",
    ] {
        assert!(
            !lifted.iter().any(|name| name == function),
            "Unmodeled JSON equality lifted: {function}"
        );
    }
    // The carriers are the prelude's, with the six variants and the four
    // numeric storage alternatives, and the functions name them.
    let prelude = text(&files, "src/Prelude.lex.tex");
    for constructor in [
        "{name: Null, fields: []}",
        "{name: Object, fields: [(List (String * JsonValue))]}",
        "{name: PosInt, fields: [UInt64]}",
        "{name: NegInt, fields: [Int64]}",
        "{name: FloatBits, fields: [UInt64]}",
        "{name: PrecisionText, fields: [String]}",
    ] {
        assert!(prelude.contains(constructor), "{constructor}");
    }
    let behavior = text(&files, "src/Behavior.lex.tex");
    assert!(behavior.contains("Prelude::JsonValue"), "{behavior}");
    assert!(behavior.contains("Prelude::JsonNumber"), "{behavior}");
    let lock = dir.join("Cargo.lock");
    let original = std::fs::read_to_string(&lock).expect("lock");
    let checksum = "c5f09b1bd632ef549eaa9f60a1f8de742bdbc698e6cee2095fc84dde5f549ae0";
    assert!(original.contains(checksum));
    std::fs::write(&lock, original.replace(checksum, &"0".repeat(64))).expect("wrong checksum");
    assert!(
        functions(&project(&dir, "json_carrier")).is_empty(),
        "An unregistered archive acquired the JSON model"
    );
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-14: an immutable slice owner retains the whole ordered sequence.
/// Ported-from: f6dd5c58
/// (`owned_slices_retain_sequences_without_snapshotting_cells_ue_36`); the
/// source's `lexlean verify` of the projection needs the pinned SDK and is
/// not run here.
#[test]
fn owned_slices_retain_sequences_without_snapshotting_cells_sb_14() {
    let dir = scratch("owned-slices", &[
        ("Cargo.toml", "[package]\nname = \"owned_slices\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("src/lib.rs", "use std::{cell::Cell, rc::Rc, sync::Arc};\npub struct Held { pub order: Rc<[u8]> }\npub fn keep(x: Box<[u8]>) -> Box<[u8]> { x }\npub fn arc_keep(x: Arc<[u8]>) -> Arc<[u8]> { x }\npub fn len(x: &Held) -> usize { x.order.len() }\npub fn cloned(x: &Held) -> Rc<[u8]> { x.order.clone() }\npub fn counts(x: &Held) -> usize { Rc::strong_count(&x.order) }\npub fn cells(x: Rc<[Cell<u8>]>) -> Rc<[Cell<u8>]> { x }\n"),
    ]);
    let files = project(&dir, "owned_slices");
    let lifted: Vec<String> = frontier_rows(&files, "lifted")
        .iter()
        .filter_map(|r| r["function"].as_str().map(str::to_string))
        .collect();
    for name in ["keep", "arc_keep", "len", "cloned"] {
        assert!(
            lifted.contains(&format!("owned_slices::{name}")),
            "owned slice did not lift: {name}: {lifted:?}"
        );
    }
    for name in ["counts", "cells"] {
        assert!(
            !lifted.contains(&format!("owned_slices::{name}")),
            "unmodeled owner operation lifted: {name}"
        );
    }
    let behavior = text(&files, "src/Behavior.lex.tex");
    assert!(
        behavior.contains("parameters: [x : (List Nat)], result: (List Nat)"),
        "{behavior}"
    );
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-15: default BitVec's logical sequence excludes capacity and dead bits.
/// Ported-from: f6dd5c58
/// (`locked_bit_vectors_retain_logical_bits_without_raw_storage_ue_37`); the
/// source's `lexlean verify` of the projection needs the pinned SDK and is
/// not run here.
#[test]
fn locked_bit_vectors_retain_logical_bits_without_raw_storage_sb_15() {
    let dir = scratch("locked-bit-vector", &[
        ("Cargo.toml", "[package]\nname = \"logical_bits\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\nbitvec = \"=1.0.1\"\n"),
        ("src/lib.rs", "use bitvec::prelude::BitVec;\npub fn keep(x: BitVec) -> BitVec { x }\npub fn len(x: &BitVec) -> usize { x.len() }\npub fn full(x: bitvec::vec::BitVec) -> bitvec::vec::BitVec { x }\npub fn capacity(x: &BitVec) -> usize { x.capacity() }\npub fn raw(x: &BitVec) -> &[usize] { x.as_raw_slice() }\npub fn bytes(x: BitVec<u8>) -> BitVec<u8> { x }\n"),
    ]);
    lock_fetched(&dir);
    let files = project(&dir, "logical_bits");
    let functions = |files: &BTreeMap<String, Vec<u8>>| -> Vec<String> {
        frontier_rows(files, "lifted")
            .iter()
            .filter_map(|r| r["function"].as_str().map(str::to_string))
            .collect()
    };
    let lifted = functions(&files);
    for name in ["keep", "len", "full"] {
        assert!(
            lifted.contains(&format!("logical_bits::{name}")),
            "bit vector did not lift: {name}: {lifted:?}"
        );
    }
    // Storage, capacity and a non-default storage parameter are no part of
    // the logical sequence.
    for name in ["capacity", "raw", "bytes"] {
        assert!(
            !lifted.contains(&format!("logical_bits::{name}")),
            "unmodeled storage operation lifted: {name}"
        );
    }
    let behavior = text(&files, "src/Behavior.lex.tex");
    assert!(
        behavior.contains("parameters: [x : (List Bool)], result: (List Bool)"),
        "{behavior}"
    );
    let lock = dir.join("Cargo.lock");
    let source = std::fs::read_to_string(&lock).expect("lock text");
    let checksum = "1bc2832c24239b0141d5674bb9174f9d68a8b5b3f2753311927c172ca46f7e9c";
    assert!(source.contains(checksum));
    std::fs::write(&lock, source.replace(checksum, &"0".repeat(64))).expect("wrong checksum");
    assert!(
        functions(&project(&dir, "logical_bits")).is_empty(),
        "another archive acquired the bit-vector model"
    );
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-20: native lowering reuses the lock-admitted carrier readings.
/// Ported-from: 3a18116f (`native_registry_carriers_require_locked_readings_ue_42`);
/// the source's `lexlean check` and `prove_bounded` steps need the pinned
/// SDK and are not run here.
/// SB-35: readonly owners share the source's content semantics, not identity semantics.
#[test]
fn native_readonly_owners_use_content_models_sb_35() {
    let dir=scratch("native-content-owners",&[("Cargo.toml","[package]\nname=\"content_owners\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),("src/lib.rs",r#"
use std::rc::Rc;
use std::sync::{Arc,Mutex};
pub struct Wide {pub value:u32}
pub fn arc_read(mut n:u8,value:&Arc<Wide>)->u32 {while n>0 {n-=1;} value.value}
pub fn rc_read(mut n:u8,value:&Rc<Wide>)->u32 {while n>0 {n-=1;} value.value}
pub fn arc_make(mut n:u8,value:u32)->Arc<Wide> {while n>0 {n-=1;} Arc::new(Wide {value})}
pub fn rc_make(mut n:u8,value:u32)->Rc<Wide> {while n>0 {n-=1;} Rc::new(Wide {value})}
pub fn arc_copy(mut n:u8,value:&Arc<Wide>)->Arc<Wide> {while n>0 {n-=1;} value.clone()}
pub fn rc_copy(mut n:u8,value:&Rc<Wide>)->Rc<Wide> {while n>0 {n-=1;} value.clone()}
pub fn count(mut n:u8,value:&Arc<Wide>)->usize {while n>0 {n-=1;} Arc::strong_count(value)}
pub fn identity(mut n:u8,left:&Arc<Wide>,right:&Arc<Wide>)->bool {while n>0 {n-=1;} Arc::ptr_eq(left,right)}
pub fn cell(mut n:u8,value:&Arc<Mutex<u32>>)->u32 {while n>0 {n-=1;} *value.lock().unwrap()}
#[test] fn reference() {for value in [0,1,127,u32::MAX] {let a=arc_make(2,value);let r=rc_make(2,value);assert_eq!(arc_read(2,&arc_copy(2,&a)),value);assert_eq!(rc_read(2,&rc_copy(2,&r)),value);assert!(identity(2,&a,&a));assert_eq!(count(2,&a),1);}}
"#)]);
    let reference = std::process::Command::new("cargo")
        .args(["test", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("Rust owner vectors");
    assert!(
        reference.status.success(),
        "{}",
        String::from_utf8_lossy(&reference.stderr)
    );
    let dumps = dumped(&dir, "native-content-owners");
    let mut opts = options("content_owners");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &opts).expect("owner candidates");
    for owner in ["arc", "rc"] {
        for mode in ["read", "make", "copy"] {
            let function = format!("content_owners::{owner}_{mode}");
            assert!(
                text(&proposed, uorust::mir::CANDIDATES).contains(&format!("{function}\"")),
                "{function}: {:?}",
                residue_detail(&proposed, &function)
            );
        }
    }
    for function in ["count", "identity", "cell"] {
        assert!(residue_detail(&proposed, &format!("content_owners::{function}")).is_some());
    }
    // The SDK proof campaign and closed vectors of the source test need the
    // pinned SDK, which this environment does not provide.
    std::fs::remove_dir_all(dir).unwrap();
}

/// SB-23: transport does not inspect a hash builder or invent iteration order.
/// Ported-from: fb742484 (`native_hash_collections_reuse_unordered_carriers_ue_45`);
/// the source's `prove_bounded` campaign needs the pinned SDK and is not run here.
#[test]
fn native_hash_collections_reuse_unordered_carriers_sb_23() {
    let dir = scratch("native-hash-carriers", &[
        ("Cargo.toml", "[package]\nname = \"hash_carriers\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n"),
        ("src/lib.rs", "use std::collections::{HashMap, HashSet};\npub struct Seed { pub state: u64 }\npub fn map(mut n: u8, x: HashMap<u8, u16>) -> HashMap<u8, u16> { while n > 0 { n -= 1; } x }\npub fn set(mut n: u8, x: HashSet<u8>) -> HashSet<u8> { while n > 0 { n -= 1; } x }\npub fn custom_map(mut n: u8, x: HashMap<u8, u16, Seed>) -> HashMap<u8, u16, Seed> { while n > 0 { n -= 1; } x }\npub fn custom_set(mut n: u8, x: HashSet<u8, Seed>) -> HashSet<u8, Seed> { while n > 0 { n -= 1; } x }\npub fn inspect(mut n: u8, x: HashMap<u8, u16, Seed>) -> u64 { while n > 0 { n -= 1; } x.hasher().state }\npub fn ordered(mut n: u8, x: HashSet<u8>) -> Vec<u8> { while n > 0 { n -= 1; } x.into_iter().collect() }\npub fn unread(mut n: u8, x: HashMap<u8, std::sync::Mutex<u8>, Seed>) -> HashMap<u8, std::sync::Mutex<u8>, Seed> { while n > 0 { n -= 1; } x }\npub mod shadow { pub struct HashSet { pub flag: bool } pub fn transport(mut n: u8, x: HashSet) -> HashSet { while n > 0 { n -= 1; } x } }\n"),
    ]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock source");
    assert!(lock.status.success());
    let dumps = dumped(&dir, "native-hash-carriers");
    let mut opts = options("hash_carriers");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).expect("collection projection");
    let listing = text(&files, uorust::mir::CANDIDATES);
    for name in [
        "map",
        "set",
        "custom_map",
        "custom_set",
        "shadow::transport",
    ] {
        assert!(
            listing.contains(&format!("hash_carriers::{name}\"")),
            "missing native collection {name}: {:?}",
            residue_detail(&files, &format!("hash_carriers::{name}"))
        );
    }
    for name in ["inspect", "ordered", "unread"] {
        assert!(
            !listing.contains(&format!("hash_carriers::{name}\"")),
            "unmodeled observation was admitted: {name}"
        );
    }
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-38: lookup is independent of a hash map's unmodeled iteration order.
#[test]
fn native_hash_map_reads_reuse_logical_lookup_models_sb_38() {
    let dir=scratch("hash-map-reads",&[("Cargo.toml","[package]\nname=\"hash_reads\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),("src/lib.rs",r#"
use std::collections::HashMap;
use std::hash::{Hash,Hasher,BuildHasher};
#[derive(Clone,Eq,PartialEq,Ord,PartialOrd,Hash)] pub struct Key {pub id:u32}
pub fn source_less(a:&Key,b:&Key)->bool {a<b}
#[derive(Eq)] pub struct Parity(pub u8);
impl PartialEq for Parity {fn eq(&self,other:&Self)->bool {self.0%2==other.0%2}}
impl Hash for Parity {fn hash<H:Hasher>(&self,state:&mut H){(self.0%2).hash(state)}}
pub fn get_num<'a>(mut n:u8,map:&'a HashMap<u32,u8>,key:&u32)->Option<&'a u8> {while n>0 {n-=1;} map.get(key)}
pub fn has_num(mut n:u8,map:&HashMap<u32,u8>,key:&u32)->bool {while n>0 {n-=1;} map.contains_key(key)}
pub fn get_text<'a>(mut n:u8,map:&'a HashMap<String,u8>,key:&str)->Option<&'a u8> {while n>0 {n-=1;} map.get(key)}
pub fn has_text(mut n:u8,map:&HashMap<String,u8>,key:&str)->bool {while n>0 {n-=1;} map.contains_key(key)}
pub fn get_key<'a>(mut n:u8,map:&'a HashMap<Key,u8>,key:&Key)->Option<&'a u8> {while n>0 {n-=1;} map.get(key)}
pub fn has_key(mut n:u8,map:&HashMap<Key,u8>,key:&Key)->bool {while n>0 {n-=1;} map.contains_key(key)}
pub fn sizes(mut n:u8,map:&HashMap<u32,u8>)->bool {while n>0 {n-=1;} map.is_empty()==(map.len()==0)}
pub fn custom<'a>(mut n:u8,map:&'a HashMap<Parity,u8>,key:&Parity)->Option<&'a u8> {while n>0 {n-=1;} map.get(key)}
pub fn observe(mut n:u8,map:&HashMap<u32,u8>)->u64 {while n>0 {n-=1;} map.hasher().build_hasher().finish()}
pub fn iteration(mut n:u8,map:&HashMap<u32,u8>)->Option<&u32> {while n>0 {n-=1;} map.keys().next()}
#[test] fn reference(){for pairs in [[(3,7),(1,4)],[(1,4),(3,7)]] {let map=HashMap::from(pairs);assert_eq!(get_num(2,&map,&3),Some(&7));assert_eq!(get_num(2,&map,&2),None);assert!(has_num(2,&map,&3));assert!(!has_num(2,&map,&2));assert!(sizes(2,&map));let named=map.iter().map(|(k,v)|(Key{id:*k},*v)).collect();assert_eq!(get_key(2,&named,&Key{id:3}),Some(&7));assert!(!has_key(2,&named,&Key{id:2}));} let text=HashMap::from([("z".to_string(),7),("a".to_string(),4)]);assert_eq!(get_text(2,&text,"z"),Some(&7));assert!(!has_text(2,&text,"missing"));assert!(sizes(2,&HashMap::new()));}
"#)]);
    let rust = std::process::Command::new("cargo")
        .args(["test", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("Rust lookup vectors");
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let dumps = dumped(&dir, "hash-map-reads");
    let mut opts = options("hash_reads");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &opts).expect("lookup candidates");
    let functions = [
        "get_num", "has_num", "get_text", "has_text", "get_key", "has_key", "sizes",
    ];
    for f in functions {
        let path = format!("hash_reads::{f}");
        assert!(
            text(&proposed, uorust::mir::CANDIDATES).contains(&format!("{path}\"")),
            "{path}: {:?}",
            residue_detail(&proposed, &path)
        );
    }
    for f in ["custom", "observe", "iteration"] {
        assert!(
            residue_detail(&proposed, &format!("hash_reads::{f}")).is_some(),
            "{f}"
        );
    }
    // The SDK proof campaign and closed vectors of the source test need the
    // pinned SDK, which this environment does not provide.
    std::fs::remove_dir_all(dir).unwrap();
}

/// SB-39: function values reuse admitted signatures and standard content borrows.
/// Ported-from: 9db161fd (`native_function_items_reuse_admitted_readings_ue_61`);
/// the source's SDK campaign and `lexlean verify` of its vectors need the
/// pinned SDK and are not run here.
#[test]
fn native_function_items_reuse_admitted_readings_sb_39() {
    let dir=scratch("function-items",&[("Cargo.toml","[package]\nname=\"function_items\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),("src/lib.rs",r#"
use std::sync::Arc;
use std::rc::Rc;
use std::borrow::Borrow;
use std::ops::Deref;
pub fn flip(x:bool)->bool {!x}
pub fn flip_option(mut n:u8,x:Option<bool>)->Option<bool> {while n>0 {n-=1;} x.map(flip)}
pub fn arc_ref(mut n:u8,x:Option<&Arc<u32>>)->Option<&u32> {while n>0 {n-=1;} x.map(Arc::as_ref)}
pub fn rc_ref(mut n:u8,x:Option<&Rc<u32>>)->Option<&u32> {while n>0 {n-=1;} x.map(Rc::as_ref)}
pub fn arc_borrow(mut n:u8,x:Option<&Arc<u32>>)->Option<&u32> {while n>0 {n-=1;} x.map(<Arc<u32> as Borrow<u32>>::borrow)}
pub fn rc_deref(mut n:u8,x:Option<&Rc<u32>>)->Option<&u32> {while n>0 {n-=1;} x.map(<Rc<u32> as Deref>::deref)}
pub struct Custom(u32);
impl AsRef<u32> for Custom {fn as_ref(&self)->&u32 {&self.0}}
pub fn custom(mut n:u8,x:Option<&Custom>)->Option<&u32> {while n>0 {n-=1;} x.map(Custom::as_ref)}
pub fn change(x:&mut u32)->u32 {*x=2;*x}
pub fn mutable(mut n:u8,x:Option<&mut u32>)->Option<u32> {while n>0 {n-=1;} x.map(change)}
#[test] fn reference(){let arc=Arc::new(7);let rc=Rc::new(7);assert_eq!(arc_ref(2,Some(&arc)),Some(&7));assert_eq!(rc_ref(2,Some(&rc)),Some(&7));assert_eq!(arc_borrow(2,Some(&arc)),Some(&7));assert_eq!(rc_deref(2,Some(&rc)),Some(&7));assert_eq!(flip_option(2,Some(true)),Some(false));assert_eq!(arc_ref(2,None),None);assert_eq!(flip_option(2,None),None);}
"#)]);
    let rust = std::process::Command::new("cargo")
        .args(["test", "--offline"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let dumps = dumped(&dir, "function-items");
    let mut opts = options("function_items");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &opts).unwrap();
    let functions = ["flip_option", "arc_ref", "rc_ref", "arc_borrow", "rc_deref"];
    for f in functions {
        let path = format!("function_items::{f}");
        assert!(
            text(&proposed, uorust::mir::CANDIDATES).contains(&format!("{path}\"")),
            "{path}: {:?}",
            residue_detail(&proposed, &path)
        );
    }
    for f in ["custom", "mutable"] {
        assert!(
            residue_detail(&proposed, &format!("function_items::{f}")).is_some(),
            "{f}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// SB-42: callable values come from compiler bodies, with no operation recipes.
/// Ported-from: 28cccc44 (`immutable_compiler_closures_share_model_callables_ue_64`);
/// the source's SDK campaign (the overflow callback refused) and `lexlean
/// verify` of the Rust vectors need the pinned SDK and are not run here.
#[test]
fn immutable_compiler_closures_share_model_callables_sb_42() {
    let dir=scratch("compiler-model-callables",&[("Cargo.toml","[package]\nname=\"model_callables\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),("src/lib.rs",r#"
pub fn flip(x:bool)->bool {!x}
pub fn predicate(mut n:u8,x:Option<bool>,expected:bool)->bool {while n>0 {n-=1;} x.is_some_and(|v|v==expected)}
pub fn mapped(mut n:u8,x:Option<bool>,negate:bool)->Option<bool> {while n>0 {n-=1;} x.map(|v|if negate {!v} else {v})}
pub fn lazy(mut n:u8,x:Option<bool>,fallback:bool)->bool {while n>0 {n-=1;} x.unwrap_or_else(||fallback)}
pub fn item(mut n:u8,x:Option<bool>)->bool {while n>0 {n-=1;} x.is_some_and(flip)}
pub fn mutable(mut n:u8,x:Option<bool>,state:&mut bool)->Option<bool> {while n>0 {n-=1;} x.map(|v|{*state=v;v})}
pub fn overflow(mut n:u8,x:Option<u8>)->Option<u8> {while n>0 {n-=1;} x.map(|v|v+1)}
"#)]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock source");
    assert!(lock.status.success());
    let dumps = dumped(&dir, "compiler-model-callables");
    let mut opts = options("model_callables");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &opts).unwrap();
    for f in ["predicate", "mapped", "lazy", "item"] {
        let path = format!("model_callables::{f}");
        assert!(
            text(&proposed, uorust::mir::CANDIDATES).contains(&format!("{path}\"")),
            "{path}: {:?}",
            residue_detail(&proposed, &path)
        );
    }
    assert!(residue_detail(&proposed, "model_callables::mutable").is_some());
    std::fs::remove_dir_all(dir).unwrap();
}

/// SB-42: one model bridge, exercised across unrelated standard receiver types.
/// Ported-from: 87f18c4b (`native_calls_import_source_semantic_models_ue_64`);
/// the source's SDK decision is checked through `uorust::mir::prove`; its
/// `lexlean verify` of the Rust vectors is not run here.
#[test]
fn native_calls_import_source_semantic_models_sb_42() {
    let dir=scratch("source-model-import",&[("Cargo.toml","[package]\nname=\"source_models\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),("src/lib.rs",r#"
pub fn fallback(mut n:u8,x:Option<u8>)->u8 {while n>0 {n-=1;} x.unwrap_or_default()}
pub fn error(mut n:u8,x:Result<bool,u8>)->Option<u8> {while n>0 {n-=1;} x.err()}
pub fn conditional(mut n:u8,x:bool,y:u8)->Option<u8> {while n>0 {n-=1;} x.then_some(y)}
pub fn ascii(mut n:u8,x:&str)->String {while n>0 {n-=1;} x.to_ascii_lowercase()}
pub fn panic_default(mut n:u8,x:Option<u8>)->u8 {while n>0 {n-=1;} x.unwrap()}
pub fn unicode(mut n:u8,x:&str)->String {while n>0 {n-=1;} x.to_lowercase()}
"#)]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock source");
    assert!(lock.status.success());
    let dumps = dumped(&dir, "source-model-import");
    let mut opts = options("source_models");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &opts).unwrap();
    for f in ["fallback", "error", "conditional", "ascii"] {
        let path = format!("source_models::{f}");
        assert!(
            text(&proposed, uorust::mir::CANDIDATES).contains(&format!("{path}\"")),
            "{path}: {:?}",
            residue_detail(&proposed, &path)
        );
    }
    // `unwrap` and `to_lowercase` are imported through the compiler library
    // (SB-84) and so put on trial; the pinned SDK refuses each, since its
    // panic is reachable, and proves the four total bridges.
    let cache = dir.join("verdicts.toml");
    uorust::mir::prove(
        &dir,
        &options("source_models"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    let decided = verdicts(&cache);
    let status = |f: &str| {
        decided
            .rows
            .values()
            .find(|v| v.function == format!("source_models::{f}"))
            .map(|v| v.status.clone())
    };
    for f in ["fallback", "error", "conditional", "ascii"] {
        assert_eq!(
            status(f),
            Some(uorust::mir::verdict::Decision::Proved),
            "{f}"
        );
    }
    for f in ["panic_default", "unicode"] {
        assert!(
            matches!(status(f), Some(uorust::mir::verdict::Decision::Refused(_))),
            "{f} was admitted: {:?}",
            status(f)
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn native_numeric_observations_follow_locked_values_sb_27() {
    let dir = scratch("native-numeric-observations", &[
        ("Cargo.toml", "[package]\nname = \"numeric_observations\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n[dependencies]\nnum-bigint = \"=0.4.8\"\nnum-rational = \"=0.4.2\"\nnum-traits = \"=0.2.19\"\n"),
        ("src/lib.rs", r#"
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Zero, One, Signed};
pub fn iz(mut n:u8,x:&BigInt)->bool { while n>0 {n-=1;} x.is_zero() }
pub fn io(mut n:u8,x:&BigInt)->bool { while n>0 {n-=1;} x.is_one() }
pub fn ip(mut n:u8,x:&BigInt)->bool { while n>0 {n-=1;} x.is_positive() }
pub fn ine(mut n:u8,x:&BigInt)->bool { while n>0 {n-=1;} x.is_negative() }
pub fn ia(mut n:u8,x:&BigInt)->BigInt { while n>0 {n-=1;} x.abs() }
pub fn isig(mut n:u8,x:&BigInt)->BigInt { while n>0 {n-=1;} x.signum() }
pub fn rz(mut n:u8,x:&BigRational)->bool { while n>0 {n-=1;} x.is_zero() }
pub fn ro(mut n:u8,x:&BigRational)->bool { while n>0 {n-=1;} x.is_one() }
pub fn rp(mut n:u8,x:&BigRational)->bool { while n>0 {n-=1;} x.is_positive() }
pub fn rn(mut n:u8,x:&BigRational)->bool { while n>0 {n-=1;} x.is_negative() }
pub fn ra(mut n:u8,x:&BigRational)->BigRational { while n>0 {n-=1;} x.abs() }
pub fn ri(mut n:u8,x:&BigRational)->bool { while n>0 {n-=1;} x.is_integer() }
pub fn numer(mut n:u8,x:&BigRational)->&BigInt { while n>0 {n-=1;} x.numer() }
pub fn denom(mut n:u8,x:&BigRational)->&BigInt { while n>0 {n-=1;} x.denom() }
pub fn izero(mut n:u8)->BigInt { while n>0 {n-=1;} BigInt::zero() }
pub fn ione(mut n:u8)->BigInt { while n>0 {n-=1;} BigInt::one() }
pub fn rzero(mut n:u8)->BigRational { while n>0 {n-=1;} BigRational::zero() }
pub fn rone(mut n:u8)->BigRational { while n>0 {n-=1;} BigRational::one() }
pub fn unsupported(mut n:u8,x:&BigInt)->u64 { while n>0 {n-=1;} x.bits() }
#[test] fn reference_raw_ratios() {
    let raw=BigRational::new_raw(BigInt::zero(),BigInt::zero()); assert!(raw.is_zero() && raw.is_one());
    let q=BigRational::new_raw(BigInt::from(2),BigInt::from(-2)); assert!(q.is_negative());
    assert_eq!((q.abs().numer().clone(),q.abs().denom().clone()),(BigInt::from(-2),BigInt::from(-2)));
}
"#),
    ]);
    let reference = std::process::Command::new("cargo")
        .args(["test", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("locked Rust numeric vectors");
    assert!(
        reference.status.success(),
        "{}",
        String::from_utf8_lossy(&reference.stderr)
    );
    let dumps = dumped(&dir, "native-numeric-observations");
    let mut opts = options("numeric_observations");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).expect("numeric observations");
    let listing = text(&files, uorust::mir::CANDIDATES);
    let names = [
        "iz", "io", "ip", "ine", "ia", "isig", "rz", "ro", "rp", "rn", "ra", "ri", "numer",
        "denom", "izero", "ione", "rzero", "rone",
    ];
    for name in names {
        assert!(
            listing.contains(&format!("numeric_observations::{name}\"")),
            "missing numeric observation {name}: {listing}\n{}",
            text(&files, "frontier.toml")
        );
    }
    assert!(!listing.contains("numeric_observations::unsupported\""));
    let lock_path = dir.join("Cargo.lock");
    let original = std::fs::read_to_string(&lock_path).expect("actual lock");
    let checksum = "c89e69e7e0f03bea5ef08013795c25018e101932225a656383bd384495ecc367";
    assert!(original.contains(checksum));
    std::fs::write(&lock_path, original.replace(checksum, &"0".repeat(64)))
        .expect("wrong checksum");
    // The dump's catalogue binds the sources, the lock included (SB-63), so
    // a changed lock refuses the whole projection. This crate has no
    // compiler-generated impl bodies (its catalogue is empty): set it aside
    // so the checksum reading, not the stale catalogue, decides.
    let catalogue = dumps.join("compiler-definitions.toml");
    let held = dumps.join("held.toml");
    assert!(uorust::project_workspace(&dir, &opts).is_err());
    assert!(std::fs::read_to_string(&catalogue)
        .expect("catalogue")
        .contains("definition = []"));
    std::fs::rename(&catalogue, &held).expect("set the empty catalogue aside");
    let wrong = uorust::project_workspace(&dir, &opts).expect("refused observations");
    std::fs::rename(&held, &catalogue).expect("restore the catalogue");
    assert!(
        !text(&wrong, uorust::mir::CANDIDATES).contains("numeric_observations::iz\""),
        "wrong checksum admitted a native BigInt observation"
    );
    // The SDK proof campaign and closed vectors of the source test need the
    // pinned SDK, which this environment does not provide.
    std::fs::remove_dir_all(dir).expect("cleanup");
}

#[test]
fn native_registry_carriers_require_locked_readings_sb_20() {
    let dir = scratch("native-registry-carriers", &[
        ("Cargo.toml", "[package]\nname = \"native_carriers\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n[dependencies]\nnum-bigint = \"=0.4.8\"\nnum-rational = \"=0.4.2\"\nserde_json = \"=1.0.114\"\nbitvec = \"=1.0.1\"\n"),
        ("src/lib.rs", "use num_bigint::BigInt;\nuse num_rational::BigRational;\nuse serde_json::{Value, Number};\nuse bitvec::vec::BitVec;\npub fn big(x: BigInt) -> BigInt { let mut n = 1u8; while n > 0 { n -= 1; } x }\npub fn ratio(x: BigRational) -> BigRational { let mut n = 1u8; while n > 0 { n -= 1; } x }\npub fn json(x: Value) -> Value { let mut n = 1u8; while n > 0 { n -= 1; } x }\npub fn number(x: Number) -> Number { let mut n = 1u8; while n > 0 { n -= 1; } x }\npub fn bits(x: BitVec) -> BitVec { let mut n = 1u8; while n > 0 { n -= 1; } x }\npub fn equal(a: Value, b: Value) -> bool { let mut n = 1u8; while n > 0 { n -= 1; } a == b }\n"),
    ]);
    lock_fetched(&dir);
    let dumps = dumped(&dir, "native-registry-carriers");
    let mut opts = options("native_carriers");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).expect("native carriers");
    let listing = text(&files, uorust::mir::CANDIDATES);
    for name in ["big", "ratio", "json", "number", "bits"] {
        assert!(
            listing.contains(&format!("native_carriers::{name}\"")),
            "missing native carrier {name}: {listing}\n{}",
            text(&files, "frontier.toml")
        );
    }
    assert!(
        !listing.contains("native_carriers::equal\""),
        "unmodeled JSON equality was admitted"
    );
    let lock_path = dir.join("Cargo.lock");
    let original = std::fs::read_to_string(&lock_path).expect("actual lock");
    let checksum = "c89e69e7e0f03bea5ef08013795c25018e101932225a656383bd384495ecc367";
    assert!(original.contains(checksum));
    std::fs::write(&lock_path, original.replace(checksum, &"0".repeat(64)))
        .expect("wrong checksum");
    // The dump's catalogue binds the sources, the lock included (SB-63), so
    // a changed lock refuses the whole projection. This crate has no
    // compiler-generated impl bodies (its catalogue is empty): set it aside
    // so the checksum reading, not the stale catalogue, decides.
    let catalogue = dumps.join("compiler-definitions.toml");
    let held = dumps.join("held.toml");
    assert!(uorust::project_workspace(&dir, &opts).is_err());
    assert!(std::fs::read_to_string(&catalogue)
        .expect("catalogue")
        .contains("definition = []"));
    std::fs::rename(&catalogue, &held).expect("set the empty catalogue aside");
    let wrong = uorust::project_workspace(&dir, &opts).expect("refused carrier projection");
    std::fs::rename(&held, &catalogue).expect("restore the catalogue");
    assert!(
        !text(&wrong, uorust::mir::CANDIDATES).contains("native_carriers::big\""),
        "wrong checksum admitted native BigInt"
    );
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-19 (source UE-41): source integer fields cannot silently become native
/// bit patterns: they are read through the admitted codec (SB-53); a
/// compatible tuple is still translated.
#[test]
fn native_aggregates_check_field_representations_sb_19() {
    let dir = scratch("aggregate-representations", &[
        ("Cargo.toml", "[package]\nname = \"aggregate_representations\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n"),
        ("src/lib.rs", "pub struct Signed { pub x: i32 }\npub enum Payload { Number(i32), Empty }\npub fn variant(n: i32) -> Payload { let mut count = 1u8; while count > 0 { count -= 1; } Payload::Number(n) }\npub fn array(s: Signed) -> [i32; 2] { let mut n = 1u8; while n > 0 { n -= 1; } [s.x, s.x] }\npub fn optional(s: Signed) -> Option<i32> { let mut n = 1u8; while n > 0 { n -= 1; } Some(s.x) }\npub fn unpack(s: Signed) -> (i32, u8, u8) { let mut n = 1u8; while n > 0 { n -= 1; } (s.x, n, 0) }\npub fn pack(n: i32) -> Signed { let mut count = 1u8; while count > 0 { count -= 1; } Signed { x: n } }\npub fn good(mut n: u8) -> (u8, u8, u8) { while n > 0 { n -= 1; } (n, 1, 2) }\n"),
    ]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock source fixture");
    assert!(
        lock.status.success(),
        "{}",
        String::from_utf8_lossy(&lock.stderr)
    );
    let dumps = dumped(&dir, "aggregate-representations");
    let mut opts = options("aggregate_representations");
    opts.mir = Some(mir_options(
        dumps,
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).expect("native aggregate projection");
    let listing = text(&files, uorust::mir::CANDIDATES);
    // A source signed field is read through its admitted codec (SB-34,
    // SB-53, SB-54), never as a raw native bit pattern.
    for name in ["unpack", "array", "optional", "pack", "variant"] {
        assert!(
            listing.contains(&format!("aggregate_representations::{name}\"")),
            "source signed read did not use its admitted codec: {name}: {:?}",
            residue_detail(&files, &format!("aggregate_representations::{name}"))
        );
    }
    assert!(
        listing.contains("aggregate_representations::good"),
        "{listing}"
    );
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-33 (source UE-55): compiler temporaries preserve matched enum values
/// across reference copies and tuple-pattern aliases.
#[test]
fn native_tuple_reference_matches_preserve_value_identity_sb_33() {
    let dir=scratch("native-match-aliases",&[("Cargo.toml","[package]\nname=\"match_aliases\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),("src/lib.rs",r#"
#[derive(Clone, Copy)] pub enum Choice { A(bool), B }
pub fn paired(mut n:u8,left:&Choice,right:&Choice)->bool {while n>0 {n-=1;} match(left,right) {(Choice::A(a),Choice::A(b))=>*a==*b,_=>false}}
pub fn optional(mut n:u8,gate:bool,value:&Option<bool>)->bool {while n>0 {n-=1;} match(gate,value) {(true,Some(flag))=>*flag,_=>false}}
pub fn updated(mut n:u8,mut value:Choice)->bool {while n>0 {n-=1;} let before=match &value {Choice::A(flag)=>*flag,Choice::B=>false};value=Choice::A(!before);match(&value,&Choice::B) {(Choice::A(flag),_)=>*flag,_=>false}}
"#)]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock");
    assert!(lock.status.success());
    let mut trial = options("match_aliases");
    trial.mir = Some(mir_options(
        dumped(&dir, "native-match-aliases"),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &trial).expect("compiler-derived candidates");
    for function in ["paired", "optional", "updated"] {
        assert!(
            text(&proposed, uorust::mir::CANDIDATES)
                .contains(&format!("match_aliases::{function}\"")),
            "{function}: {:?}",
            residue_detail(&proposed, &format!("match_aliases::{function}"))
        );
    }
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-63 (source UE-85 of PR #11, Alexander Flom, 6239ba7b, b42472da):
/// compiler-generated dependencies (derived impls, whose methods have no
/// source definition) are catalogued by their compiler-qualified identities
/// bound to the exact dump bytes, and a caller imports the actual closed
/// body through the ordinary lowering under a content-bound name. The
/// source test's SDK verification (lexlean) is not reproducible here; the
/// translation is checked as the trial lists it.
#[test]
fn generated_dependencies_import_compiler_bodies_sb_63() {
    let dir = scratch("compiler-dependencies", &[
        ("Cargo.toml", "[package]\nname=\"compiler_dependencies\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("Cargo.lock", "version = 4\n\n[[package]]\nname = \"compiler_dependencies\"\nversion = \"0.1.0\"\n"),
        ("src/lib.rs", r#"
#[derive(Clone,PartialEq)] pub struct Value {pub flag:bool}
pub mod nested {#[derive(Clone,PartialEq)] pub struct Value {pub flag:bool}}
pub fn copied(mut n:u8,x:&Value)->bool {while n>0 {n-=1;} x.clone().flag}
pub fn nested_copy(mut n:u8,x:&nested::Value)->bool {while n>0 {n-=1;} x.clone().flag}
pub fn equal(mut n:u8,x:&Value,y:&Value)->bool {while n>0 {n-=1;} <Value as PartialEq>::eq(x,y)}
"#),
    ]);
    let dumps = dumped(&dir, "compiler-dependencies");
    let catalogue = std::fs::read_to_string(dumps.join("compiler-definitions.toml"))
        .expect("the pinned compiler writes the catalogue");
    for identity in [
        "<Value as std::clone::Clone>::clone",
        "<nested::Value as std::clone::Clone>::clone",
        "<Value as std::cmp::PartialEq>::eq",
    ] {
        assert!(catalogue.contains(identity), "{identity}: {catalogue}");
    }
    let mut opts = options("compiler_dependencies");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &opts).unwrap();
    let candidates = text(&proposed, uorust::mir::CANDIDATES);
    for function in ["copied", "nested_copy", "equal"] {
        let path = format!("compiler_dependencies::{function}");
        assert!(
            candidates.contains(&format!("{path}\"")),
            "{path}: {:?}",
            residue_detail(&proposed, &path)
        );
    }
    let behavior = text(&proposed, "src/Behavior.lex.tex");
    assert!(behavior.contains("compilerBody"), "{behavior}");
    // Without the catalogue no compiler body is imported.
    let held = dumps.join("compiler-definitions.toml");
    std::fs::rename(&held, dumps.join("held.toml")).unwrap();
    let bare = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(!text(&bare, "src/Behavior.lex.tex").contains("compilerBody"));
    // A catalogue bound to other bytes is refused, not read.
    let tampered = catalogue.replacen("body_sha256 = \"", "body_sha256 = \"0", 1);
    assert_ne!(tampered, catalogue);
    std::fs::write(&held, tampered).unwrap();
    assert!(uorust::project_workspace(&dir, &opts).is_err());
    std::fs::rename(dumps.join("held.toml"), &held).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

/// SB-41 (source UE-63): region composition is derived from compiler edges:
/// nested loops, distinct exits and early returns are translated through
/// explicit exit states, and a nested region holding a borrow is not.
#[test]
fn compiler_regions_compose_nested_continuations_sb_41() {
    let dir=scratch("compiler-regions",&[("Cargo.toml","[package]\nname=\"compiler_regions\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),("src/lib.rs",r#"
pub fn nested(mut n:u8,m:u8,mut v:bool)->bool {while n>0 {n-=1;let mut j=m;while j>0 {j-=1;v=!v;}}v}
pub fn triple(mut n:u8,m:u8,mut v:bool)->bool {while n>0 {n-=1;let mut j=m;while j>0 {j-=1;let mut k=m;while k>0 {k-=1;v=!v;}}}v}
pub fn early(mut n:u8,m:u8,mut v:bool)->bool {while n>0 {n-=1;let mut j=m;while j>0 {j-=1;if j==2 && v {return false;}v=!v;}}v}
pub fn exits(mut n:u8,m:u8,mut v:bool)->bool {'outer:while n>0 {n-=1;let mut j=m;while j>0 {j-=1;if j==1 {continue 'outer;}if j==2 {break;}v=!v;}}v}
pub fn borrowed(mut n:u8,m:u8,value:&mut bool)->bool {while n>0 {n-=1;let reference=&mut *value;let mut j=m;while j>0 {j-=1;*reference=!*reference;}}*value}
"#)]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock");
    assert!(lock.status.success());
    let mut opts = options("compiler_regions");
    opts.mir = Some(mir_options(
        dumped(&dir, "compiler-regions"),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &opts).expect("region candidates");
    let listing = text(&proposed, uorust::mir::CANDIDATES);
    for f in ["nested", "triple", "early", "exits"] {
        let path = format!("compiler_regions::{f}");
        assert!(
            listing.contains(&format!("{path}\"")),
            "{path}: {:?}",
            residue_detail(&proposed, &path)
        );
    }
    // With the dump's runtime pairs, `borrowed` is retried from its paired
    // body, which holds no reborrow (SC-05); its primary body stays refused.
    let primary = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("compiler-regions-primary");
    selected_dumps(
        &dumped(&dir, "compiler-regions"),
        "lib-compiler_regions",
        &primary,
        |_| true,
    );
    let mut unpaired_opts = options("compiler_regions");
    unpaired_opts.mir = Some(mir_options(
        primary.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let unpaired = uorust::project_workspace(&dir, &unpaired_opts).expect("primary-only regions");
    assert!(
        !text(&unpaired, uorust::mir::CANDIDATES).contains("compiler_regions::borrowed\""),
        "borrow state must not be snapshotted"
    );
    let _ = std::fs::remove_dir_all(primary);
    let behavior = text(&proposed, "src/Behavior.lex.tex");
    assert!(
        behavior.contains(".Exit") && behavior.contains(".Return"),
        "no explicit exit-state packet"
    );
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-55: a native caller of a parameterless lifted source definition
/// applies it, never emits its name as a bare local. Ported from 255375d0;
/// the source test's SDK steps (prove_bounded, lexlean verify) are not
/// run here, so this checks the emitted application text only.
#[test]
fn native_calls_apply_parameterless_source_models_sb_55() {
    let code="pub struct Flag{pub value:bool}\npub fn zero()->bool{true}\npub fn seven()->u8{7}\npub fn read(mut n:u8)->bool{while n>0{n-=1;}zero()}\npub fn number(mut n:u8)->u8{while n>0{n-=1;}seven()}\npub fn make(mut n:u8)->Flag{while n>0{n-=1;}Flag{value:zero()}}\npub fn update(mut n:u8,x:&mut Flag)->bool{while n>0{n-=1;}x.value=zero();x.value}\n";
    let dir=scratch("parameterless-applications",&[("Cargo.toml","[package]\nname=\"applications\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),("src/lib.rs",code)]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock source");
    assert!(lock.status.success());
    let dumps = dumped(&dir, "parameterless-applications");
    let mut opts = options("applications");
    opts.mir = Some(mir_options(
        dumps,
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let listing = text(&files, uorust::mir::CANDIDATES);
    for f in ["read", "number", "make", "update"] {
        let path = format!("applications::{f}");
        assert!(
            listing.contains(&format!("function = \"{path}\"\n")),
            "{path}: {:?}",
            residue_detail(&files, &path)
        );
    }
    let behavior = text(&files, "src/Behavior.lex.tex");
    for callee in ["zero", "seven"] {
        assert!(
            behavior.contains(&format!("({callee})")),
            "{callee} is not applied:\n{behavior}"
        );
        assert!(
            !behavior.contains(&format!(" {callee} "))
                && !behavior.contains(&format!(" {callee})")),
            "{callee} is read as a value:\n{behavior}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// SB-59: the source model importer serves associated (constructor-form)
/// compiler calls as well as receiver calls. Ported from 5bdf5a10; the
/// source extends the UE-64 test, here a separate test keeps SB-42's
/// registered expectations unchanged. SDK vectors are not run here.
#[test]
fn native_calls_import_associated_source_models_sb_59() {
    let dir=scratch("associated-source-models",&[("Cargo.toml","[package]\nname=\"associated_models\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),("src/lib.rs",r#"
pub fn capacity(mut n:u8,x:usize)->Vec<u8> {while n>0 {n-=1;} Vec::with_capacity(x)}
pub fn empty_map(mut n:u8)->std::collections::BTreeMap<u8,u8> {while n>0 {n-=1;} std::collections::BTreeMap::new()}
pub fn empty_text(mut n:u8)->String {while n>0 {n-=1;} String::new()}
"#)]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock source");
    assert!(lock.status.success());
    let dumps = dumped(&dir, "associated-source-models");
    let mut opts = options("associated_models");
    opts.mir = Some(mir_options(
        dumps,
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &opts).unwrap();
    for f in ["capacity", "empty_map", "empty_text"] {
        let path = format!("associated_models::{f}");
        assert!(
            text(&proposed, uorust::mir::CANDIDATES).contains(&format!("{path}\"")),
            "{path}: {:?}",
            residue_detail(&proposed, &path)
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// SC-04 (source UE-123 of PR #11, Alexander Flom, 4020837c): a caller
/// imports a closed free function of a literal `#[path]` module (outside
/// the source register) through its exact compiler body, each module's
/// same-named function bound in the module that defines it; a changed
/// module refuses the catalogue of other source bytes. The source test's
/// SDK verification (lexlean) is not reproducible here; the translation is
/// checked as the trial lists it.
#[test]
fn path_module_dependencies_sc_04() {
    let dir = scratch("path-module-dependencies", &[
        ("Cargo.toml","[package]\nname=\"module_bindings\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("Cargo.lock", "version = 4\n\n[[package]]\nname = \"module_bindings\"\nversion = \"0.1.0\"\n"),
        ("src/lib.rs",r#"#[path="../generated/first.rs"] mod first;
#[path="../generated/second.rs"] mod second;
pub fn left(a: bool, b: bool) -> bool { first::run(a,b) }
pub fn right(a: bool, b: bool) -> bool { second::run(a,b) }
"#),
        ("generated/first.rs","fn inner(a:bool,b:bool)->bool {a && b}\npub fn run(a:bool,b:bool)->bool { inner(a,b) }"),
        ("generated/second.rs","fn inner(a:bool,b:bool)->bool {a || b}\npub fn run(a:bool,b:bool)->bool { inner(a,b) }"),
    ]);
    let dumps = dumped(&dir, "module-bindings");
    let mut opts = options("module_bindings");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let candidates = text(&files, uorust::mir::CANDIDATES);
    for path in ["module_bindings::left", "module_bindings::right"] {
        assert!(
            candidates.contains(&format!("{path}\"")),
            "{path}: {:?}",
            residue_detail(&files, path)
        );
    }
    let behavior = text(&files, "src/Behavior.lex.tex");
    let bodies: std::collections::BTreeSet<&str> = behavior
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.starts_with("compilerBody"))
        .collect();
    assert!(bodies.len() >= 2, "{bodies:?}");
    let source = dir.join("generated/first.rs");
    let original = std::fs::read(&source).unwrap();
    std::fs::write(&source, "pub fn run(a:bool,b:bool)->bool {a || b}").unwrap();
    assert!(
        uorust::project_workspace(&dir, &opts).is_err(),
        "changed path module reused a compiler catalogue from other source bytes"
    );
    std::fs::write(source, original).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

/// A function whose primary MIR leaves a lowering residue is translated
/// from its paired runtime-optimized body of the same compiler invocation,
/// and the candidate listing binds the recovery to both dump digests;
/// without the pair index the residue stands (SC-05; source UE-124 of PR
/// #11, Alexander Flom, 4c0964e0). The source's SDK proof of the recovered
/// translation (`prove_bounded`) needs the pinned SDK and is not run here.
#[test]
fn residue_recovery_from_paired_compiler_mir_sc_05() {
    let dir = scratch("compiler-residue-recovery", &[
        ("Cargo.toml", "[package]\nname=\"pass_pair\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n[profile.dev]\nopt-level=3\n"),
        ("Cargo.lock", "version = 4\n\n[[package]]\nname = \"pass_pair\"\nversion = \"0.1.0\"\n"),
        ("src/lib.rs", "extern \"C\" { fn opaque(x:u32)->u32; }\npub fn identity(x:u32)->u32 { if std::mem::size_of::<u32>() == 0 {unsafe {opaque(x)}} else {x} }\n")
    ]);
    let dump = dumped(&dir, "pass-pair");
    let mut opts = options("pass_pair");
    opts.mir = Some(mir_options(
        dump.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let name = "pass_pair::identity";
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let candidates = text(&files, uorust::mir::CANDIDATES)
        .parse::<toml::Table>()
        .unwrap();
    let row = candidates["candidate"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["function"].as_str() == Some(name))
        .expect("a candidate of the recovered function");
    assert!(row["primary_residue"]
        .as_str()
        .is_some_and(|r| !r.is_empty()));
    assert_ne!(row["primary_mir_sha256"], row["runtime_mir_sha256"]);
    assert!(frontier_rows(&files, "lifted")
        .iter()
        .any(|r| r["function"].as_str() == Some(name)));
    let index = dump.join("lib-pass_pair/residue-mir/pairs.json");
    std::fs::remove_file(index).unwrap();
    let original = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(!frontier_rows(&original, "lifted")
        .iter()
        .any(|r| r["function"].as_str() == Some(name)));
    std::fs::remove_dir_all(dir).unwrap();
}

/// A caller whose own body translates but calls a native function that
/// leaves a residue takes its paired runtime body, whose native calls
/// close, and records the blocked call as its primary residue; without the
/// pair index the caller stays unlifted (SC-06; source UE-125 of PR #11,
/// Alexander Flom, d848395e). The source's SDK proof (`prove_bounded`)
/// needs the pinned SDK and is not run here.
#[test]
fn dependency_residue_routes_a_closed_runtime_provider_sc_06() {
    let dir = scratch("paired-compiler-dependencies", &[
        ("Cargo.toml", "[package]\nname=\"pass_graph\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n[profile.dev]\nopt-level=3\n"),
        ("Cargo.lock", "version = 4\n\n[[package]]\nname = \"pass_graph\"\nversion = \"0.1.0\"\n"),
        ("src/lib.rs", "extern \"C\" { fn external_value(x:u32)->u32; }\n#[inline(never)] pub fn conditional(x:u32)->u32 { if x==3 {unsafe {external_value(x)}} else {x} }\npub fn caller(x:u32)->u32 {if x!=x {conditional(x)} else {x}}\n"),
    ]);
    let dump = dumped(&dir, "dependency-pair");
    let mut opts = options("pass_graph");
    opts.mir = Some(mir_options(
        dump.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let caller = "pass_graph::caller";
    let lifted = |files: &BTreeMap<String, Vec<u8>>| {
        frontier_rows(files, "lifted")
            .iter()
            .any(|r| r["function"].as_str() == Some(caller))
    };
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let candidates = text(&files, uorust::mir::CANDIDATES)
        .parse::<toml::Table>()
        .unwrap();
    let row = candidates["candidate"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["function"].as_str() == Some(caller))
        .expect("native caller");
    assert!(
        row.get("primary_residue")
            .and_then(|v| v.as_str())
            .is_some_and(
                |s| s.contains("pass_graph::conditional, whose translation is not admitted")
            ),
        "{row:?}"
    );
    assert!(lifted(&files));
    std::fs::remove_file(dump.join("lib-pass_graph/residue-mir/pairs.json")).unwrap();
    assert!(!lifted(&uorust::project_workspace(&dir, &opts).unwrap()));
    std::fs::remove_dir_all(dir).unwrap();
}

/// A full trial lists each native function's providers by their native
/// calls with the selected witness: the caller's primary body needs the
/// unavailable callee and its selected runtime body needs nothing (SC-15;
/// source UE-134 of PR #11, Alexander Flom, 3a47d42d). The source's Prism
/// model of the domain is checked by the pinned SDK and is not ported.
#[test]
fn provider_listing_records_the_native_relation_sc_15() {
    let dir = scratch("provider-domain-listing", &[
        ("Cargo.toml", "[package]\nname=\"pass_domain\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n[profile.dev]\nopt-level=3\n"),
        ("Cargo.lock", "version = 4\n\n[[package]]\nname = \"pass_domain\"\nversion = \"0.1.0\"\n"),
        ("src/lib.rs", "extern \"C\" { fn external_value(x:u32)->u32; }\n#[inline(never)] pub fn conditional(x:u32)->u32 { if x==3 {unsafe {external_value(x)}} else {x} }\npub fn caller(x:u32)->u32 {if x!=x {conditional(x)} else {x}}\n"),
    ]);
    let mut opts = options("pass_domain");
    opts.mir = Some(mir_options(
        dumped(&dir, "provider-domain"),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let listing = text(&files, uorust::mir::CANDIDATES)
        .parse::<toml::Table>()
        .unwrap();
    let providers = listing["provider"].as_array().expect("provider rows");
    let caller = providers
        .iter()
        .find(|r| {
            r["name"]
                .as_str()
                .is_some_and(|n| n.to_lowercase().contains("caller"))
        })
        .unwrap_or_else(|| panic!("no provider row of the caller: {providers:?}"));
    let needs = caller["needs"].as_array().unwrap();
    assert_eq!(needs.len(), 2, "{caller:?}");
    assert_eq!(needs[0].as_array().unwrap().len(), 1, "{caller:?}");
    assert!(needs[1].as_array().unwrap().is_empty(), "{caller:?}");
    assert_eq!(caller["selected"].as_integer(), Some(1));
    let mut closed = opts.clone();
    closed.mir.as_mut().unwrap().trial = uorust::mir::Trial::Off;
    let off = uorust::project_workspace(&dir, &closed).unwrap();
    assert!(!text(&off, uorust::mir::CANDIDATES).contains("[[provider]]"));
    std::fs::remove_dir_all(dir).unwrap();
}

/// A closure whose primary body leaves a residue takes its paired runtime
/// body, which reads the same capture environment, and so discharges its
/// caller's residue; the caller keeps its own primary body (SC-09; source
/// UE-128 of PR #11, Alexander Flom, 464c22f3). The source's SDK proof
/// (`prove_bounded`) needs the pinned SDK and is not run here.
#[test]
fn closure_residue_uses_the_same_compiler_environment_sc_09() {
    let dir = scratch("paired-closure-environment", &[
        ("Cargo.toml", "[package]\nname=\"closure_pair\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n[profile.dev]\nopt-level=3\n"),
        ("Cargo.lock", "version = 4\n\n[[package]]\nname = \"closure_pair\"\nversion = \"0.1.0\"\n"),
        ("src/lib.rs", r#"
extern "C" { fn opaque(value: bool) -> bool; }
pub fn evaluate(mut n:u8, input:bool, expected:bool)->bool {
    while n>0 {n-=1;}
    let check = |v:bool| if std::mem::size_of::<u32>()==0 {unsafe {opaque(v)}} else {v==expected};
    check(input)
}
"#),
    ]);
    let dump = dumped(&dir, "closure-pair");
    // Keep only the closure's pair: its caller must keep its primary MIR.
    let index = dump.join("lib-closure_pair/residue-mir/pairs.json");
    let mut pairs: BTreeMap<String, String> =
        serde_json::from_slice(&std::fs::read(&index).unwrap()).unwrap();
    pairs.retain(|_, hash| {
        std::fs::read_to_string(index.parent().unwrap().join(hash))
            .unwrap()
            .lines()
            .next()
            .is_some_and(|line| line.contains("evaluate::{closure#0}"))
    });
    assert_eq!(pairs.len(), 1);
    let mut opts = options("closure_pair");
    opts.mir = Some(mir_options(
        dump.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let lifted = |files: &BTreeMap<String, Vec<u8>>| {
        frontier_rows(files, "lifted")
            .iter()
            .any(|r| r["function"].as_str() == Some("closure_pair::evaluate"))
    };
    std::fs::write(&index, b"{}").unwrap();
    assert!(!lifted(&uorust::project_workspace(&dir, &opts).unwrap()));
    std::fs::write(&index, serde_json::to_vec(&pairs).unwrap()).unwrap();
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        lifted(&files),
        "paired closure must discharge its caller's residue: {:?}",
        residue_detail(&files, "closure_pair::evaluate")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// Two trait implementations of one owner and method name keep separate
/// compiler pairs by their compiler source identities; dropping one pair
/// leaves that implementation unlifted and the other lifted (SC-10; source
/// UE-129 of PR #11, Alexander Flom, f9c3ad03). The source's SDK proof
/// (`prove_bounded`) needs the pinned SDK and is not run here.
#[test]
fn source_identified_implementations_keep_separate_compiler_pairs_sc_10() {
    let dir = scratch("paired-trait-implementations", &[
        ("Cargo.toml", "[package]\nname=\"pair_slots\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n[profile.dev]\nopt-level=3\n"),
        ("Cargo.lock", "version = 4\n\n[[package]]\nname = \"pair_slots\"\nversion = \"0.1.0\"\n"),
        ("src/lib.rs", "pub struct Mark;\npub trait First { fn apply(x:u32)->u32; }\npub trait Second { fn apply(x:u32)->u32; }\nextern \"C\" { fn external(x:u32)->u32; }\nimpl First for Mark { fn apply(x:u32)->u32 { if std::mem::size_of::<u32>()==0 {unsafe{external(x)}} else {x} } }\nimpl Second for Mark { fn apply(x:u32)->u32 { if std::mem::size_of::<u32>()==0 {unsafe{external(x)}} else {0} } }\n"),
    ]);
    let dump = dumped(&dir, "source-identified-pair");
    let mut opts = options("pair_slots");
    opts.mir = Some(mir_options(
        dump.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let project = || uorust::project_workspace(&dir, &opts).unwrap();
    let files = project();
    let candidates = text(&files, uorust::mir::CANDIDATES)
        .parse::<toml::Table>()
        .unwrap();
    let mut pairs = BTreeMap::new();
    for row in candidates
        .get("candidate")
        .and_then(|r| r.as_array())
        .into_iter()
        .flatten()
    {
        let path = row["function"].as_str().unwrap();
        if path.ends_with("::apply") {
            pairs.insert(
                path.to_owned(),
                (
                    row["primary_mir_sha256"].as_str().unwrap().to_owned(),
                    row["runtime_mir_sha256"].as_str().unwrap().to_owned(),
                ),
            );
        }
    }
    assert_eq!(
        pairs.len(),
        2,
        "each implementation needs its own compiler pair: {candidates:?}"
    );
    let mut rows = pairs.iter();
    let (first_path, first) = rows.next().unwrap();
    let (second_path, second) = rows.next().unwrap();
    assert_ne!(first.0, second.0);
    assert_ne!(first.1, second.1);
    let index = dump.join("lib-pair_slots/residue-mir/pairs.json");
    let mut mapping: BTreeMap<String, String> =
        serde_json::from_slice(&std::fs::read(&index).unwrap()).unwrap();
    assert!(mapping.remove(&first.0).is_some());
    std::fs::write(&index, serde_json::to_vec(&mapping).unwrap()).unwrap();
    let lifted = frontier_rows(&project(), "lifted");
    let has = |path: &str| lifted.iter().any(|r| r["function"].as_str() == Some(path));
    assert!(has(second_path), "{second_path} must keep its own pair");
    assert!(!has(first_path), "{first_path} lost its pair");
    std::fs::remove_dir_all(dir).unwrap();
}

/// A caller of a compiler-generated (macro-expanded) implementation whose
/// primary body leaves a residue imports that dependency through its
/// catalogue-bound paired runtime body, in the dependency's own frame,
/// while the caller keeps its primary body; without the pair the caller
/// stays unlifted (SC-11; source UE-130 of PR #11, Alexander Flom,
/// 2cc50b5e). The source's SDK proof (`prove_bounded`) needs the pinned
/// SDK and is not run here.
#[test]
fn compiler_generated_dependencies_recover_their_own_pair_sc_11() {
    let dir = scratch("paired-generated-dependency", &[
        ("Cargo.toml", "[package]\nname=\"pair_import\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n[profile.dev]\nopt-level=3\n"),
        ("Cargo.lock", "version = 4\n\n[[package]]\nname = \"pair_import\"\nversion = \"0.1.0\"\n"),
        ("src/lib.rs", r#"
pub struct Mark;
pub trait Inspect { fn observed(x:u32)->u32; }
extern "C" { fn external(x:u32)->u32; }
macro_rules! implement { () => { impl Inspect for Mark {
    #[inline(never)] fn observed(x:u32)->u32 {
        if std::mem::size_of::<u32>() == 0 { unsafe { external(x) } } else { x }
    }
}}}
implement!();
pub fn read(mut countdown:u8,x:u32)->u32 {
    while countdown>0 {countdown-=1;}
    <Mark as Inspect>::observed(x)
}
"#),
    ]);
    let dump = dumped(&dir, "paired-generated-dependency");
    let catalogue = std::fs::read_to_string(dump.join("compiler-definitions.toml"))
        .unwrap()
        .parse::<toml::Table>()
        .unwrap();
    let row = catalogue["definition"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["identity"].as_str() == Some("<Mark as Inspect>::observed"))
        .expect("one generated compiler method");
    let index = dump.join("lib-pair_import/residue-mir/pairs.json");
    let all: BTreeMap<String, String> =
        serde_json::from_slice(&std::fs::read(&index).unwrap()).unwrap();
    let primary = row["body_sha256"].as_str().unwrap();
    let selected = BTreeMap::from([(primary, all.get(primary).expect("runtime body"))]);
    // Keep only the dependency's pair: the caller keeps its primary body.
    std::fs::write(&index, serde_json::to_vec(&selected).unwrap()).unwrap();
    let mut opts = options("pair_import");
    opts.mir = Some(mir_options(
        dump.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let caller = "pair_import::read";
    let lifted = |files: &BTreeMap<String, Vec<u8>>| {
        frontier_rows(files, "lifted")
            .iter()
            .any(|r| r["function"].as_str() == Some(caller))
    };
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        lifted(&files),
        "generated dependency did not close: {:?}",
        residue_detail(&files, caller)
    );
    std::fs::write(&index, b"{}").unwrap();
    assert!(!lifted(&uorust::project_workspace(&dir, &opts).unwrap()));
    std::fs::remove_dir_all(dir).unwrap();
}

/// Two literal path modules each return their own `State` enum, declaring
/// the same variants in opposite orders: each native caller reads its own
/// module's enum under a content-bound name, so both callers lift and the
/// two enums keep their declared orders (SC-16; source UE-135 of PR #11,
/// Alexander Flom, e7d21759). The source compares the SDK's results with
/// Rust execution, which needs the pinned SDK and is not run here.
#[test]
fn module_enum_providers_retain_nominal_results_sc_16() {
    let dir = scratch("module-enums", &[
        ("Cargo.toml", "[package]\nname=\"module_enums\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("Cargo.lock", "version = 4\n\n[[package]]\nname = \"module_enums\"\nversion = \"0.1.0\"\n"),
        ("src/lib.rs", "#[path=\"../external/left.rs\"] mod left;\n#[path=\"../external/right.rs\"] mod right;\npub fn first(flag:bool)->u8 {match left::select(flag){left::State::Accept=>7,left::State::Reject=>4}}\npub fn second(flag:bool)->u8 {match right::select(flag){right::State::Reject=>2,right::State::Accept=>9}}"),
        ("external/left.rs", "#[derive(Clone)] pub enum State{Accept,Reject} pub fn select(v:bool)->State{if v{State::Accept}else{State::Reject}}"),
        ("external/right.rs", "pub enum State{Reject,Accept} pub fn select(v:bool)->State{if v{State::Reject}else{State::Accept}}"),
    ]);
    let mut opts = options("module_enums");
    opts.mir = Some(mir_options(
        dumped(&dir, "module-enums"),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    for caller in ["module_enums::first", "module_enums::second"] {
        assert!(
            frontier_rows(&files, "lifted")
                .iter()
                .any(|r| r["function"].as_str() == Some(caller)),
            "{caller}: {:?}",
            residue_detail(&files, caller)
        );
    }
    // Each module's enum is declared under its own name in its own order.
    let behavior = text(&files, "src/Behavior.lex.tex");
    let mut orders: Vec<&str> = behavior
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("constructors:") && l.contains("Accept"))
        .collect();
    orders.sort_unstable();
    assert_eq!(
        orders,
        [
            "constructors: [{name: Accept, fields: []}, {name: Reject, fields: []}]",
            "constructors: [{name: Reject, fields: []}, {name: Accept, fields: []}]",
        ],
        "{behavior}"
    );
    let names: std::collections::BTreeSet<&str> = behavior
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.starts_with("PathEnum"))
        .collect();
    assert_eq!(names.len(), 2, "{names:?}");
    std::fs::remove_dir_all(dir).unwrap();
}

/// SB-44: native callers import whole generic source dependencies through
/// the source lift's generic-call binder (type arguments and trait
/// dictionaries). Ported from 1b99ba4e; its SDK campaign (prove_bounded,
/// lexlean vectors) is not run here, so this checks candidates and
/// structural refusals under a trial.
#[test]
fn compiler_dependencies_reuse_generic_source_bindings_sb_44() {
    let dir = scratch("generic-compiler-dependencies", &[
        ("Cargo.toml", "[package]\nname=\"generic_dependencies\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs", r#"
pub fn transport<T>(x:T)->T {x}
pub fn wrapped<T>(x:Option<T>)->Option<T> {x}
pub trait Observe {fn observe(&self)->bool;}
pub struct Flag {pub enabled:bool}
impl Observe for Flag {fn observe(&self)->bool {self.enabled}}
pub fn observe<T:Observe>(x:&T)->bool {x.observe()}
pub fn word(mut n:u8,x:u8)->u8 {while n>0 {n-=1;} transport(x)}
pub fn signed(mut n:u8,x:i8)->i8 {while n>0 {n-=1;} transport(x)}
pub fn option(mut n:u8,x:Option<u8>)->Option<u8> {while n>0 {n-=1;} wrapped(x)}
pub fn dictionary(mut n:u8,x:&Flag)->bool {while n>0 {n-=1;} observe(x)}
pub fn apply<F:Fn(bool)->bool>(f:F,x:bool)->bool {f(x)}
pub fn callback(mut n:u8,x:bool,capture:bool)->bool {while n>0 {n-=1;} apply(|b| b!=capture,x)}
pub struct Unavailable {pub enabled:bool}
impl Observe for Unavailable {fn observe(&self)->bool {std::process::id()>0}}
pub fn unavailable(mut n:u8,x:&Unavailable)->bool {while n>0 {n-=1;} observe(x)}
pub trait SignedRead {fn read(&self)->i8;}
pub struct SignedFlag {pub value:i8}
impl SignedRead for SignedFlag {fn read(&self)->i8 {self.value}}
pub fn signed_read<T:SignedRead>(x:&T)->i8 {x.read()}
pub fn incompatible(mut n:u8,x:&SignedFlag)->i8 {while n>0 {n-=1;} signed_read(x)}
pub fn partial<T>(_:T,v:Option<bool>)->bool {v.unwrap()}
pub fn partial_native(mut n:u8,x:u8,v:Option<bool>)->bool {while n>0 {n-=1;} partial(x,v)}
pub fn mutable(mut n:u8,x:&mut u8)->&mut u8 {while n>0 {n-=1;} transport(x)}
"#),
    ]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock source");
    assert!(lock.status.success());
    let dumps = dumped(&dir, "generic-compiler-dependencies");
    let mut opts = options("generic_dependencies");
    opts.mir = Some(mir_options(
        dumps,
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let listing = text(&files, uorust::mir::CANDIDATES);
    for f in ["word", "signed", "option", "dictionary", "callback"] {
        let path = format!("generic_dependencies::{f}");
        assert!(
            listing.contains(&format!("{path}\"")),
            "{path}: {:?}",
            residue_detail(&files, &path)
        );
    }
    // Each stays residue. The full trial lists every function whose own
    // body lowers, `partial_native` included (`trial = false`: the provider
    // it calls, `partial`, is residue, SC-06/SC-15), so a refusal is read
    // from the frontier, not from the listing's text.
    for f in ["unavailable", "incompatible", "partial_native", "mutable"] {
        let path = format!("generic_dependencies::{f}");
        assert!(
            residue_detail(&files, &path).is_some(),
            "{path} is admitted:\n{listing}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
    // A trait one of whose impls is for a type holding shared mutable
    // state: the source lift reads no dictionary over it (a call through
    // the bound could select that impl), so neither caller imports one.
    // The source row keeps this impl in the crate above, where its
    // translator reads Cell fields (#11 ed44e4e2, not on this staging).
    let dir = scratch("generic-shared-dependencies", &[
        ("Cargo.toml", "[package]\nname=\"generic_shared\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs", r#"
pub trait Observe {fn observe(&self)->bool;}
pub struct Flag {pub enabled:bool}
impl Observe for Flag {fn observe(&self)->bool {self.enabled}}
pub fn observe<T:Observe>(x:&T)->bool {x.observe()}
pub fn dictionary(mut n:u8,x:&Flag)->bool {while n>0 {n-=1;} observe(x)}
pub struct SharedFlag {pub enabled:std::cell::Cell<bool>}
impl Observe for SharedFlag {fn observe(&self)->bool {self.enabled.get()}}
pub fn shared(mut n:u8,x:&SharedFlag)->bool {while n>0 {n-=1;} observe(x)}
"#),
    ]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock source");
    assert!(lock.status.success());
    let dumps = dumped(&dir, "generic-shared-dependencies");
    let mut opts = options("generic_shared");
    opts.mir = Some(mir_options(
        dumps,
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let listing = text(&files, uorust::mir::CANDIDATES);
    for f in ["dictionary", "shared"] {
        let path = format!("generic_shared::{f}");
        assert!(
            residue_detail(&files, &path).is_some(),
            "{path} is admitted:\n{listing}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// SB-12: an alias transports its reference, never a frozen cell value.
/// Ported-from: adc11652
/// (`shared_cell_references_transport_without_snapshotting_contents_ue_34`);
/// the source's `lexlean verify` of the projection needs the pinned SDK and
/// is not run here.
#[test]
fn shared_cell_references_transport_without_snapshotting_contents_sb_12() {
    let dir = scratch("shared-cell-references", &[
        ("Cargo.toml", "[package]\nname = \"shared_cells\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("src/lib.rs", "use std::{cell::{Cell, RefCell}, rc::Rc, sync::Arc};\n#[derive(PartialEq)] pub struct Held { pub first: Rc<RefCell<u8>>, pub second: Rc<RefCell<u8>>, pub id: u8 }\npub fn keep(x: Rc<RefCell<u8>>) -> Rc<RefCell<u8>> { x }\npub fn cloned(x: &Rc<RefCell<u8>>) -> Rc<RefCell<u8>> { Rc::clone(x) }\npub fn pair(x: Rc<RefCell<u8>>) -> (Rc<RefCell<u8>>, Rc<RefCell<u8>>) { (x.clone(), x) }\npub fn field(h: &Held) -> Rc<RefCell<u8>> { h.first.clone() }\npub fn id(h: &Held) -> u8 { h.id }\npub fn arc_keep(x: Arc<Cell<u8>>) -> Arc<Cell<u8>> { x }\npub fn read(x: &Rc<RefCell<u8>>) -> u8 { *x.borrow() }\npub fn write(x: &Rc<RefCell<u8>>, value: u8) { *x.borrow_mut() = value; }\npub fn make(value: u8) -> Rc<RefCell<u8>> { Rc::new(RefCell::new(value)) }\npub fn counts(x: &Rc<RefCell<u8>>) -> usize { Rc::strong_count(x) }\npub fn equal(x: Rc<RefCell<u8>>, y: Rc<RefCell<u8>>) -> bool { x == y }\npub fn held_equal(x: Held, y: Held) -> bool { x == y }\n"),
    ]);
    let files = project(&dir, "shared_cells");
    let lifted: Vec<String> = frontier_rows(&files, "lifted")
        .iter()
        .filter_map(|row| row["function"].as_str().map(str::to_string))
        .collect();
    for name in ["keep", "cloned", "pair", "field", "id", "arc_keep"] {
        assert!(
            lifted.contains(&format!("shared_cells::{name}")),
            "reference transport did not lift: {name}: {lifted:?}"
        );
    }
    for name in ["read", "write", "make", "counts", "equal", "held_equal"] {
        assert!(
            !lifted.contains(&format!("shared_cells::{name}")),
            "unmodeled shared heap operation lifted: {name}"
        );
    }
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-13: wide field and recursive-proof records are laid out in the pinned
/// canonical layout. Ported-from: adc11652
/// (`long_type_declarations_are_canonical_without_rewriting_ue_35`); the
/// source's `lexlean fmt --check` needs the pinned SDK and is not run here
/// (D-1204-21): this checks the generated Behavior lays out each wide field
/// on its own lines and keeps its declaration members within the width.
#[test]
fn long_type_declarations_are_canonical_without_rewriting_sb_13() {
    let dir = scratch("wide-type-layout", &[
        ("Cargo.toml", "[package]\nname = \"wide_types\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("src/lib.rs", "pub struct PayloadWithAnIntentionallyLongQualifiedNameForCanonicalLayout { pub value: u8 }\npub struct Holder { pub overridesWithAnIntentionallyWideFieldName: Vec<PayloadWithAnIntentionallyLongQualifiedNameForCanonicalLayout> }\npub enum RecursiveTreeWithAnIntentionallyLongQualifiedNameForCanonicalLayout { End, Next(Box<RecursiveTreeWithAnIntentionallyLongQualifiedNameForCanonicalLayout>) }\npub fn keep(h: Holder) -> Holder { h }\npub fn depth(t: &RecursiveTreeWithAnIntentionallyLongQualifiedNameForCanonicalLayout) -> u32 { match t { RecursiveTreeWithAnIntentionallyLongQualifiedNameForCanonicalLayout::End => 0, RecursiveTreeWithAnIntentionallyLongQualifiedNameForCanonicalLayout::Next(rest) => depth(rest).saturating_add(1) } }\n"),
    ]);
    let files = project(&dir, "wide_types");
    let behavior = text(&files, "src/Behavior.lex.tex");
    assert!(
        behavior
            .contains("      name: overridesWithAnIntentionallyWideFieldName,\n      type: (List"),
        "{behavior}"
    );
    // Declaration members (fields, proofs), unlike a body's arms, break to
    // fit the formatter's width.
    for line in behavior
        .lines()
        .filter(|l| l.contains("type:") || l.contains("proof:") || l.contains("definitions:"))
    {
        assert!(line.len() <= 100, "line over the formatter width: {line}");
    }
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-17: expanding an alias must not rebind its element names at the use
/// site. Ported-from: f6dd5c58
/// (`aliases_keep_their_declaring_scope_through_nested_types_ue_39`); the
/// source's `lexlean verify` of the projection needs the pinned SDK and is
/// not run here (D-1204-21).
#[test]
fn aliases_keep_their_declaring_scope_through_nested_types_sb_17() {
    let dir=scratch("scoped-aliases", &[
        ("Cargo.toml","[package]\nname = \"scoped_aliases\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("src/lib.rs","pub mod left; pub mod right; pub mod holder;\n"),
        ("src/left.rs","use std::collections::BTreeMap;\npub struct Node { pub value: u8 }\npub type Pool = BTreeMap<String, Vec<(String, Vec<Node>)>>;\npub type Items<Node> = Vec<Node>;\npub type Nested = Pool;\npub struct Local { pub pool: Pool }\npub fn keep(x: Local) -> Local { x }\n"),
        ("src/right.rs","pub struct Node { pub flag: bool }\npub type Pool = Vec<Node>;\n"),
        ("src/holder.rs","use crate::left::{Nested as Pool, Items};\nuse crate::right::Node;\npub struct Held { pub pool: Pool, pub flags: Items<Node>, pub others: crate::right::Pool }\npub fn keep(x: Held) -> Held { x }\npub fn retained(x: Held) -> crate::left::Nested { x.pool }\npub fn unread(x: std::cell::UnsafeCell<u8>) -> std::cell::UnsafeCell<u8> { x }\n"),
    ]);
    let rust = std::process::Command::new("cargo")
        .args(["check", "--offline"])
        .env("CARGO_TARGET_DIR", dir.join("rust-check"))
        .current_dir(&dir)
        .output()
        .expect("check source fixture");
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let files = project(&dir, "scoped_aliases");
    let lifted: Vec<String> = frontier_rows(&files, "lifted")
        .iter()
        .filter_map(|r| r["function"].as_str().map(str::to_string))
        .collect();
    for name in [
        "scoped_aliases::left::keep",
        "scoped_aliases::holder::keep",
        "scoped_aliases::holder::retained",
    ] {
        assert!(
            lifted.contains(&name.to_string()),
            "alias scope did not lift: {name}"
        );
    }
    assert!(!lifted.contains(&"scoped_aliases::holder::unread".to_string()));
    let behavior = text(&files, "src/Behavior.lex.tex");
    assert!(behavior.contains("LeftNode"), "{behavior}");
    assert!(behavior.contains("RightNode"), "{behavior}");
    assert!(
        behavior.contains("{name: flags, type: (List ScopedAliasesRightNode)}"),
        "generic alias parameter was rebound: {behavior}"
    );
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-43: import semantic type readings; never freeze a shared cell.
/// Ported-from: 4391afe6 (`native_type_models_import_source_readings_sb_43`);
/// the source's SDK vector proof needs the pinned SDK and is not run here
/// (NOT_RUN).
#[test]
fn native_type_models_import_source_readings_sb_43() {
    let dir=scratch("source-type-readings",&[("Cargo.toml","[package]\nname=\"type_readings\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),("src/lib.rs",r#"
use std::rc::Rc;use std::sync::{Arc,Mutex};use std::cell::{RefCell,Cell};
pub fn rc(mut n:u8,x:Rc<RefCell<u32>>)->Rc<RefCell<u32>> {while n>0 {n-=1;} x}
pub fn arc(mut n:u8,x:Arc<Cell<u32>>)->Arc<Cell<u32>> {while n>0 {n-=1;} x.clone()}
pub fn some(mut n:u8,x:Option<Rc<RefCell<u32>>>)->bool {while n>0 {n-=1;} x.is_some()}
pub fn length(mut n:u8,x:&[Rc<RefCell<u32>>])->usize {while n>0 {n-=1;} x.len()}
pub fn read(mut n:u8,x:Rc<RefCell<u32>>)->u32 {while n>0 {n-=1;} *x.borrow()}
pub fn write(mut n:u8,x:Rc<RefCell<u32>>,v:u32) {while n>0 {n-=1;} *x.borrow_mut()=v;}
pub fn locked(mut n:u8,x:Arc<Mutex<u32>>)->u32 {while n>0 {n-=1;} *x.lock().unwrap()}
pub fn counts(mut n:u8,x:Rc<RefCell<u32>>)->usize {while n>0 {n-=1;} Rc::strong_count(&x)}
pub fn pointer_equal(mut n:u8,x:Rc<RefCell<u32>>,y:Rc<RefCell<u32>>)->bool {while n>0 {n-=1;} Rc::ptr_eq(&x,&y)}
pub fn value_equal(mut n:u8,x:Rc<RefCell<u32>>,y:Rc<RefCell<u32>>)->bool {while n>0 {n-=1;} x==y}
pub fn allocate(mut n:u8,x:u32)->Rc<RefCell<u32>> {while n>0 {n-=1;} Rc::new(RefCell::new(x))}
"#),("src/bin/vectors.rs",r#"
use type_readings::*;use std::rc::Rc;use std::sync::Arc;use std::cell::{RefCell,Cell};
fn main(){let cell=Rc::new(RefCell::new(19));let _borrow=cell.borrow_mut();let atomic=Arc::new(Cell::new(23));for n in [0,2] {assert!(Rc::ptr_eq(&rc(n,cell.clone()),&cell));assert!(Arc::ptr_eq(&arc(n,atomic.clone()),&atomic));assert!(!some(n,None));assert!(some(n,Some(cell.clone())));assert_eq!(length(n,&[]),0);assert_eq!(length(n,&[cell.clone(),cell.clone()]),2);}}
"#)]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let dumps = dumped(&dir, "source-type-readings");
    let mut opts = options("type_readings");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    for f in ["rc", "arc", "some", "length"] {
        let path = format!("type_readings::{f}");
        assert!(
            text(&files, uorust::mir::CANDIDATES).contains(&format!("{path}\"")),
            "{path}: {:?}",
            residue_detail(&files, &path)
        );
    }
    for f in [
        "read",
        "write",
        "locked",
        "counts",
        "pointer_equal",
        "value_equal",
        "allocate",
    ] {
        let path = format!("type_readings::{f}");
        // Pending SDK verification is also residue. Merely finding a
        // residue row does not prove the unsupported operation was refused
        // at lowering: it must not have become a native proof candidate.
        assert!(
            !text(&files, uorust::mir::CANDIDATES).contains(&format!("{path}\x22")),
            "unsupported operation entered native proof trials: {path}"
        );
        assert!(
            residue_detail(&files, &path).is_some(),
            "missing typed refusal: {path}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// SB-45: generic compiler bodies read their declared type parameters and
/// keep them through products and generated control-flow declarations.
/// Ported from 22de721c; its SDK campaign (prove_bounded, computed Rust
/// vectors, lexlean verification) is not run here, so this checks
/// candidates, the lifted source product and structural refusals.
#[test]
fn compiler_generic_bodies_preserve_product_state_sb_45() {
    let dir = scratch("generic-compiler-bodies", &[
        ("Cargo.toml", "[package]\nname=\"generic_bodies\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs", r#"
pub fn transport<T>(mut n:u8,x:T)->T {while n>0 {n-=1;}x}
pub fn product<T>(mut n:u8,x:T)->(T,bool,u8) {while n>0 {n-=1;}(x,true,n)}
pub fn tuple<T>(x:T,n:u8,b:bool)->(T,u8,bool) {(x,n,b)}
pub fn nested<T>(mut n:u8,x:T)->T {while n>0 {let mut m=n;while m>0 {m-=1;}n-=1;}x}
pub fn discard<T>(mut n:u8,x:T)->bool {while n>0 {n-=1;}true}
pub trait Read {fn read(&self)->bool;}
pub fn dispatch<T:Read>(mut n:u8,x:&T)->bool {while n>0 {n-=1;}x.read()}
pub trait Mimic {fn clone(&self)->Self;}
pub fn mimic<T:Mimic>(mut n:u8,x:&T)->T {while n>0 {n-=1;}x.clone()}
pub fn bounded<T:Clone>(mut n:u8,x:T)->T {while n>0 {n-=1;}x}
pub fn cloned<T:Clone>(mut n:u8,x:&T)->T {while n>0 {n-=1;}x.clone()}
"#),
    ]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock source");
    assert!(lock.status.success());
    let dumps = dumped(&dir, "generic-compiler-bodies");
    let mut opts = options("generic_bodies");
    opts.mir = Some(mir_options(
        dumps,
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    // std `Clone` has no admitted dictionary; a workspace trait's does
    // (SB-82), so `mimic` and `dispatch` are translated.
    assert!(
        residue_detail(&files, "generic_bodies::cloned").is_some(),
        "cloned: generic dispatch has no admitted dictionary"
    );
    for f in [
        "transport",
        "product",
        "nested",
        "bounded",
        "dispatch",
        "mimic",
    ] {
        let path = format!("generic_bodies::{f}");
        assert!(
            text(&files, uorust::mir::CANDIDATES).contains(&format!("{path}\"")),
            "{path}: {:?}",
            residue_detail(&files, &path)
        );
    }
    assert!(
        frontier_rows(&files, "lifted")
            .iter()
            .any(|r| r["function"].as_str() == Some("generic_bodies::tuple")),
        "generic source product"
    );
    assert!(
        residue_detail(&files, "generic_bodies::discard").is_some(),
        "discard"
    );

    assert!(residue_detail(&files, "generic_bodies::discard")
        .unwrap()
        .contains("drop glue"));
    std::fs::remove_dir_all(dir).unwrap();
}

/// UE-69: field transport does not require invented service semantics.
#[test]
fn compiler_struct_views_preserve_opaque_fields_sb_47() {
    let dir=scratch("native-struct-views",&[("Cargo.toml","[package]\nname=\"struct_views\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),("src/lib.rs",r#"
pub trait Service {fn run(&self)->bool;}
pub struct Holder {pub ready:bool,pub service:Box<dyn Service>}
pub fn known(mut n:u8,x:&Holder)->bool {while n>0 {n-=1;}x.ready}
pub struct Outer {pub inner:Holder,pub tag:u8}
pub fn nested(mut n:u8,x:&Outer)->u8 {while n>0 {n-=1;}if x.inner.ready {x.tag} else {0}}
pub fn caller(mut n:u8,x:&Holder)->bool {while n>0 {n-=1;}known(n,x)}
pub fn changed(mut n:u8,x:&mut Holder)->bool {while n>0 {n-=1;}x.ready=!x.ready;x.ready}
pub fn unknown(mut n:u8,x:&Holder)->bool {while n>0 {n-=1;}x.service.run()}
pub fn discard(mut n:u8,x:Holder)->bool {while n>0 {n-=1;}x.ready}
pub trait Mimic {fn clone(&self)->bool;}
impl Mimic for Holder {fn clone(&self)->bool {!self.ready}}
pub fn mimic(mut n:u8,x:&Holder)->bool {while n>0 {n-=1;}x.clone()}
pub struct Generic<T> {pub ready:bool,pub service:T}
pub fn incomplete(mut n:u8,x:&Generic<Box<dyn Service>>)->bool {while n>0 {n-=1;}x.ready}
"#),("src/bin/vectors.rs",r#"
use struct_views::*;
struct Unused(u8);impl Service for Unused {fn run(&self)->bool {panic!("service was evaluated: {}",self.0)}}
fn main(){for n in [0,2] {for ready in [false,true] {for payload in [0u8,23,255] {
 let holder=||Holder{ready,service:Box::new(Unused(payload))};
 println!("known|{n}|{ready}|{payload}|{}",known(n,&holder()));
 println!("caller|{n}|{ready}|{payload}|{}",caller(n,&holder()));
 println!("nested|{n}|{ready}|{payload}|{}",nested(n,&Outer{inner:holder(),tag:payload}));
 let mut x=holder();let result=changed(n,&mut x);println!("changed|{n}|{ready}|{payload}|({result}, ({}, {payload}))",x.ready);
}}}}
"#)]);
    let checked = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let dumps = dumped(&dir, "native-struct-views");
    let mut opts = options("struct_views");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        text(&files, uorust::mir::CANDIDATES).contains("struct_views::known\""),
        "{:?}",
        residue_detail(&files, "struct_views::known")
    );
    for f in ["known", "nested", "caller", "changed"] {
        assert!(
            text(&files, uorust::mir::CANDIDATES).contains(&format!("struct_views::{f}\"")),
            "{f}: {:?}",
            residue_detail(&files, &format!("struct_views::{f}"))
        );
    }
    for f in ["unknown", "discard", "mimic", "incomplete"] {
        assert!(
            residue_detail(&files, &format!("struct_views::{f}")).is_some(),
            "{f} acquired invented semantics"
        );
    }
    let cache = dir.join("native-struct-view-verdicts.toml");
    let proof = uorust::mir::prove(
        &dir,
        &options("struct_views"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    assert_eq!(proof.refused, 0, "{proof:?}");
    let decisions = verdicts(&cache);
    opts.mir = Some(mir_options(
        dumps,
        decisions.clone(),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    let output = String::from_utf8(checked.stdout).unwrap();
    assert_eq!(output.lines().count(), 48);
    let mut vectors = String::new();
    for (i, line) in output.lines().enumerate() {
        let p: Vec<_> = line.split('|').collect();
        let path = format!("struct_views::{}", p[0]);
        let name = rows
            .iter()
            .find(|r| r["function"].as_str() == Some(&path))
            .and_then(|r| r["definition"].as_str())
            .unwrap()
            .strip_prefix("Behavior::")
            .unwrap();
        let value = if p[0] == "nested" {
            format!("(({}, {}), {})", p[2], p[3], p[3])
        } else {
            format!("({}, {})", p[2], p[3])
        };
        let policy = decisions
            .rows
            .values()
            .find(|v| v.function == path)
            .and_then(|v| v.axioms.get(name))
            .cloned()
            .unwrap_or_default();
        vectors.push_str(&format!("theorem{{name: structViewVector{i}, parameters: [], statement: (({name} [Nat] {} {value}) = {}), proof: decide{{}}, axioms: [{}]}}\n",p[1],p[4],policy.join(", ")));
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{vectors}\\end{{semanticmodule}}"),
    );
    std::fs::write(out.join("src/Behavior.lex.tex"), &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let accepted = verify();
    assert!(
        accepted.status.success(),
        "{}{}",
        String::from_utf8_lossy(&accepted.stdout),
        String::from_utf8_lossy(&accepted.stderr)
    );
    let wrong = vectors.replacen("= true)", "= false)", 1);
    assert_ne!(wrong, vectors);
    std::fs::write(
        out.join("src/Behavior.lex.tex"),
        body.replacen(&vectors, &wrong, 1),
    )
    .unwrap();
    let rejected = verify();
    let diagnostic = String::from_utf8_lossy(&rejected.stdout);
    assert!(
        !rejected.status.success()
            && diagnostic.contains("LLV7002")
            && diagnostic.contains("is false"),
        "{diagnostic}"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// UE-69: a nominal service call cannot fall through to a same-named adapter.
#[test]
fn compiler_struct_views_refuse_unbound_custom_calls_sb_47() {
    let dir=scratch("native-view-custom-dispatch",&[("Cargo.toml","[package]\nname=\"view_dispatch\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),("src/lib.rs",r#"
pub trait Service {fn run(&self)->bool;}
pub struct Holder {pub ready:bool,pub service:Box<dyn Service>}
pub struct Always;impl Service for Always {fn run(&self)->bool {true}}
impl Holder {pub fn to_owned(&self)->Self {Holder{ready:!self.ready,service:Box::new(Always)}}}
pub fn impostor(mut n:u8,x:&Holder)->Holder {while n>0 {n-=1;}x.to_owned()}
"#)]);
    let checked = std::process::Command::new("cargo")
        .args(["check", "--offline", "--quiet"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let dumps = dumped(&dir, "native-view-custom-dispatch");
    let mut opts = options("view_dispatch");
    opts.mir = Some(mir_options(
        dumps,
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        residue_detail(&files, "view_dispatch::impostor").is_some(),
        "an unbound custom call acquired a standard adapter meaning"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// UE-71: generic entries cannot create unbound global tuple schemas.
#[test]
fn parametric_map_carriers_share_sdk_products_sb_49() {
    let dir=scratch("parametric-map-carriers",&[("Cargo.toml","[package]\nname=\"map_carriers\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),("src/lib.rs",r#"
use std::collections::{HashMap,BTreeMap};
pub fn keep<K,V>(mut n:u8,m:HashMap<K,V>)->HashMap<K,V> {while n>0 {n-=1;}m}
pub fn length<K,V>(mut n:u8,m:&HashMap<K,V>)->usize {while n>0 {n-=1;}m.len()}
pub fn source_length<K,V>(m:&HashMap<K,V>)->usize {m.len()}
pub fn concrete_keep(m:HashMap<u8,bool>)->HashMap<u8,bool> {keep(0,m)}
pub fn concrete_natural_keep(m:HashMap<u8,u8>)->HashMap<u8,u8> {keep(0,m)}
pub fn get<V>(mut n:u8,m:&HashMap<u8,V>,k:u8)->Option<&V> {while n>0 {n-=1;}m.get(&k)}
pub fn source_get<V>(m:&HashMap<u8,V>,k:u8)->Option<&V> {m.get(&k)}
pub fn tree_get<V>(m:&BTreeMap<u8,V>,k:u8)->Option<&V> {m.get(&k)}
pub fn concrete_length(m:&HashMap<u8,bool>)->usize {source_length(m)}
pub fn native_source_length(mut n:u8,m:&HashMap<u8,bool>)->usize {while n>0 {n-=1;}source_length(m)}
pub fn unavailable<'a,K:std::cmp::Eq+std::hash::Hash,V>(mut n:u8,m:&'a HashMap<K,V>,k:&K)->Option<&'a V> {while n>0 {n-=1;}m.get(k)}
pub fn discard<K,V>(mut n:u8,m:HashMap<K,V>)->usize {while n>0 {n-=1;}m.len()}
"#),("src/bin/vectors.rs",r#"
use map_carriers::*;use std::collections::{HashMap,BTreeMap};use std::fmt::{Display,Debug};
fn emit<V:Copy+PartialEq+Display+Debug>(tag:&str,m:HashMap<u8,V>) {
 for n in [0,2] {
  let kept=keep(n,m.clone());assert_eq!(kept,m);println!("keep|{tag}|{n}|{}|{}",kept[&1],kept[&3]);
  println!("length|{tag}|{n}|{}",length(n,&m));
  for k in [0,1,3] {println!("get|{tag}|{n}|{k}|{}",get(n,&m,k).map(|v|v.to_string()).unwrap_or("none".into()));}
 }
 println!("source_length|{tag}|0|{}",source_length(&m));
 let tree:BTreeMap<u8,V>=m.iter().map(|(&k,&v)|(k,v)).collect();
 for k in [0,1,3] {
  println!("source_get|{tag}|0|{k}|{}",source_get(&m,k).map(|v|v.to_string()).unwrap_or("none".into()));
  println!("tree_get|{tag}|0|{k}|{}",tree_get(&tree,k).map(|v|v.to_string()).unwrap_or("none".into()));
 }
}
fn main(){
 let b=HashMap::from([(1u8,false),(3,true)]);let n=HashMap::from([(1u8,8u8),(3,23)]);
 emit("Bool",b.clone());emit("Nat",n.clone());
 let kept=concrete_keep(b.clone());println!("concrete_keep|Bool|0|{}|{}",kept[&1],kept[&3]);
 let kept=concrete_natural_keep(n);println!("concrete_natural_keep|Nat|0|{}|{}",kept[&1],kept[&3]);
 println!("concrete_length|Bool|0|{}",concrete_length(&b));
 for n in [0,2] {println!("native_source_length|Bool|{n}|{}",native_source_length(n,&b));}
}
"#)]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let dumps = dumped(&dir, "parametric-map-carriers");
    let mut opts = options("map_carriers");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let checked = std::process::Command::new("lexlean")
        .args([
            "check",
            "src/Behavior.lex.tex",
            "--diagnostic-format",
            "json",
        ])
        .current_dir(&out)
        .output()
        .unwrap();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    for function in ["unavailable", "discard"] {
        assert!(
            residue_detail(&files, &format!("map_carriers::{function}")).is_some(),
            "{function} acquired unavailable semantics"
        );
    }
    let cache =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("parametric-map-carrier-verdicts.toml");
    let proof = uorust::mir::prove(
        &dir,
        &options("map_carriers"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    assert_eq!(proof.refused, 0, "{proof:?}");
    let decisions = verdicts(&cache);
    opts.mir = Some(mir_options(
        dumps,
        decisions.clone(),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    assert!(
        !decisions
            .rows
            .values()
            .any(|v| v.function == "map_carriers::concrete_length"),
        "the source generic-call bridge did not compose"
    );
    let output = String::from_utf8(rust.stdout).unwrap();
    assert_eq!(output.lines().count(), 39);
    let mut vectors = String::new();
    let mut wrong = None;
    for (i, line) in output.lines().enumerate() {
        let p: Vec<_> = line.split('|').collect();
        let path = format!("map_carriers::{}", p[0]);
        let name = rows
            .iter()
            .find(|r| r["function"].as_str() == Some(&path))
            .and_then(|r| r["definition"].as_str())
            .unwrap_or_else(|| panic!("{path}: {:?}", residue_detail(&files, &path)))
            .strip_prefix("Behavior::")
            .unwrap();
        let (first, last) = if p[1] == "Bool" {
            ("false", "true")
        } else {
            ("8", "23")
        };
        let closed = p[0].starts_with("concrete_") || p[0] == "native_source_length";
        let entry = |key: &str, value: &str| {
            if closed {
                format!(
                    "(record TupleNat{} {{item0 := {key}, item1 := {value}}})",
                    p[1]
                )
            } else {
                format!("({key}, {value})")
            }
        };
        let entry_type = if closed {
            format!("TupleNat{}", p[1])
        } else {
            format!("(Nat * {})", p[1])
        };
        let list = |a: &str, b: &str| {
            format!(
                "(cons {} (cons {} (nil {entry_type})))",
                entry("1", a),
                entry("3", b)
            )
        };
        let input = list(first, last);
        let generic = if closed {
            String::new()
        } else if ["get", "source_get", "tree_get"].contains(&p[0]) {
            format!("[{}] ", p[1])
        } else {
            format!("[Nat, {}] ", p[1])
        };
        let prefix = if ["keep", "length", "get", "native_source_length"].contains(&p[0]) {
            format!("{} ", p[2])
        } else {
            String::new()
        };
        let (args, expected) = if ["keep", "concrete_keep", "concrete_natural_keep"].contains(&p[0])
        {
            (String::new(), list(p[3], p[4]))
        } else if ["get", "source_get", "tree_get"].contains(&p[0]) {
            (
                format!(" {}", p[3]),
                if p[4] == "none" {
                    format!("(ctor Option.none [{}])", p[1])
                } else {
                    format!("(ctor Option.some [{}] {})", p[1], p[4])
                },
            )
        } else {
            (String::new(), p[3].to_string())
        };
        let policy = decisions
            .rows
            .values()
            .find(|v| v.function == path)
            .and_then(|v| v.axioms.get(name))
            .cloned()
            .unwrap_or_default();
        let call = format!("({name} {generic}{prefix}{input}{args})");
        let statement = if closed && ["concrete_keep", "concrete_natural_keep"].contains(&p[0]) {
            let eq_value = |item: &str, value: &str| {
                if p[1] == "Bool" {
                    format!("(prim equal (project {item} item1) {value} : Bool)")
                } else {
                    format!("((project {item} item1) =? {value})")
                }
            };
            let tests = [
                "((project carrierFirst item0) =? 1)".to_string(),
                eq_value("carrierFirst", p[3]),
                "((project carrierSecond item0) =? 3)".to_string(),
                eq_value("carrierSecond", p[4]),
                "((prim length carrierTail : Nat) =? 0)".to_string(),
            ];
            let test = tests
                .into_iter()
                .reduce(|a, b| format!("({a} && {b})"))
                .unwrap();
            format!("((match {call} | List.nil => false | List.cons carrierFirst carrierRest => (match carrierRest | List.nil => false | List.cons carrierSecond carrierTail => {test})) = true)")
        } else {
            format!("({call} = {expected})")
        };
        let theorem = format!("theorem{{name: mapCarrierVector{i}, parameters: [], statement: {statement}, proof: decide{{}}, axioms: [{}]}}\n",policy.join(", "));
        if p[0] == "length" && wrong.is_none() {
            wrong = Some((theorem.clone(), theorem.replacen("= 2)", "= 3)", 1)));
        }
        vectors.push_str(&theorem);
    }
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{vectors}\\end{{semanticmodule}}"),
    );
    std::fs::write(out.join("src/Behavior.lex.tex"), &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let accepted = verify();
    assert!(
        accepted.status.success(),
        "{}{}",
        String::from_utf8_lossy(&accepted.stdout),
        String::from_utf8_lossy(&accepted.stderr)
    );
    let (good, bad) = wrong.unwrap();
    assert_ne!(good, bad);
    std::fs::write(
        out.join("src/Behavior.lex.tex"),
        body.replacen(&good, &bad, 1),
    )
    .unwrap();
    let rejected = verify();
    let diagnostic = String::from_utf8_lossy(&rejected.stdout);
    assert!(
        !rejected.status.success()
            && diagnostic.contains("LLV7002")
            && diagnostic.contains("is false"),
        "{diagnostic}"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn native_generic_bodies_reuse_source_dictionaries_sb_82() {
    let dir=scratch("native-source-dictionaries", &[
      ("Cargo.toml", "[package]\nname=\"dictionary_calls\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
      ("src/lib.rs",r#"
pub trait Read {fn read(&self)->u8;}
pub struct First {pub value:u8}
pub struct Second {pub value:u8}
impl Read for First {fn read(&self)->u8 {self.value}}
impl Read for Second {fn read(&self)->u8 {self.value.wrapping_add(1)}}
pub fn generic<T:Read>(x:&T)->u8 {let mut n=1u8;while n>0 {n-=1;}x.read()}
pub fn first(x:u8)->u8 {generic(&First{value:x})}
pub fn second(x:u8)->u8 {generic(&Second{value:x})}
"#),
      ("src/bin/vectors.rs",r#"
use dictionary_calls::*;
fn main(){for x in [0u8,7,254,255] {println!("first|{x}|{}",first(x));println!("second|{x}|{}",second(x));}}
"#),
    ]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let dumps = dumped(&dir, "native-source-dictionaries");
    let mut probe = options("dictionary_calls");
    probe.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &probe).unwrap();
    assert!(
        residue_detail(&proposed, "dictionary_calls::generic").is_none(),
        "{:?}",
        residue_detail(&proposed, "dictionary_calls::generic")
    );
    let cache = dir.join("verdicts.toml");
    uorust::mir::prove(
        &dir,
        &options("dictionary_calls"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    let mut opts = options("dictionary_calls");
    opts.mir = Some(mir_options(
        dumps,
        verdicts(&cache),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    let decisions = verdicts(&cache);
    let reference = String::from_utf8(rust.stdout).unwrap();
    assert_eq!(reference.lines().count(), 8);
    let mut vectors = String::new();
    for (i, line) in reference.lines().enumerate() {
        let fields: Vec<_> = line.split('|').collect();
        let path = format!("dictionary_calls::{}", fields[0]);
        let row = rows.iter().find(|r| r["function"].as_str() == Some(&path));
        assert!(row.is_some(), "{path}: {:?}", residue_detail(&files, &path));
        let name = row.unwrap()["definition"]
            .as_str()
            .unwrap()
            .strip_prefix("Behavior::")
            .unwrap();
        let policy = decisions
            .rows
            .values()
            .find(|v| v.function == path)
            .and_then(|v| v.axioms.get(name))
            .cloned()
            .unwrap_or_default();
        vectors.push_str(&format!("theorem{{name:dictionaryVector{i},parameters:[],statement:(({name} {}) = {}),proof:decide{{}},axioms:[{}]}}\n",fields[1],fields[2],policy.join(", ")));
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{vectors}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let checked = verify();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    let good = vectors
        .lines()
        .find(|line| line.contains("name:dictionaryVector2,"))
        .unwrap();
    let bad = good.replace(" = 7)", " = 8)");
    assert_ne!(good, bad);
    let wrong = body.replacen(good, &bad, 1);
    assert_ne!(wrong, body);
    std::fs::write(&file, wrong).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn native_dictionary_boundaries_fail_closed_sb_82() {
    let dir=scratch("native-dictionary-boundaries", &[
        ("Cargo.toml","[package]\nname=\"dictionary_boundaries\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs",r#"
pub trait Read {fn read(&self)->u8;}
pub fn exclusive<T:Read>(x:&mut T)->u8 {let mut n=1u8;while n>0 {n-=1;}x.read()}
pub fn uncaptured<T:Read>(x:&T)->u8 {let mut n=1u8;while n>0 {n-=1;}let f=||x.read();f()}
pub fn unavailable<T:std::hash::Hasher>(x:&T)->u64 {let mut n=1u8;while n>0 {n-=1;}x.finish()}
"#),
    ]);
    lock_offline(&dir);
    let dumps = dumped(&dir, "native-dictionary-boundaries");
    let mut opts = options("dictionary_boundaries");
    opts.mir = Some(mir_options(
        dumps,
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    for function in ["exclusive", "uncaptured", "unavailable"] {
        let path = format!("dictionary_boundaries::{function}");
        let detail = residue_detail(&files, &path)
            .unwrap_or_else(|| panic!("{path} acquired an unavailable dictionary interface"));
        assert!(detail.contains("dictionary"), "{path}: {detail}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn source_bound_type_flow_preserves_abstract_field_values_sb_64() {
    let dir = scratch(
        "source-type-flow",
        &[
            (
                "Cargo.toml",
                "[package]\nname=\"type_flow\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n",
            ),
            (
                "src/lib.rs",
                r#"
pub trait Service {fn run(&self)->bool;}
pub struct Holder {pub ready:bool,pub service:&'static dyn Service}
pub fn carried(mut n:u8,x:&Holder)->&'static dyn Service {while n>0 {n-=1;} x.service}
pub fn copied(mut n:u8,x:&Holder)->&'static dyn Service {while n>0 {n-=1;} let first=x.service;let second=first;second}
pub fn changed(mut n:u8,x:&mut Holder,new:&'static dyn Service)->bool {while n>0 {n-=1;} x.service=new;x.ready}
pub fn operation(mut n:u8,x:&Holder)->bool {while n>0 {n-=1;} x.service.run()}
pub struct Pair {pub left:&'static dyn Service,pub right:&'static dyn Service}
pub fn conflict(mut n:u8,x:&Pair,choose:bool)->&'static dyn Service {while n>0 {n-=1;} if choose {x.left} else {x.right}}
pub fn unanchored(mut n:u8,x:&'static dyn Service)->&'static dyn Service {while n>0 {n-=1;} x}
"#,
            ),
            (
                "src/bin/vectors.rs",
                r#"
use type_flow::*;
struct False;impl Service for False {fn run(&self)->bool {false}}
struct True;impl Service for True {fn run(&self)->bool {true}}
static FALSE:False=False;static TRUE:True=True;
fn service(value:bool)->&'static dyn Service {if value {&TRUE} else {&FALSE}}
fn main(){for n in [0,2] {for ready in [false,true] {for old in [false,true] {
let holder=Holder{ready,service:service(old)};
println!("carried|{n}|{ready}|{old}|false|{}",carried(n,&holder).run());
println!("copied|{n}|{ready}|{old}|false|{}",copied(n,&holder).run());
for new in [false,true] {
let mut holder=Holder{ready,service:service(old)};
let result=changed(n,&mut holder,service(new));
println!("changed|{n}|{ready}|{old}|{new}|({result}, ({ready}, {}))",holder.service.run());
let pair=Pair{left:service(old),right:service(new)};
println!("conflict|{n}|{ready}|{old}|{new}|{}",conflict(n,&pair,ready).run());
}}}}}
"#,
            ),
        ],
    );
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let reference = String::from_utf8(rust.stdout).unwrap();
    assert_eq!(reference.lines().count(), 48);
    let dumps = dumped(&dir, "source-type-flow");
    let mut opts = options("type_flow");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    for function in ["carried", "copied", "changed", "conflict"] {
        let path = format!("type_flow::{function}");
        assert!(
            text(&files, uorust::mir::CANDIDATES).contains(&format!("{path}\"")),
            "{path}: {:?}",
            residue_detail(&files, &path)
        );
    }
    for function in ["operation", "unanchored"] {
        let path = format!("type_flow::{function}");
        assert!(
            residue_detail(&files, &path).is_some(),
            "{path} acquired an unbound model"
        );
    }
    let cache = dir.join("verdicts.toml");
    let proof = uorust::mir::prove(
        &dir,
        &options("type_flow"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    assert_eq!(proof.refused, 0, "{proof:?}");
    let decisions = verdicts(&cache);
    opts.mir = Some(mir_options(
        dumps,
        decisions.clone(),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    let mut vectors = String::new();
    for (i, line) in reference.lines().enumerate() {
        let parts: Vec<_> = line.split('|').collect();
        let [function, n, ready, old, new, expected] = parts.as_slice() else {
            panic!("{line}")
        };
        let path = format!("type_flow::{function}");
        let name = rows
            .iter()
            .find(|r| r["function"].as_str() == Some(&path))
            .and_then(|r| r["definition"].as_str())
            .unwrap()
            .strip_prefix("Behavior::")
            .unwrap();
        let policy = decisions
            .rows
            .values()
            .find(|r| r.function == path)
            .and_then(|r| r.axioms.get(name))
            .cloned()
            .unwrap_or_default();
        let extra = if *function == "changed" {
            format!(" {new}")
        } else {
            String::new()
        };
        let call = if *function == "conflict" {
            format!("{name} [Bool] {n} ({old}, {new}) {ready}")
        } else {
            format!("{name} [Bool] {n} ({ready}, {old}){extra}")
        };
        vectors.push_str(&format!("theorem{{name: typeFlowVector{i}, parameters: [], statement: (({call}) = {expected}), proof: decide{{}}, axioms: [{}]}}\n",policy.join(", ")));
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{vectors}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let accepted = verify();
    assert!(
        accepted.status.success(),
        "{}{}",
        String::from_utf8_lossy(&accepted.stdout),
        String::from_utf8_lossy(&accepted.stderr)
    );
    let wrong = body.replacen("= false)", "= true)", 1);
    assert_ne!(wrong, body);
    std::fs::write(&file, wrong).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002"),
        "{}",
        String::from_utf8_lossy(&rejected.stdout)
    );
    std::fs::write(&file, &body).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

/// SB-65: the public compiler path specializes equal opaque source slots.
#[test]
fn compiler_type_equalities_specialize_source_frames_sb_65() {
    let dir = scratch("carrier-frames", &[
        ("Cargo.toml", "[package]\nname=\"carrier_frames\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs", r#"
pub trait Service {fn run(&self)->bool;}
pub struct Pair {pub left:&'static dyn Service,pub right:&'static dyn Service}
pub fn choose(mut n:u8,x:&Pair,right:bool)->&'static dyn Service {while n>0 {n-=1;} if right {x.right} else {x.left}}
pub fn unknown(mut n:u8,x:&Pair)->bool {while n>0 {n-=1;} x.left.run()}
"#),
    ]);
    lock_offline(&dir);
    let dumps = dumped(&dir, "carrier-frames");
    let mut opts = options("carrier_frames");
    opts.mir = Some(mir_options(
        dumps,
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        text(&files, uorust::mir::CANDIDATES).contains("carrier_frames::choose\""),
        "{:?}",
        residue_detail(&files, "carrier_frames::choose")
    );
    assert!(residue_detail(&files, "carrier_frames::unknown").is_some());
    std::fs::remove_dir_all(dir).unwrap();
}

/// SB-67: a standard source combinator transports the native signed ABI.
#[test]
fn compiler_parametric_source_calls_preserve_native_words_sb_67() {
    let dir=scratch("parametric-source-abi",&[
        ("Cargo.toml","[package]\nname=\"parametric_source\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs",r#"
pub fn negative(x:i8)->bool {let mut n=1u8;while n>0 {n-=1;} x<0}
pub fn mapped(mut n:u8,x:Option<i8>)->Option<bool> {while n>0 {n-=1;} x.map(negative)}
"#),
        ("src/bin/vectors.rs",r#"
use parametric_source::*;
fn main(){for n in [0,2] {for x in [None,Some(-128i8),Some(-1),Some(0),Some(1),Some(127)] {
 let raw=x.map(|v|v as u8);let out=mapped(n,x);
 println!("{n}|{}|{}",raw.map(|v|v.to_string()).unwrap_or("none".into()),out.map(|v|v.to_string()).unwrap_or("none".into()));
}}}
"#),
    ]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let reference = String::from_utf8(rust.stdout).unwrap();
    assert_eq!(reference.lines().count(), 12);
    let dumps = dumped(&dir, "parametric-source-abi");
    let mut opts = options("parametric_source");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        text(&files, uorust::mir::CANDIDATES).contains("parametric_source::mapped\""),
        "{:?}",
        residue_detail(&files, "parametric_source::mapped")
    );
    let cache = dir.join("verdicts.toml");
    let proof = uorust::mir::prove(
        &dir,
        &options("parametric_source"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    assert_eq!(proof.refused, 0, "{proof:?}");
    let decisions = verdicts(&cache);
    opts.mir = Some(mir_options(
        dumps,
        decisions.clone(),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    let name = rows
        .iter()
        .find(|r| r["function"].as_str() == Some("parametric_source::mapped"))
        .and_then(|r| r["definition"].as_str())
        .unwrap()
        .strip_prefix("Behavior::")
        .unwrap();
    let policy = decisions
        .rows
        .values()
        .find(|r| r.function == "parametric_source::mapped")
        .and_then(|r| r.axioms.get(name))
        .cloned()
        .unwrap_or_default();
    let mut vectors = String::new();
    for (i, line) in reference.lines().enumerate() {
        let parts: Vec<_> = line.split('|').collect();
        let [n, input, expected] = parts.as_slice() else {
            panic!("{line}")
        };
        let input = if *input == "none" {
            "(ctor Option.none [Nat])".into()
        } else {
            format!("(ctor Option.some [Nat] {input})")
        };
        let expected = if *expected == "none" {
            "(ctor Option.none [Bool])".into()
        } else {
            format!("(ctor Option.some [Bool] {expected})")
        };
        vectors.push_str(&format!("theorem{{name:parametricVector{i},parameters:[],statement:(({name} {n} {input}) = {expected}),proof:decide{{}},axioms:[{}]}}\n",policy.join(", ")));
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{vectors}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let accepted = verify();
    assert!(
        accepted.status.success(),
        "{}{}",
        String::from_utf8_lossy(&accepted.stdout),
        String::from_utf8_lossy(&accepted.stderr)
    );
    let wrong = body.replacen(
        "(ctor Option.some [Bool] true))",
        "(ctor Option.some [Bool] false))",
        1,
    );
    assert_ne!(wrong, body);
    std::fs::write(&file, wrong).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002"),
        "{}",
        String::from_utf8_lossy(&rejected.stdout)
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn native_constructor_function_items_reuse_schema_kernels_sb_81() {
    let dir=scratch("constructor-function-items", &[
      ("Cargo.toml", "[package]\nname=\"constructor_calls\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
      ("src/lib.rs",r#"
pub enum Packet { Value(u8) }
pub fn packet(x:Option<u8>)->u8 {
 let mut n=1u8;while n>0 {n-=1;}
 match x.map(Packet::Value) {Some(Packet::Value(y))=>y,None=>0}
}
pub fn option(x:Option<u8>)->u8 {
 let mut n=1u8;while n>0 {n-=1;}
 match x.map(Some) {Some(Some(y))=>y,_=>0}
}
pub fn result(x:Option<u8>)->u8 {
 let mut n=1u8;while n>0 {n-=1;}
 match x.map(Result::<u8,bool>::Ok) {Some(Ok(y))=>y,_=>0}
}
"#),
      ("src/bin/vectors.rs", r#"
use constructor_calls::*;
fn main(){for x in [None,Some(0u8),Some(7),Some(255)] {
 let input=match x {None=>"(ctor Option.none [Nat])".into(),Some(y)=>format!("(ctor Option.some [Nat] {y})")};
 for (name,value) in [("packet",packet(x)),("option",option(x)),("result",result(x))] {println!("{name}|{input}|{value}");}
}}
"#),
    ]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let dumps = dumped(&dir, "constructor-function-items");
    let mut probe = options("constructor_calls");
    probe.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &probe).unwrap();
    for function in ["packet", "option", "result"] {
        let path = format!("constructor_calls::{function}");
        assert!(
            residue_detail(&proposed, &path).is_none(),
            "{path}: {:?}",
            residue_detail(&proposed, &path)
        );
    }
    let cache = dir.join("verdicts.toml");
    uorust::mir::prove(
        &dir,
        &options("constructor_calls"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    let mut opts = options("constructor_calls");
    opts.mir = Some(mir_options(
        dumps,
        verdicts(&cache),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    let decisions = verdicts(&cache);
    let reference = String::from_utf8(rust.stdout).unwrap();
    assert_eq!(reference.lines().count(), 12);
    let mut vectors = String::new();
    for (i, line) in reference.lines().enumerate() {
        let fields: Vec<_> = line.split('|').collect();
        let path = format!("constructor_calls::{}", fields[0]);
        let row = rows.iter().find(|r| r["function"].as_str() == Some(&path));
        assert!(row.is_some(), "{path}: {:?}", residue_detail(&files, &path));
        let name = row.unwrap()["definition"]
            .as_str()
            .unwrap()
            .strip_prefix("Behavior::")
            .unwrap();
        let policy = decisions
            .rows
            .values()
            .find(|v| v.function == path)
            .and_then(|v| v.axioms.get(name))
            .cloned()
            .unwrap_or_default();
        vectors.push_str(&format!("theorem{{name:constructorVector{i},parameters:[],statement:(({name} {}) = {}),proof:decide{{}},axioms:[{}]}}\n",fields[1],fields[2],policy.join(", ")));
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{vectors}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let checked = verify();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    let good = vectors
        .lines()
        .find(|line| line.contains("name:constructorVector6,"))
        .unwrap();
    let bad = good.replace(" = 7)", " = 8)");
    assert_ne!(good, bad);
    let wrong = body.replacen(good, &bad, 1);
    assert_ne!(wrong, body);
    std::fs::write(&file, wrong).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// SB-50: native constants import admitted source definitions, never guessed values.
/// The crate declares two targets whose `usize` widths differ, so
/// `size_of::<usize>()` has no one meaning; a workspace that declares none
/// is laid out by its captured target alone (SB-72), where it has one.
#[test]
fn compiler_constants_reuse_source_dependencies_sb_50() {
    let dir = scratch("source-constant-dependencies", &[
        ("Cargo.toml", "[package]\nname=\"constant_models\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("rust-toolchain.toml", "[toolchain]\nchannel = \"1.97.1\"\ntargets = [\"x86_64-unknown-linux-gnu\", \"wasm32-unknown-unknown\"]\n"),
        ("src/lib.rs", r#"
pub mod left { pub const VALUE:u32=7; }
pub mod right { pub const VALUE:u32=19; }
pub const FLAG:bool=true;
pub const SIGNED:i64=-3;
pub const UNAVAILABLE:usize=std::mem::size_of::<usize>();
pub fn left_value(mut n:u8)->u32 {while n>0 {n-=1;}left::VALUE}
pub fn right_value(mut n:u8)->u32 {while n>0 {n-=1;}right::VALUE}
pub fn flag(mut n:u8)->bool {while n>0 {n-=1;}FLAG}
pub fn signed(mut n:u8)->i64 {while n>0 {n-=1;}SIGNED}
pub fn unavailable(mut n:u8)->usize {while n>0 {n-=1;}UNAVAILABLE}
"#),
        ("src/bin/vectors.rs", r#"
use constant_models::*;
fn main(){for n in [0,1,3,255] {
println!("left_value|{n}|{}",left_value(n));
println!("right_value|{n}|{}",right_value(n));
println!("flag|{n}|{}",flag(n));
}}
"#),
    ]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let dumps = dumped(&dir, "source-constant-dependencies");
    let mut opts = options("constant_models");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &opts).unwrap();
    for f in ["left_value", "right_value", "flag"] {
        let path = format!("constant_models::{f}");
        assert!(
            residue_detail(&proposed, &path).is_none(),
            "{path}: {:?}",
            residue_detail(&proposed, &path)
        );
    }
    for f in ["signed", "unavailable"] {
        assert!(
            residue_detail(&proposed, &format!("constant_models::{f}")).is_some(),
            "{f} acquired an unavailable constant meaning"
        );
    }
    let cache = dir.join("verdicts.toml");
    let proof = uorust::mir::prove(
        &dir,
        &options("constant_models"),
        &dumps,
        &cache,
        &dir.join("trial"),
        3,
    )
    .unwrap();
    assert_eq!(proof.refused, 0, "{proof:?}");
    let decisions = verdicts(&cache);
    opts.mir = Some(mir_options(
        dumps,
        decisions.clone(),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    let mut vectors = String::new();
    let mut wrong = None;
    for (i, line) in String::from_utf8(rust.stdout).unwrap().lines().enumerate() {
        let p: Vec<_> = line.split('|').collect();
        let path = format!("constant_models::{}", p[0]);
        let name = rows
            .iter()
            .find(|r| r["function"].as_str() == Some(&path))
            .and_then(|r| r["definition"].as_str())
            .unwrap_or_else(|| panic!("{path}: {:?}", residue_detail(&files, &path)))
            .strip_prefix("Behavior::")
            .unwrap();
        let policy = decisions
            .rows
            .values()
            .find(|v| v.function == path)
            .and_then(|v| v.axioms.get(name))
            .cloned()
            .unwrap_or_default();
        let theorem=format!("theorem{{name: constantVector{i}, parameters: [], statement: (({name} {}) = {}), proof: decide{{}}, axioms: [{}]}}\n",p[1],p[2],policy.join(", "));
        if p[0] == "left_value" && wrong.is_none() {
            wrong = Some((theorem.clone(), theorem.replacen("= 7)", "= 8)", 1)));
        }
        vectors.push_str(&theorem);
    }
    assert_eq!(vectors.lines().count(), 12);
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{vectors}\\end{{semanticmodule}}"),
    );
    std::fs::write(out.join("src/Behavior.lex.tex"), &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let accepted = verify();
    assert!(
        accepted.status.success(),
        "{}{}",
        String::from_utf8_lossy(&accepted.stdout),
        String::from_utf8_lossy(&accepted.stderr)
    );
    let (good, bad) = wrong.unwrap();
    assert_ne!(good, bad);
    std::fs::write(
        out.join("src/Behavior.lex.tex"),
        body.replacen(&good, &bad, 1),
    )
    .unwrap();
    let rejected = verify();
    let diagnostic = String::from_utf8_lossy(&rejected.stdout);
    assert!(
        !rejected.status.success()
            && diagnostic.contains("LLV7002")
            && diagnostic.contains("is false"),
        "{diagnostic}"
    );
    let source_path = dir.join("src/lib.rs");
    let original = std::fs::read_to_string(&source_path).unwrap();
    let changed = original.replacen("VALUE:u32=7", "VALUE:u32=8", 1);
    assert_ne!(original, changed);
    std::fs::write(&source_path, changed).unwrap();
    assert!(
        matches!(uorust::project_workspace(&dir, &opts), Err(UorustError::Tool(message)) if message.contains("source, configuration or pinned compiler binding mismatch")),
        "changed source must reject the previous compiler capture"
    );
    opts.mir.as_mut().unwrap().dumps = dumped(&dir, "source-constant-dependencies-changed");
    let stale = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        residue_detail(&stale, "constant_models::left_value").is_some(),
        "a changed initializer reused its previous native decision"
    );
    assert!(
        residue_detail(&stale, "constant_models::right_value").is_none(),
        "an unrelated constant invalidated an intact rooted decision"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// SB-69: a closure's native callback must precede its auxiliary definition.
#[test]
fn compiler_callback_dependencies_precede_native_auxiliaries_sb_69() {
    let dir=scratch("callback-declaration-order",&[
        ("Cargo.toml","[package]\nname=\"callback_order\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs",r#"
pub enum Choice {Left(u8),Right(u8)}
pub fn is_right(x:&Choice)->bool {let mut n=1u8;while n>0 {n-=1;} matches!(x,Choice::Right(_))}
pub fn filtered(mut n:u8,x:Option<Choice>)->Option<Choice> {while n>0 {n-=1;} x.filter(|x|!is_right(x))}
"#),
    ]);
    lock_offline(&dir);
    let dumps = dumped(&dir, "callback-declaration-order");
    let mut opts = options("callback_order");
    opts.mir = Some(mir_options(
        dumps,
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    assert!(
        text(&files, uorust::mir::CANDIDATES).contains("callback_order::filtered\""),
        "{:?}",
        residue_detail(&files, "callback_order::filtered")
    );
    let checked = std::process::Command::new("lexlean")
        .args([
            "check",
            "src/Behavior.lex.tex",
            "--diagnostic-format",
            "json",
        ])
        .current_dir(&out)
        .output()
        .unwrap();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn source_owned_constant_namespaces_preserve_values_sb_75() {
    let dir=scratch("source-owned-constants", &[
      ("Cargo.toml", "[package]\nname=\"owned_constants\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
      ("src/lib.rs",r#"
pub struct Token { pub value:u8 }
impl Token {
 pub const VALUE:u8=7;
 pub const INSTANCE:Self=Self {value:7};
}
pub struct Other;
impl Other {
 #[cfg(any())]
 pub const VALUE:u8=23;
 #[cfg(all())]
 pub const VALUE:u8=19;
}
pub fn read(x:u8)->u8 {
 let mut n=1u8;while n>0 {n-=1;}
 if x==0 {Token::INSTANCE.value} else {Other::VALUE}
}
"#),
      ("src/bin/vectors.rs", r#"fn main(){for x in [0u8,1,255] {println!("{x}|{}",owned_constants::read(x));}}"#),
    ]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let dumps = dumped(&dir, "source-owned-constants");
    let cache = dir.join("verdicts.toml");
    uorust::mir::prove(
        &dir,
        &options("owned_constants"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    let mut opts = options("owned_constants");
    opts.mir = Some(mir_options(
        dumps,
        verdicts(&cache),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    let row = rows
        .iter()
        .find(|r| r["function"].as_str() == Some("owned_constants::read"));
    assert!(
        row.is_some(),
        "{:?}",
        residue_detail(&files, "owned_constants::read")
    );
    let name = row.unwrap()["definition"]
        .as_str()
        .unwrap()
        .strip_prefix("Behavior::")
        .unwrap();
    let decisions = verdicts(&cache);
    let policy = decisions
        .rows
        .values()
        .find(|v| v.function == "owned_constants::read")
        .and_then(|v| v.axioms.get(name))
        .cloned()
        .unwrap_or_default();
    let mut vectors = String::new();
    for (i, line) in String::from_utf8(rust.stdout).unwrap().lines().enumerate() {
        let (arg, value) = line.split_once('|').unwrap();
        vectors.push_str(&format!("theorem{{name:ownedConstantVector{i},parameters:[],statement:(({name} {arg}) = {value}),proof:decide{{}},axioms:[{}]}}\n",policy.join(", ")));
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{vectors}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let checked = verify();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    let wrong = body.replacen(" = 19)", " = 18)", 1);
    assert_ne!(wrong, body);
    std::fs::write(&file, wrong).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// The candidates of a trial listing: (function, kappa, digest).
fn listed_candidates(listing: &str) -> Vec<(String, String, String)> {
    let doc: toml::Value = toml::from_str(listing).expect("the listing parses");
    doc.get("candidate")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .map(|row| {
            let field = |name: &str| row[name].as_str().expect(name).to_string();
            (field("function"), field("kappa"), field("digest"))
        })
        .collect()
}

/// SB-30 (source UE-52): a native digest is one versioned scheme, and a
/// decision of another scheme admits nothing.
#[test]
fn native_digests_are_versioned_and_legacy_decisions_never_admit_sb_30() {
    use uorust::mir::verdict::{digest_version, Decision, DIGEST_SCHEME};
    use uorust::mir::Trial;
    let trial = walk(Default::default(), Trial::All);
    let candidates = listed_candidates(&text(&trial, uorust::mir::CANDIDATES));
    assert!(!candidates.is_empty());
    for (function, _, digest) in &candidates {
        assert!(
            digest.starts_with(&format!("{DIGEST_SCHEME}:")) && digest_version(digest) == 2,
            "{function}: {digest}"
        );
    }
    // Planning twice gives the same digests: the context is canonical.
    let again = walk(Default::default(), Trial::All);
    assert_eq!(
        candidates,
        listed_candidates(&text(&again, uorust::mir::CANDIDATES))
    );
    // The canonical fixture has migrated to the current scheme. Its
    // retained historical rows are the original legacy verifier evidence.
    // Exercise those exact observations in isolation, never downgrade the
    // current fixture or reinterpret a current proof as legacy evidence.
    let committed = verdicts(&mir_fixture().join("lift-verdicts.toml"));
    let original = std::fs::read_to_string(mir_fixture().join("lift-verdicts.toml")).expect("text");
    assert_eq!(
        committed.to_text(),
        original,
        "reading changed the evidence"
    );
    let mut legacy_register = uorust::mir::verdict::Verdicts::default();
    for (key, row) in &committed.history {
        if digest_version(&row.digest) == 1 {
            assert!(
                legacy_register
                    .rows
                    .insert(key.clone(), row.clone())
                    .is_none(),
                "ambiguous legacy evidence for {key}"
            );
        }
    }
    assert!(!legacy_register.rows.is_empty());
    for function in ["walk::capped_sum", "walk::distinct", "walk::count"] {
        assert!(legacy_register
            .rows
            .values()
            .any(|v| v.function == function));
    }
    let legacy = walk(legacy_register.clone(), Trial::Off);
    for function in ["walk::capped_sum", "walk::distinct", "walk::count"] {
        assert!(
            !lifted_functions(&legacy).contains(&function.to_string()),
            "{function} reused a legacy decision"
        );
        assert_eq!(
            residue_detail(&legacy, function).as_deref(),
            Some("mir::Verdict: a translation the verifier has not decided yet"),
            "{function}"
        );
    }
    // A decision of the current digest admits, and deciding the function
    // again keeps the legacy decision as history.
    let (function, kappa, digest) = candidates
        .iter()
        .find(|(f, _, _)| f == "walk::capped_sum")
        .expect("capped_sum is a candidate")
        .clone();
    let mut current = legacy_register;
    current.retire(&std::collections::BTreeMap::from([(
        kappa.as_str(),
        digest.as_str(),
    )]));
    assert!(current.history.iter().any(|(k, v)| *k == kappa
        && digest_version(&v.digest) == 1
        && v.status == Decision::Proved));
    current.rows.insert(
        kappa,
        uorust::mir::verdict::Verdict {
            model_context_sha256: None,
            function,
            digest,
            status: Decision::Proved,
            axioms: Default::default(),
        },
    );
    let admitted = walk(current.clone(), Trial::Off);
    assert!(lifted_functions(&admitted).contains(&"walk::capped_sum".to_string()));
    let text = current.to_text();
    assert!(text.contains("[[superseded]]"));
    assert_eq!(
        uorust::mir::verdict::Verdicts::parse(Path::new("v.toml"), &text).expect("parses"),
        current
    );
}

/// SB-30 (source UE-52): a digest binds the callee a native translation
/// calls and the shared source, and nothing else moves it.
#[test]
fn native_digests_bind_callees_and_shared_context_sb_30() {
    let project = |name: &str, source: &str| {
        let dir = scratch(name, &[
            ("Cargo.toml", "[package]\nname = \"digest_context\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n"),
            ("src/lib.rs", source),
        ]);
        let lock = std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(&dir)
            .output()
            .expect("lock");
        assert!(lock.status.success());
        let mut opts = options("digest_context");
        opts.mir = Some(mir_options(
            dumped(&dir, name),
            Default::default(),
            uorust::mir::Trial::All,
        ));
        let files = uorust::project_workspace(&dir, &opts).expect("projects");
        std::fs::remove_dir_all(dir).expect("cleanup");
        listed_candidates(&text(&files, uorust::mir::CANDIDATES))
    };
    let digest_of = |rows: &[(String, String, String)], function: &str| {
        rows.iter()
            .find(|(f, _, _)| f == function)
            .unwrap_or_else(|| panic!("{function} is not a candidate: {rows:?}"))
            .2
            .clone()
    };
    let caller = "pub fn caller(mut n: u8, x: bool) -> bool { while n > 0 { n -= 1; } flag(x) }\n";
    let first = project(
        "digest-context-a",
        &format!("pub fn flag(x: bool) -> bool {{ x }}\n{caller}"),
    );
    let same = project(
        "digest-context-b",
        &format!("pub fn flag(x: bool) -> bool {{ x }}\n{caller}"),
    );
    let callee = project(
        "digest-context-c",
        &format!("pub fn flag(x: bool) -> bool {{ !x }}\n{caller}"),
    );
    let shared = project(
        "digest-context-d",
        &format!(
            "pub fn flag(x: bool) -> bool {{ x }}\npub fn unrelated() -> u8 {{ 7 }}\n{caller}"
        ),
    );
    let name = "digest_context::caller";
    // The same inputs, the same digest, in another directory.
    assert_eq!(digest_of(&first, name), digest_of(&same, name));
    // A changed source callee invalidates its caller's decision.
    assert_ne!(digest_of(&first, name), digest_of(&callee, name));
    // The shared source is bound too: invalidation is coarse by design.
    assert_ne!(digest_of(&first, name), digest_of(&shared, name));
}

/// SB-31 (source UE-53): unrelated source assertions do not belong to a
/// native trial's proof closure. Needs the SDK (`lexlean`).
#[test]
fn native_trials_keep_only_reachable_obligations_sb_31() {
    let dir = scratch("native-proof-closure", &[
        ("Cargo.toml", "[package]\nname = \"proof_closure\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n"),
        ("src/lib.rs", "pub fn pass(mut n: u8, x: bool) -> bool { while n > 0 { n -= 1; } x }\npub fn overflow(mut n: u8, x: u8) -> u8 { while n > 0 { n -= 1; } x + 1 }\npub fn unrelated() -> bool { false }\n#[test] fn unrelated_claim() { assert!(unrelated()); }\n"),
    ]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock");
    assert!(lock.status.success());
    let dumps = dumped(&dir, "native-proof-closure");
    let register = dir.join("verdicts.toml");
    let trial = dir.join("trial");
    let summary = uorust::mir::prove(
        &dir,
        &options("proof_closure"),
        &dumps,
        &register,
        &trial,
        2,
    )
    .expect("actual scoped decisions");
    assert_eq!((summary.proved, summary.refused), (1, 1));
    let scoped =
        std::fs::read_to_string(trial.join("src/Behavior.lex.tex")).expect("actual proof input");
    assert!(!scoped.contains("unrelated"));
    let mut opts = options("proof_closure");
    opts.mir = Some(mir_options(
        dumps,
        verdicts(&register),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).expect("full projection");
    assert!(text(&files, "src/Behavior.lex.tex").contains("unrelated"));
    let out = dir.join("full");
    uorust::write(&out, &files).expect("full project");
    let full = std::process::Command::new("lexlean")
        .args([
            "verify",
            "src/Behavior.lex.tex",
            "--diagnostic-format",
            "json",
        ])
        .current_dir(&out)
        .output()
        .expect("full acceptance remains required");
    assert!(!full.status.success() && String::from_utf8_lossy(&full.stdout).contains("unrelated"));
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-46: actual SDK decisions retain their original evidence across
/// unrelated source changes, but not a changed reachable definition.
#[test]
fn native_rooted_proof_reuses_only_the_reached_model_sb_46() {
    let source = "pub fn helper(x: bool) -> bool { x }\npub fn caller(mut n: u8, x: bool) -> bool { while n > 0 { n -= 1; } helper(x) }\n";
    let dir = scratch("rooted-reuse-actual", &[
        ("Cargo.toml", "[package]\nname = \"rooted_reuse\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n"),
        ("src/lib.rs", source),
    ]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .expect("lock");
    assert!(lock.status.success());
    let register = dir.join("verdicts.toml");
    let trial = dir.join("trial");
    let opts = options("rooted_reuse");
    let dumps = dumped(&dir, "rooted-reuse-actual");
    let first =
        uorust::mir::prove(&dir, &opts, &dumps, &register, &trial, 2).expect("first SDK proof");
    assert_eq!(first.proved, 1);
    assert!(first.runs > 0);
    let before = verdicts(&register);
    let (key, original) = before
        .rows
        .iter()
        .find(|(_, v)| v.function == "rooted_reuse::caller")
        .expect("caller verdict");
    assert!(
        original.model_context_sha256.is_some(),
        "actual rooted binding"
    );
    let replay =
        uorust::mir::prove(&dir, &opts, &dumps, &register, &trial, 2).expect("unchanged replay");
    assert_eq!(replay.runs, 0);
    assert_eq!(verdicts(&register), before);
    // A wrong binding cannot admit even when the original full digest agrees.
    let mut planted = before.clone();
    planted.rows.get_mut(key).unwrap().model_context_sha256 = Some("f".repeat(64));
    let mut projection = opts.clone();
    projection.mir = Some(mir_options(dumps.clone(), planted, uorust::mir::Trial::Off));
    let files = uorust::project_workspace(&dir, &projection).expect("refused planted decision");
    assert!(!lifted_functions(&files).contains(&"rooted_reuse::caller".to_string()));
    std::fs::write(
        dir.join("src/lib.rs"),
        format!("{source}pub fn unrelated(x: bool) -> bool {{ !x }}\n"),
    )
    .unwrap();
    let dumps = dumped(&dir, "rooted-reuse-unrelated");
    let replay =
        uorust::mir::prove(&dir, &opts, &dumps, &register, &trial, 2).expect("unrelated replay");
    assert_eq!(replay.runs, 0, "unrelated source is not new proof work");
    assert_eq!(verdicts(&register), before);
    std::fs::write(
        dir.join("src/lib.rs"),
        source.replace(
            "helper(x: bool) -> bool { x }",
            "helper(x: bool) -> bool { !x }",
        ),
    )
    .unwrap();
    let dumps = dumped(&dir, "rooted-reuse-reached");
    let changed = uorust::mir::prove(&dir, &opts, &dumps, &register, &trial, 2)
        .expect("changed reached proof");
    assert!(changed.runs > 0);
    let after = verdicts(&register);
    assert!(after.history.iter().any(|(k, v)| k == key && v == original));
    assert_ne!(
        after.rows[key].model_context_sha256,
        original.model_context_sha256
    );
    std::fs::remove_dir_all(dir).expect("cleanup");
}

/// SB-73: an explicit outcome qualification does not change the ordinary
/// candidate identity or the normal-return frontier, even after refusal.
#[test]
fn outcome_qualification_is_separate_from_normal_admission_sb_73() {
    use uorust::mir::{
        verdict::{Decision, Verdict, Verdicts},
        Trial,
    };
    let dir = scratch("outcome-qualification-boundary", &[
        ("Cargo.toml", "[package]\nname = \"outcome_boundary\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n"),
        ("src/lib.rs", "pub fn guard(mut n: u8, x: u8) -> u8 { while n > 0 { n -= 1; } x + 1 }\n"),
    ]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(lock.status.success());
    let dumps = dumped(&dir, "outcome-qualification-boundary");
    let mut opts = options("outcome_boundary");
    opts.mir = Some(mir_options(dumps.clone(), Verdicts::default(), Trial::All));
    let all = uorust::project_workspace(&dir, &opts).unwrap();
    let listing = text(&all, uorust::mir::CANDIDATES);
    assert!(!listing.contains("[[outcome_candidate]]"));
    let (function, key, digest) = listed_candidates(&listing)
        .into_iter()
        .find(|(f, _, _)| f == "outcome_boundary::guard")
        .expect("original native question");
    let mut register = Verdicts::default();
    register.rows.insert(
        key.clone(),
        Verdict {
            function: function.clone(),
            digest,
            model_context_sha256: None,
            status: Decision::Refused("planted normal-only refusal".into()),
            axioms: BTreeMap::new(),
        },
    );
    let before = register.to_text();
    let register_path = dir.join("verdicts.toml");
    std::fs::write(&register_path, &before).unwrap();
    let project = |trial| {
        let mut opts = opts.clone();
        opts.mir = Some(mir_options(dumps.clone(), register.clone(), trial));
        uorust::project_workspace(&dir, &opts).unwrap()
    };
    let ordinary = project(Trial::All);
    assert!(!text(&ordinary, uorust::mir::CANDIDATES).contains("[[outcome_candidate]]"));
    assert!(!lifted_functions(&ordinary).contains(&function));
    let wrong = project(Trial::Outcome("f".repeat(64)));
    assert!(!text(&wrong, uorust::mir::CANDIDATES).contains("[[outcome_candidate]]"));
    let selected = project(Trial::Outcome(key.clone()));
    assert!(!lifted_functions(&selected).contains(&function));
    let doc: toml::Value = toml::from_str(&text(&selected, uorust::mir::CANDIDATES)).unwrap();
    let candidates = doc["outcome_candidate"]
        .as_array()
        .expect("explicit outcome candidate");
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0]["source_kappa"].as_str(), Some(key.as_str()));
    let computed = candidates[0]["outcome_input"].as_str().unwrap();
    let equivalence = candidates[0]["equivalence_input"].as_str().unwrap();
    assert!(computed.contains("Result.error") && !computed.contains("nativeEquivalent"));
    assert!(equivalence.contains("nativeEquivalent"));
    assert!(selected
        .get("src/Behavior.lex.tex")
        .is_none_or(|v| !String::from_utf8_lossy(v).contains("nativeOutcome")));
    assert_eq!(std::fs::read_to_string(&register_path).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn native_workspace_float_formats_preserve_bits_and_root_shadow_sb_25() {
    for (name, source, accepted, refused) in [
        (
            "float_workspace",
            r#"
pub fn transport(mut n:u8,x:f32)->f32 {while n>0 {n-=1;} x}
pub fn bits(mut n:u8,x:f64)->u64 {while n>0 {n-=1;} x.to_bits()}
pub fn rebuild(mut n:u8,x:u64)->f64 {while n>0 {n-=1;} f64::from_bits(x)}
pub fn arithmetic(mut n:u8,x:f64,y:f64)->f64 {while n>0 {n-=1;} (x+y).abs()}
pub fn negative_zero(mut n:u8)->u64 {while n>0 {n-=1;} (-0.0f64).to_bits()}
pub fn finite(mut n:u8,x:f64)->bool {while n>0 {n-=1;} x.is_finite()}
pub fn unsupported(mut n:u8,x:f64)->f64 {while n>0 {n-=1;} x.sin()}
"#,
            &[
                "transport",
                "bits",
                "rebuild",
                "arithmetic",
                "negative_zero",
                "finite",
            ][..],
            &["unsupported"][..],
        ),
        (
            "float_shadow",
            r#"
#[allow(non_camel_case_types)] pub struct f64 {pub flag:bool}
pub fn transport(mut n:u8,x:f64)->bool {while n>0 {n-=1;} x.flag}
"#,
            &["transport"][..],
            &[][..],
        ),
    ] {
        let manifest = format!(
            "[package]\nname=\"{name}\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"
        );
        let dir = scratch(
            name,
            &[("Cargo.toml", manifest.as_str()), ("src/lib.rs", source)],
        );
        let lock = std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(&dir)
            .output()
            .expect("lock");
        assert!(lock.status.success());
        let mut opts = options(name);
        opts.mir = Some(mir_options(
            dumped(&dir, name),
            Default::default(),
            uorust::mir::Trial::All,
        ));
        let files = uorust::project_workspace(&dir, &opts).expect("float projection");
        let listing = text(&files, uorust::mir::CANDIDATES);
        for function in accepted {
            assert!(
                listing.contains(&format!("{name}::{function}\"")),
                "{listing}"
            );
        }
        for function in refused {
            assert!(
                !listing.contains(&format!("{name}::{function}\"")),
                "{listing}"
            );
        }
        let out = dir.join("projection");
        uorust::write(&out, &files).expect("write projection");
        let checked = std::process::Command::new("lexlean")
            .args([
                "check",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .expect("pinned SDK");
        assert!(
            checked.status.success(),
            "{}",
            String::from_utf8_lossy(&checked.stdout)
        );
        std::fs::remove_dir_all(dir).expect("cleanup");
    }
}

#[test]
fn locked_word_constructor_source_projection_sb_29() {
    let dir = scratch("locked-word-constructor", &[
        ("Cargo.toml", "[package]\nname=\"word_candidate\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n[dependencies]\nnum-bigint=\"=0.4.8\"\n"),
        ("src/lib.rs", "use num_bigint::BigInt;\npub fn from_word(x: u128) -> BigInt { BigInt::from(x) }\npub fn untyped() -> BigInt { BigInt::from(1) }\n"),
    ]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        lock.status.success(),
        "{}",
        String::from_utf8_lossy(&lock.stderr)
    );
    let files = project(&dir, "word_candidate");
    let lifted = frontier_rows(&files, "lifted");
    assert!(lifted
        .iter()
        .any(|r| r["function"].as_str() == Some("word_candidate::from_word")));
    assert!(!lifted
        .iter()
        .any(|r| r["function"].as_str() == Some("word_candidate::untyped")));
    let body = text(&files, "src/Behavior.lex.tex");
    assert!(body.contains("Prelude::wordToInteger 128"), "{body}");
    let prelude = text(&files, "src/Prelude.lex.tex");
    assert!(prelude.contains("name: wordToInteger"), "{prelude}");
    let path = dir.join("Cargo.lock");
    let original = std::fs::read_to_string(&path).unwrap();
    let checksum = "c89e69e7e0f03bea5ef08013795c25018e101932225a656383bd384495ecc367";
    assert!(original.contains(checksum));
    std::fs::write(&path, original.replace(checksum, &"0".repeat(64))).unwrap();
    assert!(!frontier_rows(&project(&dir, "word_candidate"), "lifted")
        .iter()
        .any(|r| r["function"].as_str() == Some("word_candidate::from_word")));
    std::fs::write(&path, original).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn root_workspace_annotations_share_alias_substitution_sc_01() {
    let dir = scratch("root-alias-annotations", &[
        ("Cargo.toml", "[package]\nname=\"root_alias_annotations\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs", "type Word = u16;\ntype Chain<T> = Option<T>;\npub fn nested(value: Chain<Word>) -> Chain<Word> { let local: Chain<Word> = value; local }\n"),
    ]);
    let files = project(&dir, "root_alias_annotations");
    assert!(frontier_rows(&files, "lifted")
        .iter()
        .any(|r| r["function"].as_str() == Some("root_alias_annotations::nested")));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn native_library_schemas_reuse_compiler_declarations_sb_83() {
    check_native_library_schema_vectors(false);
}

#[test]
fn native_record_schemas_precede_source_carriers_sb_90() {
    check_native_library_schema_vectors(true);
}

fn check_native_library_schema_vectors(unsigned: bool) {
    let label = if unsigned {
        "native-source-carrier-schemas"
    } else {
        "native-library-schemas"
    };
    let dir=scratch(label, &[
      ("Cargo.toml", "[package]\nname=\"library_schemas\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
      ("src/lib.rs",r#"
pub fn read(a:i32,b:i32,end:bool)->u32 {
 let mut n=1u8;while n>0 {n-=1;}
 let range=a..b;
 if end {range.end as u32} else {range.start as u32}
}
"#),
      ("src/bin/vectors.rs",r#"
fn main(){for (a,b) in [(i32::MIN,i32::MAX),(-7,3),(0,0),(12345,-67890)] {for end in [false,true] {println!("{} {} {end}|{}",a as u32,b as u32,library_schemas::read(a,b,end));}}}
"#),
    ]);
    if unsigned {
        for file in ["src/lib.rs", "src/bin/vectors.rs"] {
            let path = dir.join(file);
            let source = std::fs::read_to_string(&path).unwrap();
            let updated = source
                .replace("i32", "u32")
                .replace("(-7,3)", "(7,3)")
                .replace("-67890", "67890")
                .replace(" as u32", "");
            assert_ne!(source, updated);
            std::fs::write(path, updated).unwrap();
        }
    }
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let dumps = dumped(&dir, label);
    let mut probe = options("library_schemas");
    probe.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &probe).unwrap();
    assert!(
        residue_detail(&proposed, "library_schemas::read").is_none(),
        "{:?}",
        residue_detail(&proposed, "library_schemas::read")
    );
    let cache = dir.join("verdicts.toml");
    uorust::mir::prove(
        &dir,
        &options("library_schemas"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    let mut opts = options("library_schemas");
    opts.mir = Some(mir_options(
        dumps,
        verdicts(&cache),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    let row = rows
        .iter()
        .find(|r| r["function"].as_str() == Some("library_schemas::read"));
    assert!(
        row.is_some(),
        "{:?}",
        residue_detail(&files, "library_schemas::read")
    );
    let name = row.unwrap()["definition"]
        .as_str()
        .unwrap()
        .strip_prefix("Behavior::")
        .unwrap();
    let decisions = verdicts(&cache);
    let policy = decisions
        .rows
        .values()
        .find(|v| v.function == "library_schemas::read")
        .and_then(|v| v.axioms.get(name))
        .cloned()
        .unwrap_or_default();
    let mut vectors = String::new();
    for (i, line) in String::from_utf8(rust.stdout).unwrap().lines().enumerate() {
        let (arg, value) = line.split_once('|').unwrap();
        vectors.push_str(&format!("theorem{{name:librarySchemaVector{i},parameters:[],statement:(({name} {arg}) = {value}),proof:decide{{}},axioms:[{}]}}\n",policy.join(", ")));
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{vectors}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let checked = verify();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    let good = vectors
        .lines()
        .find(|line| line.contains("name:librarySchemaVector0,"))
        .unwrap();
    let bad = if unsigned {
        good.replace(" = 0)", " = 1)")
    } else {
        good.replace(" = 2147483648)", " = 2147483649)")
    };
    assert_ne!(good, bad);
    let wrong = body.replacen(good, &bad, 1);
    assert_ne!(wrong, body);
    std::fs::write(&file, wrong).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn native_library_bodies_reuse_compiler_graph_sb_84() {
    let dir=scratch("native-library-bodies", &[
      ("Cargo.toml", "[package]\nname=\"library_bodies\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
      ("src/lib.rs",r#"
pub fn read(a:i32,b:i32,end:bool)->u32 {
 let mut n=1u8;while n>0 {n-=1;}
 let range=a..b;
 if end {range.is_empty() as u32} else {a.midpoint(b) as u32}
}
"#),
      ("src/bin/vectors.rs",r#"
fn main(){for (a,b) in [(i32::MIN,i32::MAX),(-7,3),(0,0),(12345,-67890)] {for end in [false,true] {println!("{} {} {end}|{}",a as u32,b as u32,library_bodies::read(a,b,end));}}}
"#),
    ]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let dumps = dumped(&dir, "native-library-bodies");
    let mut probe = options("library_bodies");
    probe.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &probe).unwrap();
    assert!(
        residue_detail(&proposed, "library_bodies::read").is_none(),
        "{:?}",
        residue_detail(&proposed, "library_bodies::read")
    );
    let cache = dir.join("verdicts.toml");
    uorust::mir::prove(
        &dir,
        &options("library_bodies"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    let mut opts = options("library_bodies");
    opts.mir = Some(mir_options(
        dumps,
        verdicts(&cache),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    let row = rows
        .iter()
        .find(|r| r["function"].as_str() == Some("library_bodies::read"));
    assert!(
        row.is_some(),
        "{:?}",
        residue_detail(&files, "library_bodies::read")
    );
    let name = row.unwrap()["definition"]
        .as_str()
        .unwrap()
        .strip_prefix("Behavior::")
        .unwrap();
    let decisions = verdicts(&cache);
    let policy = decisions
        .rows
        .values()
        .find(|v| v.function == "library_bodies::read")
        .and_then(|v| v.axioms.get(name))
        .cloned()
        .unwrap_or_default();
    let module = text(&files, "src/Behavior.lex.tex");
    let definition = module
        .split("definition{")
        .find(|block| block.contains(&format!("name: {name},")))
        .expect("lifted definition");
    assert!(definition.contains("result: Nat,"));
    assert!(
        module.contains("compilerLibrary"),
        "the captured graph must actually supply a definition"
    );
    let mut vectors = String::new();
    for (i, line) in String::from_utf8(rust.stdout).unwrap().lines().enumerate() {
        let (arg, value) = line.split_once('|').unwrap();
        let observed = format!("({name} {arg})");
        vectors.push_str(&format!("theorem{{name:libraryBodyVector{i},parameters:[],statement:({observed} = {value}),proof:decide{{}},axioms:[{}]}}\n",policy.join(", ")));
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{vectors}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let checked = verify();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    let good = vectors
        .lines()
        .find(|line| line.contains("name:libraryBodyVector0,"))
        .unwrap();
    let bad = good.replace(" = 0)", " = 1)");
    assert_ne!(good, bad);
    let wrong = body.replacen(good, &bad, 1);
    assert_ne!(wrong, body);
    std::fs::write(&file, wrong).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn native_library_effects_reach_only_explicit_outcome_trial_sb_84() {
    use uorust::mir::{verdict::Verdicts, Trial};
    let dir = scratch("library-effects", &[
        ("Cargo.toml", "[package]\nname=\"library_effects\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs", r#"
pub fn leaf(a:i32,b:i32)->u32 {
 let mut n=1u8;while n>0 {n=n.wrapping_sub(1);}
 a.midpoint(b) as u32
}
pub fn relay(a:i32,b:i32)->u32 {
 let mut n=1u8;while n>0 {n=n.wrapping_sub(1);}
 leaf(a,b)
}
"#),
    ]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(lock.status.success());
    let dumps = dumped(&dir, "library-effects");
    let project = |trial| {
        let mut opts = options("library_effects");
        opts.mir = Some(mir_options(dumps.clone(), Verdicts::default(), trial));
        uorust::project_workspace(&dir, &opts).unwrap()
    };
    let all = project(Trial::All);
    let listing = text(&all, uorust::mir::CANDIDATES);
    assert!(!listing.contains("[[outcome_candidate]]"));
    let candidates = listed_candidates(&listing);
    assert!(text(&all, "src/Behavior.lex.tex").contains("compilerLibrary"));
    let wrong = project(Trial::Outcome("f".repeat(64)));
    assert!(!text(&wrong, uorust::mir::CANDIDATES).contains("[[outcome_candidate]]"));
    for function in ["library_effects::leaf", "library_effects::relay"] {
        let (_, key, digest) = candidates
            .iter()
            .find(|(f, _, _)| f == function)
            .unwrap_or_else(|| panic!("{function}: {:?}", residue_detail(&all, function)));
        let selected = project(Trial::Outcome(key.clone()));
        let doc: toml::Value = toml::from_str(&text(&selected, uorust::mir::CANDIDATES)).unwrap();
        let rows = doc["outcome_candidate"]
            .as_array()
            .expect("identity-bound library outcome candidate");
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row["source_kappa"].as_str(), Some(key.as_str()));
        assert_eq!(row["original_digest"].as_str(), Some(digest.as_str()));
        let computed = row["outcome_input"].as_str().unwrap();
        assert!(computed.contains("compilerLibrary") && computed.contains("Result.error"));
        assert!(!computed.contains("nativeEquivalent"));
        if function.ends_with("::relay") {
            assert!(computed.contains("nativeProviderOutcome"));
        }
        assert!(row["equivalence_input"]
            .as_str()
            .unwrap()
            .contains("nativeEquivalent"));
        assert!(!lifted_functions(&selected).contains(&function.to_string()));
        assert!(selected
            .get("src/Behavior.lex.tex")
            .is_none_or(|v| !String::from_utf8_lossy(v).contains("nativeOutcome")));
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn native_optimized_library_bodies_preserve_borrowed_records_sb_85() {
    let dir=scratch("native-optimized-library", &[
      ("Cargo.toml", "[package]\nname=\"optimized_library\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
      ("src/lib.rs",r#"
pub struct Record {word:i32, flag:bool}
pub fn read(a:i32,b:i32,end:bool)->u32 {
 let mut n=1u8;while n>0 {n-=1;}
 let mut current=Record{word:a,flag:end};
 let previous=std::mem::replace(&mut current,Record{word:b,flag:!end});
 if previous.flag==end && current.flag!=end {
  if end {previous.word as u32} else {current.word as u32}
 }else{0}
}
"#),
      ("src/bin/vectors.rs",r#"
fn main(){for (a,b) in [(i32::MIN,i32::MAX),(-7,3),(0,0),(12345,-67890)] {for end in [false,true] {println!("{} {} {end}|{}",a as u32,b as u32,optimized_library::read(a,b,end));}}}
"#),
    ]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let dumps = dumped(&dir, "native-optimized-library");
    let mut probe = options("optimized_library");
    probe.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &probe).unwrap();
    assert!(
        residue_detail(&proposed, "optimized_library::read").is_none(),
        "{:?}",
        residue_detail(&proposed, "optimized_library::read")
    );
    let cache = dir.join("verdicts.toml");
    uorust::mir::prove(
        &dir,
        &options("optimized_library"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    let mut opts = options("optimized_library");
    opts.mir = Some(mir_options(
        dumps,
        verdicts(&cache),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    let row = rows
        .iter()
        .find(|r| r["function"].as_str() == Some("optimized_library::read"));
    assert!(
        row.is_some(),
        "{:?}",
        residue_detail(&files, "optimized_library::read")
    );
    let name = row.unwrap()["definition"]
        .as_str()
        .unwrap()
        .strip_prefix("Behavior::")
        .unwrap();
    let decisions = verdicts(&cache);
    let policy = decisions
        .rows
        .values()
        .find(|v| v.function == "optimized_library::read")
        .and_then(|v| v.axioms.get(name))
        .cloned()
        .unwrap_or_default();
    let module = text(&files, "src/Behavior.lex.tex");
    let definition = module
        .split("definition{")
        .find(|block| block.contains(&format!("name: {name},")))
        .expect("lifted definition");
    assert!(definition.contains("result: Nat,"));
    assert!(
        module.contains("compilerLibrary"),
        "must exercise optimized compiler dependency"
    );
    let mut vectors = String::new();
    for (i, line) in String::from_utf8(rust.stdout).unwrap().lines().enumerate() {
        let (arg, value) = line.split_once('|').unwrap();
        let observed = format!("({name} {arg})");
        vectors.push_str(&format!("theorem{{name:optimizedLibraryVector{i},parameters:[],statement:({observed} = {value}),proof:decide{{}},axioms:[{}]}}\n",policy.join(", ")));
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{vectors}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let checked = verify();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    let good = vectors
        .lines()
        .find(|line| line.contains("name:optimizedLibraryVector0,"))
        .unwrap();
    let bad = good.replace(" = 2147483647)", " = 2147483646)");
    assert_ne!(good, bad);
    let wrong = body.replacen(good, &bad, 1);
    assert_ne!(wrong, body);
    std::fs::write(&file, wrong).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn retained_library_capture_supplies_native_dependencies_sb_95() {
    let dir=scratch("captured-library",&[
        ("Cargo.toml","[package]\nname=\"captured_library\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs","pub fn empty()->Vec<u8>{let mut n=1u8;while n>0 {n-=1;} Vec::default()}\npub fn length()->usize {let mut n=1u8;while n>0 {n-=1;} empty().len()}\n"),
        ("src/bin/vectors.rs","fn main(){println!(\"{}\",captured_library::length());}"),
    ]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let expected = String::from_utf8(rust.stdout).unwrap();
    assert_eq!(expected.trim(), "0");
    let dumps = dumped(&dir, "captured-library");
    let mut opts = options("captured_library");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        frontier_rows(&files, "lifted")
            .iter()
            .any(|r| r["function"].as_str() == Some("captured_library::empty")),
        "{:?}",
        residue_detail(&files, "captured_library::empty")
    );
    let cache = dir.join("verdicts.toml");
    let proved = uorust::mir::prove(
        &dir,
        &options("captured_library"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    assert_eq!(proved.refused, 0, "{proved:?}");
    let decisions = verdicts(&cache);
    opts.mir = Some(mir_options(
        dumps,
        decisions.clone(),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        text(&files, "src/Behavior.lex.tex").contains("compilerLibrary"),
        "retained body must be imported"
    );
    let rows = frontier_rows(&files, "lifted");
    let model = rows
        .iter()
        .find(|r| r["function"].as_str() == Some("captured_library::length"))
        .and_then(|r| r["definition"].as_str())
        .unwrap()
        .strip_prefix("Behavior::")
        .unwrap();
    let policy = decisions
        .rows
        .values()
        .find_map(|r| r.axioms.get(model))
        .cloned()
        .unwrap_or_default();
    let observation=format!("theorem{{name:capturedLibraryObservation,parameters:[],statement:(({model}) = {}),proof:decide{{}},axioms:[{}]}}\n",expected.trim(),policy.join(", "));
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{observation}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let checked = verify();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    let wrong = body.replace(" = 0)", " = 1)");
    assert_ne!(body, wrong);
    std::fs::write(&file, wrong).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn canonical_compiler_records_preserve_native_observations_sb_91() {
    let dir = scratch("canonical-compiler-records", &[
        ("Cargo.toml", "[package]\nname=\"canonical_records\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs", "pub fn reverse(a:u32,b:u32)->std::iter::Rev<std::ops::Range<u32>> { let mut n=1u8; while n>0 {n-=1;} (a..b).rev() }\n"),
        ("src/bin/vectors.rs", "fn main(){for (a,b) in [(0,0),(0,1),(5,9),(100,87),(u32::MAX-3,u32::MAX)] { println!(\"{a} {b}|{}\",canonical_records::reverse(a,b).count()); }}\n"),
    ]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let dumps = dumped(&dir, "canonical-compiler-records");
    let mut opts = options("canonical_records");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let proposed = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        residue_detail(&proposed, "canonical_records::reverse").is_none(),
        "{:?}",
        residue_detail(&proposed, "canonical_records::reverse")
    );
    let cache = dir.join("verdicts.toml");
    uorust::mir::prove(
        &dir,
        &options("canonical_records"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    opts.mir = Some(mir_options(
        dumps,
        verdicts(&cache),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    let row = rows
        .iter()
        .find(|r| r["function"].as_str() == Some("canonical_records::reverse"))
        .unwrap_or_else(|| panic!("{:?}", residue_detail(&files, "canonical_records::reverse")));
    let name = row["definition"]
        .as_str()
        .unwrap()
        .strip_prefix("Behavior::")
        .unwrap();
    let decisions = verdicts(&cache);
    let policy = decisions
        .rows
        .get(row["kappa"].as_str().unwrap())
        .and_then(|r| r.axioms.get(name))
        .cloned()
        .unwrap_or_default();
    let mut vectors = String::new();
    for (i, line) in String::from_utf8(rust.stdout).unwrap().lines().enumerate() {
        let (args, value) = line.split_once('|').unwrap();
        let range = format!("(project ({name} {args}) iter)");
        vectors.push_str(&format!("theorem{{name:canonicalRecordVector{i},parameters:[],statement:((prim subtract (project {range} endValue) (project {range} start) : Nat) = {value}),proof:decide{{}},axioms:[{}]}}\n", policy.join(", ")));
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{vectors}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let checked = verify();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    let good = vectors
        .lines()
        .find(|line| line.contains("name:canonicalRecordVector0,"))
        .unwrap();
    let bad = good.replace(" = 0)", " = 1)");
    assert_ne!(good, bad);
    std::fs::write(&file, body.replacen(good, &bad, 1)).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002")
    );
    if let Some(export) = std::env::var_os("UORUST_TEST_OUTPUT_VERDICTS") {
        std::fs::copy(&cache, export).unwrap();
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compiler_normalization_preserves_caller_interfaces_sb_97() {
    let dir = scratch("compiler-caller-interface", &[
        ("Cargo.toml", "[package]\nname=\"compiler_caller_interface\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs", "pub fn exchange(value:&mut Vec<String>,next:Vec<String>)->Vec<String>{let mut n=1u8;while n>0 {n-=1;} std::mem::replace(value,next)}\n"),
        ("src/bin/vectors.rs", "fn main(){let mut value=vec![String::from(\"before\")];let old=compiler_caller_interface::exchange(&mut value,vec![String::from(\"after\"),String::from(\"more\")]);println!(\"{}|{}\",old.join(\",\"),value.join(\",\"));}"),
    ]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let expected = String::from_utf8(rust.stdout).unwrap();
    assert_eq!(expected.trim(), "before|after,more");
    let dumps = dumped(&dir, "compiler-caller-interface");
    let mut opts = options("compiler_caller_interface");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        frontier_rows(&files, "lifted")
            .iter()
            .any(|r| r["function"].as_str() == Some("compiler_caller_interface::exchange")),
        "{:?}",
        residue_detail(&files, "compiler_caller_interface::exchange")
    );
    let cache = dir.join("verdicts.toml");
    let proved = uorust::mir::prove(
        &dir,
        &options("compiler_caller_interface"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    assert_eq!(proved.refused, 0, "{proved:?}");
    let decisions = verdicts(&cache);
    opts.mir = Some(mir_options(
        dumps,
        decisions.clone(),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    let model = rows
        .iter()
        .find(|r| r["function"].as_str() == Some("compiler_caller_interface::exchange"))
        .and_then(|r| r["definition"].as_str())
        .unwrap()
        .strip_prefix("Behavior::")
        .unwrap();
    let policy = decisions
        .rows
        .values()
        .find_map(|r| r.axioms.get(model))
        .cloned()
        .unwrap_or_default();
    let list = |text: &str| {
        text.split(',')
            .rev()
            .fold("(nil String)".to_string(), |tail, value| {
                format!("(cons {value:?} {tail})")
            })
    };
    let result = format!("({model} {} {})", list("before"), list("after,more"));
    let mut observations = String::new();
    for (index, values) in expected.trim().split('|').enumerate() {
        observations.push_str(&format!("theorem{{name:callerInterfaceObservation{index},parameters:[],statement:((project {result} item{index}) = {}),proof:decide{{}},axioms:[{}]}}\n",list(values),policy.join(", ")));
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{observations}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let checked = verify();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    let wrong = body.replacen(
        &format!(" = {})", list("before")),
        &format!(" = {})", list("wrong")),
        1,
    );
    assert_ne!(body, wrong);
    std::fs::write(&file, wrong).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn imported_borrowed_results_preserve_caller_state_sb_98() {
    let dir = scratch("compiler-borrow-backward", &[
        ("Cargo.toml", "[package]\nname=\"compiler_borrow_backward\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs", "pub fn update(value:&mut (u8,u16),next:u16){let mut n=1u8;while n>0 {n-=1;} std::convert::identity(value).1=next;}\n"),
        ("src/bin/vectors.rs", "fn main(){for (a,b,n) in [(3u8,5u16,11u16),(0,65535,0),(255,0,65535)] {let mut value=(a,b);compiler_borrow_backward::update(&mut value,n);println!(\"{a}|{b}|{n}|{}|{}\",value.0,value.1);}}"),
    ]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let expected = String::from_utf8(rust.stdout).unwrap();
    let dumps = dumped(&dir, "compiler-borrow-backward");
    let mut opts = options("compiler_borrow_backward");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        frontier_rows(&files, "lifted")
            .iter()
            .any(|r| r["function"].as_str() == Some("compiler_borrow_backward::update")),
        "{:?}",
        residue_detail(&files, "compiler_borrow_backward::update")
    );
    let cache = dir.join("verdicts.toml");
    let proved = uorust::mir::prove(
        &dir,
        &options("compiler_borrow_backward"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    assert_eq!(proved.refused, 0, "{proved:?}");
    let decisions = verdicts(&cache);
    opts.mir = Some(mir_options(
        dumps,
        decisions.clone(),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let module = text(&files, "src/Behavior.lex.tex");
    assert!(
        module.contains("compilerLibrary") && module.contains("Back"),
        "must exercise imported backward kernel"
    );
    let rows = frontier_rows(&files, "lifted");
    let model = rows
        .iter()
        .find(|r| r["function"].as_str() == Some("compiler_borrow_backward::update"))
        .and_then(|r| r["definition"].as_str())
        .unwrap()
        .strip_prefix("Behavior::")
        .unwrap();
    let policy = decisions
        .rows
        .values()
        .find_map(|r| r.axioms.get(model))
        .cloned()
        .unwrap_or_default();
    let mut observations = String::new();
    for (i, line) in expected.lines().enumerate() {
        let values = line
            .split('|')
            .map(|v| v.parse::<u32>().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(values.len(), 5);
        let term = format!(
            "(project ({model} (record TupleNatNat {{item0 := {}, item1 := {}}}) {}) item1)",
            values[0], values[1], values[2]
        );
        for field in 0..2 {
            observations.push_str(&format!("theorem{{name:borrowedState{i}Field{field},parameters:[],statement:((project {term} item{field}) = {}),proof:decide{{}},axioms:[{}]}}\n", values[field+3], policy.join(", ")));
        }
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{observations}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let checked = verify();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    let wrong = body.replacen(" = 11)", " = 12)", 1);
    assert_ne!(body, wrong);
    std::fs::write(&file, wrong).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn imported_generic_wrappers_keep_consumer_dispatch_sb_99() {
    let dir=scratch("imported-consumer-dispatch",&[
        ("Cargo.toml","[package]\nname=\"imported_consumer_dispatch\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs","pub struct Token {pub value:String,pub tag:u8}\nimpl From<String> for Token {fn from(value:String)->Self {Self {value,tag:1}}}\nimpl From<&str> for Token {fn from(_: &str)->Self {Self {value:String::new(),tag:2}}}\npub mod foreign {pub trait From<T>{fn from(value:T)->super::Token;}}\nimpl foreign::From<String> for Token {fn from(_:String)->Self {Self {value:String::new(),tag:3}}}\npub fn wrap(value:String)->Token {let mut n=1u8;while n>0 {n-=1;} value.into()}\n"),
        ("src/bin/vectors.rs","fn main(){for input in [\"\",\"hello\",\"日本語\"] {let result=imported_consumer_dispatch::wrap(input.to_owned());println!(\"{input}|{}|{}\",result.value,result.tag);}}"),
    ]);
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let expected = String::from_utf8(rust.stdout).unwrap();
    let dumps = dumped(&dir, "imported-consumer-dispatch");
    let mut opts = options("imported_consumer_dispatch");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        frontier_rows(&files, "lifted")
            .iter()
            .any(|r| r["function"].as_str() == Some("imported_consumer_dispatch::wrap")),
        "{:?}",
        residue_detail(&files, "imported_consumer_dispatch::wrap")
    );
    let cache = dir.join("verdicts.toml");
    let proved = uorust::mir::prove(
        &dir,
        &options("imported_consumer_dispatch"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    assert_eq!(proved.refused, 0, "{proved:?}");
    let decisions = verdicts(&cache);
    opts.mir = Some(mir_options(
        dumps,
        decisions.clone(),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        text(&files, "src/Behavior.lex.tex").contains("compilerLibrary"),
        "must exercise compiler import"
    );
    let rows = frontier_rows(&files, "lifted");
    let model = rows
        .iter()
        .find(|r| r["function"].as_str() == Some("imported_consumer_dispatch::wrap"))
        .and_then(|r| r["definition"].as_str())
        .unwrap()
        .strip_prefix("Behavior::")
        .unwrap();
    let policy = decisions
        .rows
        .values()
        .find_map(|r| r.axioms.get(model))
        .cloned()
        .unwrap_or_default();
    let mut observations = String::new();
    for (i, line) in expected.lines().enumerate() {
        let parts = line.split('|').collect::<Vec<_>>();
        assert_eq!(parts.len(), 3);
        let term = format!("({model} {:?})", parts[0]);
        observations.push_str(&format!("theorem{{name:consumerPayload{i},parameters:[],statement:((project {term} value) = {:?}),proof:decide{{}},axioms:[{}]}}\n",parts[1],policy.join(", ")));
        observations.push_str(&format!("theorem{{name:consumerProvider{i},parameters:[],statement:((project {term} tag) = {}),proof:decide{{}},axioms:[{}]}}\n",parts[2],policy.join(", ")));
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{observations}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let checked = verify();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    let target = observations
        .lines()
        .find(|line| line.contains("name:consumerProvider0,"))
        .expect("provider observation");
    let plant = target.replacen(" = 1)", " = 2)", 1);
    assert_ne!(target, plant);
    let wrong = body.replacen(target, &plant, 1);
    assert_ne!(body, wrong);
    std::fs::write(&file, wrong).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn primitive_trait_provider_uses_compiler_ownership_sc_08() {
    let dir = scratch("scalar-compiler-provider", &[
        ("Cargo.toml", "[package]\nname=\"scalar_provider\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs", "pub fn get_seed(flag:bool,input:u64)->u64 {let mut value=<u64 as std::default::Default>::default(); if flag {value=input;} value}\n")
    ]);
    lock_offline(&dir);
    let dump = dumped(&dir, "scalar-compiler-provider");
    // The primary compiler body itself contains the qualified trait call.
    let index = dump.join("lib-scalar_provider/residue-mir/pairs.json");
    if index.exists() {
        std::fs::remove_file(index).unwrap();
    }
    let mut opts = options("scalar_provider");
    opts.mir = Some(mir_options(
        dump.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let listing = text(&files, uorust::mir::CANDIDATES);
    assert!(
        listing.contains("scalar_provider::get_seed") && listing.contains("compilerLibrary"),
        "primary compiler body did not bind the standard trait provider"
    );
    let proof = uorust::mir::prove(
        &dir,
        &options("scalar_provider"),
        &dump,
        &dir.join("verdicts.toml"),
        &dir.join("trial"),
        4,
    )
    .unwrap();
    assert_eq!((proof.proved, proof.refused), (1, 0), "{proof:?}");
    let cache = verdicts(&dir.join("verdicts.toml"));
    opts.mir = Some(mir_options(dump, cache, uorust::mir::Trial::Off));
    let admitted = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(frontier_rows(&admitted, "lifted")
        .iter()
        .any(|row| row["function"].as_str() == Some("scalar_provider::get_seed")));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compiler_constants_reuse_complete_factory_capture_sc_02() {
    let dir = scratch("compiler-constant-closure", &[
        ("Cargo.toml", "[package]\nname=\"compiler_constant_closure\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs", "#![feature(sized_type_properties)]\npub fn float_property(mut n:u8)->bool {while n>0 {n-=1;} <f64 as core::mem::SizedTypeProperties>::IS_ZST}\npub fn unit_property(mut n:u8)->bool {while n>0 {n-=1;} <() as core::mem::SizedTypeProperties>::IS_ZST}\n"),
    ]);
    let vectors = dir.join("src/bin/vectors.rs");
    std::fs::create_dir_all(vectors.parent().unwrap()).unwrap();
    std::fs::write(&vectors,"fn main(){for n in [0u8,1,7] {println!(\"{n}|{}|{}\",compiler_constant_closure::float_property(n),compiler_constant_closure::unit_property(n));}}\n").unwrap();
    let rust = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .env("RUSTC_BOOTSTRAP", "1")
        .output()
        .unwrap();
    assert!(
        rust.status.success(),
        "{}",
        String::from_utf8_lossy(&rust.stderr)
    );
    let expected = String::from_utf8(rust.stdout).unwrap();
    let dumps = dumped(&dir, "compiler-constant-closure");
    let mut opts = options("compiler_constant_closure");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    for name in ["float_property", "unit_property"] {
        let function = format!("compiler_constant_closure::{name}");
        assert!(
            frontier_rows(&files, "lifted")
                .iter()
                .any(|r| r["function"].as_str() == Some(&function)),
            "{function}: {:?}",
            residue_detail(&files, &function)
        );
    }
    let cache = dir.join("verdicts.toml");
    let proved = uorust::mir::prove(
        &dir,
        &options("compiler_constant_closure"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    assert_eq!((proved.proved, proved.refused), (2, 0), "{proved:?}");
    let decisions = verdicts(&cache);
    opts.mir = Some(mir_options(
        dumps,
        decisions.clone(),
        uorust::mir::Trial::Off,
    ));
    let files = uorust::project_workspace(&dir, &opts).unwrap();
    let rows = frontier_rows(&files, "lifted");
    let mut observations = String::new();
    for (i, line) in expected.lines().enumerate() {
        let parts: Vec<_> = line.split('|').collect();
        for (j, function) in ["float_property", "unit_property"].iter().enumerate() {
            let path = format!("compiler_constant_closure::{function}");
            let model = rows
                .iter()
                .find(|r| r["function"].as_str() == Some(&path))
                .unwrap()["definition"]
                .as_str()
                .unwrap()
                .strip_prefix("Behavior::")
                .unwrap();
            let policy = decisions
                .rows
                .values()
                .find(|r| r.function == path)
                .and_then(|r| r.axioms.get(model))
                .cloned()
                .unwrap_or_default();
            observations.push_str(&format!("theorem{{name:constantObservation{i}{j},parameters:[],statement:(({model} {}) = {}),proof:decide{{}},axioms:[{}]}}\n",parts[0],parts[j+1],policy.join(", ")));
        }
    }
    let out = dir.join("projection");
    uorust::write(&out, &files).unwrap();
    let body = text(&files, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{observations}\\end{{semanticmodule}}"),
    );
    let file = out.join("src/Behavior.lex.tex");
    std::fs::write(&file, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let checked = verify();
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
    let target = observations
        .lines()
        .find(|line| line.contains("name:constantObservation00,"))
        .unwrap();
    let plant = target.replacen(" = false)", " = true)", 1);
    assert_ne!(target, plant);
    let wrong = body.replacen(target, &plant, 1);
    assert_ne!(body, wrong);
    std::fs::write(&file, wrong).unwrap();
    let rejected = verify();
    assert!(
        !rejected.status.success() && String::from_utf8_lossy(&rejected.stdout).contains("LLV7002")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn exact_proof_residue_selects_compiler_representation_sc_07() {
    use uorust::mir::verdict::{Decision, Verdict, Verdicts};
    let dir = scratch("compiler-proof-residue", &[
        ("Cargo.toml", "[package]\nname=\"proof_pair\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[workspace]\n"),
        ("src/lib.rs", "pub fn choose(mut x:u32)->u32 { let a=3u32; if a==0 {x=!x;} x }\n"),
        (".cargo/config.toml","[build]\nrustflags=[\"-Zmir-opt-level=4\"]\n")
    ]);
    lock_offline(&dir);
    let dump = dumped(&dir, "proof-pair");
    let candidate = |register: Verdicts| {
        let mut opts = options("proof_pair");
        opts.mir = Some(mir_options(dump.clone(), register, uorust::mir::Trial::All));
        let files = uorust::project_workspace(&dir, &opts).unwrap();
        text(&files, uorust::mir::CANDIDATES)
            .parse::<toml::Table>()
            .unwrap()["candidate"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["function"].as_str() == Some("proof_pair::choose"))
            .expect("native function in the compiler register")
            .clone()
    };
    let primary = candidate(Verdicts::default());
    let kappa = primary["kappa"].as_str().unwrap();
    let refused = Verdict {
        function: "proof_pair::choose".into(),
        digest: primary["digest"].as_str().unwrap().into(),
        model_context_sha256: Some(
            primary["planned_model_context_sha256"]
                .as_str()
                .unwrap()
                .into(),
        ),
        status: Decision::Refused("planted SDK refusal".into()),
        axioms: Default::default(),
    };
    let mut cache = Verdicts::default();
    cache.rows.insert(kappa.into(), refused.clone());
    let recovered = candidate(cache.clone());
    assert_ne!(
        recovered["planned_model_context_sha256"], primary["planned_model_context_sha256"],
        "refused model remained selected"
    );
    assert!(recovered["primary_residue"]
        .as_str()
        .unwrap()
        .contains("planted SDK refusal"));
    assert_eq!(recovered["trial"].as_bool(), Some(true));
    assert_ne!(recovered["digest"], primary["digest"]);
    assert!(recovered["primary_mir_sha256"].as_str().is_some());
    assert!(recovered["runtime_mir_sha256"].as_str().is_some());
    let mut unrooted = cache.clone();
    unrooted.rows.get_mut(kappa).unwrap().model_context_sha256 = None;
    assert!(candidate(unrooted).get("primary_residue").is_none());
    let mut wrong_digest = cache.clone();
    let row = wrong_digest.rows.get_mut(kappa).unwrap();
    let (scheme, _) = row.digest.split_once(':').unwrap();
    row.digest = format!("{scheme}:{}", "a".repeat(64));
    assert!(candidate(wrong_digest).get("primary_residue").is_none());
    let mut wrong_owner = cache.clone();
    wrong_owner.rows.get_mut(kappa).unwrap().function = "proof_pair::other".into();
    assert_eq!(candidate(wrong_owner), primary);
    let mut conflicting = Verdicts::default();
    conflicting.history.push((kappa.into(), refused.clone()));
    let mut contradict = refused.clone();
    contradict.status = Decision::Proved;
    conflicting.history.push((kappa.into(), contradict));
    assert_eq!(candidate(conflicting), primary);
    let path = dir.join("verdicts.toml");
    std::fs::write(&path, cache.to_text()).unwrap();
    let proof = uorust::mir::prove(
        &dir,
        &options("proof_pair"),
        &dump,
        &path,
        &dir.join("trial"),
        4,
    )
    .unwrap();
    assert_eq!((proof.proved, proof.refused), (1, 0), "{proof:?}");
    let actual = verdicts(&path);
    assert_eq!(actual.rows[kappa].status, Decision::Proved);
    assert!(actual
        .history
        .iter()
        .any(|(key, row)| key == kappa && row == &refused));
    let mut opts = options("proof_pair");
    opts.mir = Some(mir_options(dump.clone(), actual, uorust::mir::Trial::Off));
    let final_files = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(frontier_rows(&final_files, "lifted")
        .iter()
        .any(|row| row["function"].as_str() == Some("proof_pair::choose")));
    cache.rows.get_mut(kappa).unwrap().model_context_sha256 = Some("0".repeat(64));
    assert_eq!(candidate(cache), primary);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compiler_revisits_foreign_source_fields_sc_13() {
    let dir = scratch("foreign-view", &[
        ("Cargo.toml", "[package]\nname='foreign_view'\nversion='0.1.0'\nedition='2021'\n[workspace]\n[dependencies]\nserde_json='=1.0.114'\n"),
        ("src/lib.rs", r#"
pub struct Holder {pub payload:serde_json::Error,pub ready:bool}
impl Holder {
    pub fn ready(&self)->bool {self.ready}
    pub fn foreign(&self)->bool {self.payload.is_io()}
}
"#),
    ]);
    lock_fetched(&dir);
    let dumps = dumped(&dir, "foreign-view");
    let mut opts = options("foreign_view");
    let source = uorust::project_workspace(&dir, &opts).unwrap();
    let foreign = frontier_rows(&source, "foreign");
    let row = |name: &str| format!("foreign_view::Holder::{name}");
    assert!(foreign
        .iter()
        .any(|r| r["function"].as_str() == Some(&row("ready"))));
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let trial = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(
        text(&trial, uorust::mir::CANDIDATES).contains(&row("ready")),
        "independent field has no native candidate"
    );
    let question = text(&trial, uorust::mir::CANDIDATES)
        .parse::<toml::Table>()
        .unwrap()["candidate"]
        .as_array()
        .unwrap()
        .iter()
        .find(|candidate| candidate["function"].as_str() == Some(row("ready").as_str()))
        .expect("exact native question")
        .clone();
    let original_foreign = foreign
        .iter()
        .find(|r| r["function"].as_str() == Some(row("ready").as_str()))
        .unwrap();
    let original_method = foreign
        .iter()
        .find(|r| r["function"].as_str() == Some(row("foreign").as_str()))
        .unwrap();
    let kappa = question["kappa"].as_str().unwrap();
    let digest = question["digest"].as_str().unwrap();
    let model = question["planned_model_context_sha256"].as_str().unwrap();
    let mut refused = uorust::mir::verdict::Verdicts::default();
    refused.rows.insert(
        kappa.into(),
        uorust::mir::verdict::Verdict {
            function: row("ready"),
            digest: digest.into(),
            model_context_sha256: Some(model.into()),
            status: uorust::mir::verdict::Decision::Refused("planted exact refusal".into()),
            axioms: Default::default(),
        },
    );
    let project_off = |register| {
        let mut opts = options("foreign_view");
        opts.mir = Some(mir_options(
            dumps.clone(),
            register,
            uorust::mir::Trial::Off,
        ));
        uorust::project_workspace(&dir, &opts).unwrap()
    };
    let assert_foreign = |files: &BTreeMap<String, Vec<u8>>| {
        let rows = frontier_rows(files, "foreign");
        assert!(rows.contains(original_foreign));
        assert!(rows.contains(original_method));
        assert!(!frontier_rows(files, "residue")
            .iter()
            .any(|r| r["function"].as_str() == Some(row("ready").as_str())
                || r["function"].as_str() == Some(row("foreign").as_str())));
        assert!(!frontier_rows(files, "lifted")
            .iter()
            .any(|r| r["function"].as_str() == Some(row("ready").as_str())
                || r["function"].as_str() == Some(row("foreign").as_str())));
    };
    assert_foreign(&project_off(Default::default()));
    assert_foreign(&project_off(refused.clone()));
    let mut unrooted = refused.clone();
    let v = unrooted.rows.get_mut(kappa).unwrap();
    v.status = uorust::mir::verdict::Decision::Proved;
    v.model_context_sha256 = None;
    assert_foreign(&project_off(unrooted));
    let mut stale = refused;
    let v = stale.rows.get_mut(kappa).unwrap();
    v.status = uorust::mir::verdict::Decision::Proved;
    v.model_context_sha256 = Some("0".repeat(64));
    assert_foreign(&project_off(stale));
    let cache = dir.join("verdicts.toml");
    let proof = uorust::mir::prove(
        &dir,
        &options("foreign_view"),
        &dumps,
        &cache,
        &dir.join("trial"),
        8,
    )
    .unwrap();
    assert_eq!(proof.refused, 0, "{proof:?}");
    assert!(proof.proved >= 1, "{proof:?}");
    assert_eq!(
        verdicts(&cache).rows[kappa].status,
        uorust::mir::verdict::Decision::Proved
    );
    opts.mir = Some(mir_options(
        dumps.clone(),
        verdicts(&cache),
        uorust::mir::Trial::Off,
    ));
    let accepted = uorust::project_workspace(&dir, &opts).unwrap();
    assert!(frontier_rows(&accepted, "lifted")
        .iter()
        .any(|r| r["function"].as_str() == Some(&row("ready"))));
    assert!(frontier_rows(&accepted, "foreign")
        .iter()
        .any(|r| r["function"].as_str() == Some(&row("foreign"))));
    let catalogue = dumps.join("compiler-definitions.toml");
    let bytes = std::fs::read(&catalogue).unwrap();
    std::fs::remove_file(&catalogue).unwrap();
    let without = project_off(verdicts(&cache));
    std::fs::write(&catalogue, bytes).unwrap();
    assert_foreign(&without);
    std::fs::remove_dir_all(dir).unwrap();
}

// Held SB-22: the requirement remains unregistered until qualification.
#[test]
fn packed_loop_state_preserves_payload_and_requires_sdk_proof() {
    let dir = scratch("sb22-held-packed-state", &[
        ("Cargo.toml", "[package]\nname = \"loop_scope\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n"),
        ("src/lib.rs", "pub fn carried(mut n: u8, x: bool) -> bool { while n > 0 { n -= 1; } x }\n"),
        ("src/bin/vectors.rs", "fn main() { for n in 0..=255u8 { for x in [false, true] { assert_eq!(loop_scope::carried(n, x), x); } } }\n"),
    ]);
    let native = std::process::Command::new("cargo")
        .args(["run", "--offline", "--quiet", "--bin", "vectors"])
        .current_dir(&dir)
        .output()
        .expect("native vectors");
    assert!(native.status.success(), "{:?}", native);
    let dumps = dumped(&dir, "sb22-held-packed-state");
    let mut opts = options("loop_scope");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let trial = uorust::project_workspace(&dir, &opts).expect("trial projection");
    let behavior = text(&trial, "src/Behavior.lex.tex");
    let start = behavior
        .find("name: decreases_")
        .expect("decrease evidence");
    let header = behavior[start..].split("statement:").next().unwrap();
    assert!(header.contains("loopState"), "{header}");
    assert!(!header.contains(": Bool"), "{header}");
    assert!(behavior.contains("(project loopState item"), "{behavior}");
    let cache = dir.join("verdicts.toml");
    let summary = uorust::mir::prove(
        &dir,
        &options("loop_scope"),
        &dumps,
        &cache,
        &dir.join("trial"),
        1,
    )
    .expect("SDK proof");
    assert_eq!(summary.refused, 0, "{summary:?}");
    assert!(summary.proved >= 1, "{summary:?}");
    opts.mir = Some(mir_options(
        dumps,
        verdicts(&cache),
        uorust::mir::Trial::Off,
    ));
    let admitted = uorust::project_workspace(&dir, &opts).expect("normal admission");
    assert!(lifted_functions(&admitted).contains(&"loop_scope::carried".to_string()));
    let rows = frontier_rows(&admitted, "lifted");
    let name = rows
        .iter()
        .find(|r| r["function"].as_str() == Some("loop_scope::carried"))
        .and_then(|r| r["definition"].as_str())
        .unwrap()
        .strip_prefix("Behavior::")
        .unwrap();
    let decisions = verdicts(&cache);
    let policy = decisions
        .rows
        .values()
        .find(|v| v.function == "loop_scope::carried")
        .and_then(|v| v.axioms.get(name))
        .cloned()
        .unwrap_or_default();
    let mut vectors = String::new();
    for n in [0, 1, 2, 255] {
        for x in [false, true] {
            vectors.push_str(&format!(
                "theorem{{name: packetVector{n}{x}, parameters: [], statement: (({name} {n} {x}) = {x}), proof: decide{{}}, axioms: [{}]}}\n",
                policy.join(", ")
            ));
        }
    }
    let out = dir.join("projection");
    uorust::write(&out, &admitted).unwrap();
    let body = text(&admitted, "src/Behavior.lex.tex").replace(
        "\\end{semanticmodule}",
        &format!("{vectors}\\end{{semanticmodule}}"),
    );
    let behavior_path = out.join("src/Behavior.lex.tex");
    std::fs::write(&behavior_path, &body).unwrap();
    let verify = || {
        std::process::Command::new("lexlean")
            .args([
                "verify",
                "src/Behavior.lex.tex",
                "--diagnostic-format",
                "json",
            ])
            .current_dir(&out)
            .output()
            .unwrap()
    };
    let good = verify();
    assert!(good.status.success(), "{:?}", good);
    let wrong = vectors.replacen("= false)", "= true)", 1);
    assert_ne!(wrong, vectors);
    let wrong_body = body.replacen(&vectors, &wrong, 1);
    let planted = wrong_body.find("name: packetVector0false,").unwrap();
    let planted_line = wrong_body[..planted].lines().count();
    std::fs::write(&behavior_path, &wrong_body).unwrap();
    let rejected = verify();
    assert!(!rejected.status.success(), "wrong payload admitted");
    let receipt: serde_json::Value = serde_json::from_slice(&rejected.stdout).unwrap();
    assert_eq!(receipt["success"], false, "{receipt}");
    let errors: Vec<_> = receipt["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["severity"] == "error")
        .collect();
    assert!(!errors.is_empty(), "{receipt}");
    for diagnostic in errors {
        assert_eq!(diagnostic["code"], "LLV7002", "{diagnostic}");
        let message = diagnostic["message"].as_str().unwrap();
        assert!(message.contains("Lean rejected"), "{diagnostic}");
        let primary = &diagnostic["primary"];
        assert_eq!(primary["path"], "src/Behavior.lex.tex", "{diagnostic}");
        let at_planted = primary["line_start"].as_u64() == Some(planted_line as u64);
        let proposition = format!("{name} 0 false = true");
        assert!(
            at_planted || message.contains("packetVector0false") || message.contains(&proposition),
            "refusal not attributable to the planted false theorem: {diagnostic}"
        );
    }
    std::fs::write(&behavior_path, &body).unwrap();
    assert!(verify().status.success(), "restored vectors rejected");
    std::fs::remove_dir_all(dir).unwrap();
}

// Held SB-22: require the ordinary proof gate to refuse nondecreasing
// recursive state and a separately decreasing loop with overflowing payload.
#[test]
fn packed_loop_state_does_not_discharge_false_obligations() {
    let dir = scratch("sb22-held-negative", &[
        ("Cargo.toml", "[package]\nname = \"loop_negative\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n"),
        ("src/lib.rs", r#"
pub fn stuck(n: u8, mut x: bool) -> bool {
    while n > 0 { x = !x; }
    x
}
pub fn overflow(mut n: u8, mut x: u8) -> u8 {
    while n > 0 { n -= 1; x += 1; }
    x
}
pub fn scalar(mut n: u8) -> u8 { while n > 0 { n -= 1; } n }
pub fn threaded(mut n: u8, x: &mut u8) -> u8 {
    while n > 0 { n -= 1; *x = n; }
    *x
}
"#),
    ]);
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(lock.status.success(), "{:?}", lock);
    let dumps = dumped(&dir, "sb22-held-negative");
    let mut opts = options("loop_negative");
    opts.mir = Some(mir_options(
        dumps.clone(),
        Default::default(),
        uorust::mir::Trial::All,
    ));
    let trial = uorust::project_workspace(&dir, &opts).unwrap();
    let candidates = text(&trial, uorust::mir::CANDIDATES);
    for name in ["stuck", "overflow", "scalar", "threaded"] {
        assert!(
            candidates.contains(&format!("function = \"loop_negative::{name}\"")),
            "{name} did not reach proof: {:?}",
            residue_detail(&trial, &format!("loop_negative::{name}"))
        );
    }
    let behavior = text(&trial, "src/Behavior.lex.tex");
    // Use the exact compiler question's declaration catalogue rather than
    // assuming a generated helper's spelling.
    let catalogue = candidates.parse::<toml::Table>().unwrap();
    let rows = catalogue["candidate"].as_array().unwrap();
    for (name, packed) in [
        ("stuck", true),
        ("overflow", true),
        ("scalar", false),
        ("threaded", false),
    ] {
        let function = format!("loop_negative::{name}");
        let row = rows
            .iter()
            .find(|row| row["function"].as_str() == Some(function.as_str()))
            .unwrap_or_else(|| panic!("missing question {function}: {catalogue:?}"));
        let declarations = row["decls"].as_array().unwrap();
        let decreases: Vec<_> = declarations
            .iter()
            .map(|d| d.as_str().unwrap())
            .filter(|d| d.starts_with("decreases_"))
            .collect();
        assert!(
            !decreases.is_empty(),
            "missing decrease evidence for {function}: {declarations:?}\n{behavior}"
        );
        for declaration in decreases {
            let start = behavior
                .find(&format!("name: {declaration},"))
                .unwrap_or_else(|| panic!("missing declaration {declaration}: {behavior}"));
            let theorem = behavior[start..].split("proof:").next().unwrap();
            assert_eq!(theorem.contains("loopState"), packed, "{theorem}");
            assert!(theorem.contains(" < "), "{theorem}");
        }
        if name == "overflow" {
            assert!(
                declarations.iter().any(|d| {
                    let name = d.as_str().unwrap();
                    name.starts_with("holds_") && behavior.contains(&format!("name: {name},"))
                }),
                "missing overflow evidence: {declarations:?}\n{behavior}"
            );
        }
    }
    let cache = dir.join("verdicts.toml");
    let summary = uorust::mir::prove(
        &dir,
        &options("loop_negative"),
        &dumps,
        &cache,
        &dir.join("trial"),
        1,
    )
    .unwrap();
    assert!(summary.refused >= 2, "{summary:?}");
    let decisions = verdicts(&cache);
    for name in ["stuck", "overflow"] {
        assert!(
            decisions
                .rows
                .values()
                .any(|v| v.function == format!("loop_negative::{name}")
                    && matches!(&v.status, uorust::mir::verdict::Decision::Refused(_))),
            "{name} not refused"
        );
    }
    opts.mir = Some(mir_options(dumps, decisions, uorust::mir::Trial::Off));
    let admitted = uorust::project_workspace(&dir, &opts).unwrap();
    let lifted = lifted_functions(&admitted);
    for name in ["scalar", "threaded"] {
        assert!(
            lifted.contains(&format!("loop_negative::{name}")),
            "{name} lost old path"
        );
    }
    for name in ["stuck", "overflow"] {
        assert!(
            !lifted.contains(&format!("loop_negative::{name}")),
            "{name} admitted"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}
