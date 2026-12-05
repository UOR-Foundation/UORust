//! Diagnostic-only entry point: retain the unscoped proof catalogue.
//! Run the same public projection API and learned policies as prove().
use std::path::PathBuf;
use uorust::mir::{MirOptions, Trial, verdict::{Decision, Verdicts}};
use uorust::Options;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().collect();
    assert_eq!(args.len(), 5, "root dumps verdicts output");
    let root = PathBuf::from(&args[1]);
    let dumps = PathBuf::from(&args[2]);
    let verdicts = Verdicts::read(&PathBuf::from(&args[3]))?;
    let output = PathBuf::from(&args[4]);
    let learned = verdicts.rows.iter()
        .filter(|(_, v)| v.status == Decision::Proved)
        .map(|(k, v)| (k.clone(), v.axioms.clone()))
        .collect();
    let options = Options {
        name: "uorust".into(),
        last_modified: "2026-11-11T00:00:00Z".into(),
        advisories: None,
        mir: Some(MirOptions { dumps, verdicts, trial: Trial::All, learned }),
        limits: None,
        embedding: None,
    };
    let start = std::time::Instant::now();
    eprintln!("catalogue projection start");
    let files = uorust::project_workspace(&root, &options)?;
    eprintln!("catalogue projection completed in {:.3}s, {} files", start.elapsed().as_secs_f64(), files.len());
    assert!(files.contains_key("src/Behavior.lex.tex"));
    assert!(files.contains_key("mir-candidates.toml"));
    uorust::write(&output, &files)?;
    eprintln!("diagnostic only: no SDK verdicts or register updates");
    Ok(())
}
