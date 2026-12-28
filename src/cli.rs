//! Command-line layer: argument parsing and command execution.
//!
//! `run` writes to any `Write`, so tests can capture the output.

use std::io::Write;
use std::path::PathBuf;

use crate::model::{RegisterError, Status};
use crate::report;
use crate::store::Register;

pub const USAGE: &str = "\
attendance - a small attendance register for trainings and workshops

USAGE:
    attendance [--dir <folder>] <command> [arguments]

COMMANDS:
    add-participant <name> [--group <group>]   add a participant
    add-session <title> <YYYY-MM-DD>           add a session
    mark <session-id> <participant-id> <status>  set one status
    mark-all <session-id> <status>             set a status for everyone not yet marked
    list participants|sessions                 show the lists
    report [--min-rate <percent>]              attendance per participant
    sessions-report                            turnout per session
    export                                     CSV of every session x participant
    help                                       show this text

STATUS: present (p), late (l), excused (e), absent (a)
The data folder defaults to $ATTENDANCE_DIR or ./register-data.
";

/// Splits `--dir <folder>` out of the arguments. Returns (dir, remaining args).
fn take_dir(args: &[String]) -> Result<(Option<PathBuf>, Vec<String>), RegisterError> {
    let mut dir = None;
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--dir" {
            let value = args
                .get(i + 1)
                .ok_or_else(|| RegisterError::Invalid("--dir needs a folder".into()))?;
            dir = Some(PathBuf::from(value));
            i += 2;
        } else {
            rest.push(args[i].clone());
            i += 1;
        }
    }
    Ok((dir, rest))
}

/// Pulls `--name value` out of `args`, returning the value and the rest.
fn take_option(args: Vec<String>, name: &str) -> Result<(Option<String>, Vec<String>), RegisterError> {
    let mut value = None;
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == name {
            let v = args
                .get(i + 1)
                .ok_or_else(|| RegisterError::Invalid(format!("{} needs a value", name)))?;
            value = Some(v.clone());
            i += 2;
        } else {
            rest.push(args[i].clone());
            i += 1;
        }
    }
    Ok((value, rest))
}

fn parse_u32(text: &str, what: &str) -> Result<u32, RegisterError> {
    text.parse()
        .map_err(|_| RegisterError::Invalid(format!("{} must be a number, got '{}'", what, text)))
}

fn out_err(e: std::io::Error) -> RegisterError {
    RegisterError::Io(e.to_string())
}

/// Runs one command. `default_dir` is used when `--dir` is not given.
pub fn run(args: &[String], default_dir: PathBuf, out: &mut dyn Write) -> Result<(), RegisterError> {
    let (dir_opt, args) = take_dir(args)?;
    let dir = dir_opt.unwrap_or(default_dir);

    let command = match args.first() {
        Some(c) => c.as_str(),
        None => {
            write!(out, "{}", USAGE).map_err(out_err)?;
            return Ok(());
        }
    };
    let rest: Vec<String> = args[1..].to_vec();

    match command {
        "help" | "--help" | "-h" => {
            write!(out, "{}", USAGE).map_err(out_err)?;
        }
        "add-participant" => {
            let (group, rest) = take_option(rest, "--group")?;
            let name = rest
                .first()
                .ok_or_else(|| RegisterError::Invalid("add-participant needs a name".into()))?;
            let mut reg = Register::load(&dir)?;
            let id = reg.add_participant(name, group.as_deref().unwrap_or(""))?;
            reg.save(&dir)?;
            writeln!(out, "Added participant {} (id {})", name.trim(), id).map_err(out_err)?;
        }
        "add-session" => {
            if rest.len() != 2 {
                return Err(RegisterError::Invalid("usage: add-session <title> <YYYY-MM-DD>".into()));
            }
            let mut reg = Register::load(&dir)?;
            let id = reg.add_session(&rest[0], &rest[1])?;
            reg.save(&dir)?;
            writeln!(out, "Added session '{}' on {} (id {})", rest[0].trim(), rest[1], id).map_err(out_err)?;
        }
        "mark" => {
            if rest.len() != 3 {
                return Err(RegisterError::Invalid("usage: mark <session-id> <participant-id> <status>".into()));
            }
            let session_id = parse_u32(&rest[0], "session id")?;
            let participant_id = parse_u32(&rest[1], "participant id")?;
            let status: Status = rest[2].parse()?;
            let mut reg = Register::load(&dir)?;
            reg.mark(session_id, participant_id, status)?;
            reg.save(&dir)?;
            writeln!(out, "Marked participant {} as {} for session {}", participant_id, status.as_str(), session_id)
                .map_err(out_err)?;
        }
        "mark-all" => {
            if rest.len() != 2 {
                return Err(RegisterError::Invalid("usage: mark-all <session-id> <status>".into()));
            }
            let session_id = parse_u32(&rest[0], "session id")?;
            let status: Status = rest[1].parse()?;
            let mut reg = Register::load(&dir)?;
            let n = reg.mark_unmarked(session_id, status)?;
            reg.save(&dir)?;
            writeln!(out, "Marked {} participant(s) as {} for session {}", n, status.as_str(), session_id)
                .map_err(out_err)?;
        }
        "list" => {
            let reg = Register::load(&dir)?;
            match rest.first().map(|s| s.as_str()) {
                Some("participants") => {
                    if reg.participants.is_empty() {
                        writeln!(out, "No participants yet.").map_err(out_err)?;
                    }
                    for p in &reg.participants {
                        writeln!(out, "{:<4} {} [{}]", p.id, p.name, p.group).map_err(out_err)?;
                    }
                }
                Some("sessions") => {
                    if reg.sessions.is_empty() {
                        writeln!(out, "No sessions yet.").map_err(out_err)?;
                    }
                    for s in &reg.sessions {
                        writeln!(out, "{:<4} {} {}", s.id, s.date, s.title).map_err(out_err)?;
                    }
                }
                _ => return Err(RegisterError::Invalid("usage: list participants|sessions".into())),
            }
        }
        "report" => {
            let (min, _) = take_option(rest, "--min-rate")?;
            let min_rate = match min {
                Some(text) => {
                    let value: f64 = text
                        .parse()
                        .map_err(|_| RegisterError::Invalid(format!("--min-rate must be a number, got '{}'", text)))?;
                    if !(0.0..=100.0).contains(&value) {
                        return Err(RegisterError::Invalid("--min-rate must be between 0 and 100".into()));
                    }
                    Some(value)
                }
                None => None,
            };
            let reg = Register::load(&dir)?;
            write!(out, "{}", report::render_participant_report(&reg, min_rate)).map_err(out_err)?;
        }
        "sessions-report" => {
            let reg = Register::load(&dir)?;
            write!(out, "{}", report::render_session_report(&reg)).map_err(out_err)?;
        }
        "export" => {
            let reg = Register::load(&dir)?;
            write!(out, "{}", report::export_csv(&reg)).map_err(out_err)?;
        }
        other => {
            return Err(RegisterError::Invalid(format!(
                "unknown command '{}'. Run 'attendance help'.",
                other
            )));
        }
    }
    Ok(())
}
