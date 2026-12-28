mod common;

use attendance_register::model::{RegisterError, Status};
use attendance_register::store::Register;
use std::fs;

#[test]
fn ids_count_up_from_one() {
    let mut reg = Register::new();
    assert_eq!(reg.add_participant("Ana", "").unwrap(), 1);
    assert_eq!(reg.add_participant("Bo", "").unwrap(), 2);
    assert_eq!(reg.add_session("Intro", "2026-11-02").unwrap(), 1);
}

#[test]
fn empty_names_and_bad_dates_are_rejected() {
    let mut reg = Register::new();
    assert!(matches!(reg.add_participant("   ", ""), Err(RegisterError::Invalid(_))));
    assert!(matches!(reg.add_session("", "2026-11-02"), Err(RegisterError::Invalid(_))));
    assert!(matches!(reg.add_session("Intro", "2026-02-30"), Err(RegisterError::Invalid(_))));
}

#[test]
fn duplicates_are_rejected_ignoring_case() {
    let mut reg = Register::new();
    reg.add_participant("Ana Khan", "A").unwrap();
    assert!(reg.add_participant("ana khan", "a").is_err());
    // Same name in another group is a different person.
    assert!(reg.add_participant("Ana Khan", "B").is_ok());
    reg.add_session("Intro", "2026-11-02").unwrap();
    assert!(reg.add_session("INTRO", "2026-11-02").is_err());
    assert!(reg.add_session("Intro", "2026-11-03").is_ok());
}

#[test]
fn mark_replaces_an_existing_status() {
    let mut reg = common::small_register();
    reg.mark(1, 3, Status::Late).unwrap();
    assert_eq!(reg.status_of(1, 3), Some(Status::Late));
    assert_eq!(reg.records.iter().filter(|r| r.session_id == 1 && r.participant_id == 3).count(), 1);
}

#[test]
fn mark_rejects_unknown_ids() {
    let mut reg = common::small_register();
    assert!(matches!(reg.mark(99, 1, Status::Present), Err(RegisterError::NotFound(_))));
    assert!(matches!(reg.mark(1, 99, Status::Present), Err(RegisterError::NotFound(_))));
}

#[test]
fn mark_unmarked_only_fills_the_gaps() {
    let mut reg = common::small_register();
    let added = reg.mark_unmarked(2, Status::Absent).unwrap();
    assert_eq!(added, 1); // only Cy was missing
    assert_eq!(reg.status_of(2, 1), Some(Status::Present));
    assert_eq!(reg.status_of(2, 3), Some(Status::Absent));
}

#[test]
fn save_and_load_round_trip() {
    let dir = common::temp_dir("roundtrip");
    let mut reg = common::small_register();
    reg.add_participant("Das, Ritu", "B").unwrap(); // comma forces quoting
    reg.save(&dir).unwrap();

    let loaded = Register::load(&dir).unwrap();
    assert_eq!(loaded.participants, reg.participants);
    assert_eq!(loaded.sessions, reg.sessions);
    assert_eq!(loaded.records, reg.records);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn loading_a_missing_folder_gives_an_empty_register() {
    let dir = common::temp_dir("missing").join("nothing-here");
    let reg = Register::load(&dir).unwrap();
    assert!(reg.participants.is_empty() && reg.sessions.is_empty() && reg.records.is_empty());
}

#[test]
fn corrupt_files_give_a_parse_error() {
    let dir = common::temp_dir("corrupt");
    fs::write(dir.join("participants.csv"), "id,name,group\nx,Ana,A\n").unwrap();
    assert!(matches!(Register::load(&dir), Err(RegisterError::Parse(_))));

    fs::write(dir.join("participants.csv"), "id,name,group\n1,Ana,A\n").unwrap();
    fs::write(dir.join("sessions.csv"), "id,title,date\n1,Intro,2026-11-02\n").unwrap();
    fs::write(dir.join("attendance.csv"), "session_id,participant_id,status\n1,7,present\n").unwrap();
    assert!(matches!(Register::load(&dir), Err(RegisterError::Parse(_))));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_bundled_sample_data_loads() {
    let reg = Register::load(std::path::Path::new("data/sample")).unwrap();
    assert_eq!(reg.participants.len(), 5);
    assert_eq!(reg.sessions.len(), 4);
    assert_eq!(reg.records.len(), 19);
    assert_eq!(reg.participant(4).unwrap().name, "Das, Ritu");
}
