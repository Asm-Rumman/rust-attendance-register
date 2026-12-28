mod common;

use attendance_register::cli;
use attendance_register::model::RegisterError;
use std::fs;
use std::path::PathBuf;

fn run(dir: &PathBuf, args: &[&str]) -> Result<String, RegisterError> {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let mut out: Vec<u8> = Vec::new();
    cli::run(&args, dir.clone(), &mut out)?;
    Ok(String::from_utf8(out).unwrap())
}

#[test]
fn full_workflow_through_the_cli() {
    let dir = common::temp_dir("workflow");
    assert!(run(&dir, &["add-participant", "Ana Khan", "--group", "A"]).unwrap().contains("id 1"));
    assert!(run(&dir, &["add-participant", "Bo Das"]).unwrap().contains("id 2"));
    assert!(run(&dir, &["add-session", "Intro", "2026-11-02"]).unwrap().contains("id 1"));
    run(&dir, &["mark", "1", "1", "present"]).unwrap();
    let filled = run(&dir, &["mark-all", "1", "absent"]).unwrap();
    assert!(filled.contains("Marked 1 participant(s)"));

    let report = run(&dir, &["report"]).unwrap();
    assert!(report.contains("Ana Khan"));
    assert!(report.contains("100.0%"));
    assert!(report.contains("0.0%"));

    let listing = run(&dir, &["list", "participants"]).unwrap();
    assert!(listing.contains("Ana Khan [A]"));
    assert!(run(&dir, &["list", "sessions"]).unwrap().contains("2026-11-02 Intro"));
    assert!(run(&dir, &["sessions-report"]).unwrap().contains("Turnout"));
    assert!(run(&dir, &["export"]).unwrap().starts_with("date,session,participant,group,status"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn dir_flag_overrides_the_default_folder() {
    let default = common::temp_dir("default");
    let other = common::temp_dir("other");
    run(&default, &["--dir", other.to_str().unwrap(), "add-participant", "Ana"]).unwrap();
    assert!(other.join("participants.csv").exists());
    assert!(!default.join("participants.csv").exists());
}

#[test]
fn min_rate_flags_low_attenders() {
    let dir = common::temp_dir("minrate");
    run(&dir, &["add-participant", "Ana"]).unwrap();
    run(&dir, &["add-session", "Intro", "2026-11-02"]).unwrap();
    run(&dir, &["mark", "1", "1", "a"]).unwrap();
    assert!(run(&dir, &["report", "--min-rate", "60"]).unwrap().contains("LOW"));
    assert!(!run(&dir, &["report"]).unwrap().contains("LOW"));
}

#[test]
fn bad_input_gives_clear_errors() {
    let dir = common::temp_dir("errors");
    assert!(matches!(run(&dir, &["fly"]), Err(RegisterError::Invalid(_))));
    assert!(matches!(run(&dir, &["add-participant"]), Err(RegisterError::Invalid(_))));
    assert!(matches!(run(&dir, &["add-session", "Intro", "tomorrow"]), Err(RegisterError::Invalid(_))));
    assert!(matches!(run(&dir, &["mark", "x", "1", "present"]), Err(RegisterError::Invalid(_))));
    assert!(matches!(run(&dir, &["mark", "1", "1", "present"]), Err(RegisterError::NotFound(_))));
    assert!(matches!(run(&dir, &["report", "--min-rate", "150"]), Err(RegisterError::Invalid(_))));
    assert!(matches!(run(&dir, &["report", "--min-rate", "abc"]), Err(RegisterError::Invalid(_))));
    assert!(matches!(run(&dir, &["--dir"]), Err(RegisterError::Invalid(_))));
}

#[test]
fn help_and_empty_arguments_print_usage() {
    let dir = common::temp_dir("help");
    assert!(run(&dir, &["help"]).unwrap().contains("USAGE"));
    assert!(run(&dir, &[]).unwrap().contains("COMMANDS"));
}
