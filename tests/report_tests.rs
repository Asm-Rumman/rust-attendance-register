mod common;

use attendance_register::report;
use attendance_register::store::Register;
use std::path::Path;

#[test]
fn participant_rates_follow_the_rules() {
    let reg = common::small_register();
    let rows = report::participant_summaries(&reg);

    // Ana: present twice -> 100%.
    assert_eq!(rows[0].attended, 2);
    assert_eq!(rows[0].rate, Some(100.0));

    // Bo: late once, excused once -> excused is left out, 1 of 1 = 100%.
    assert_eq!(rows[1].late, 1);
    assert_eq!(rows[1].excused, 1);
    assert_eq!(rows[1].rate, Some(100.0));

    // Cy: absent once, unmarked once (= absent) -> 0 of 2.
    assert_eq!(rows[2].absent, 2);
    assert_eq!(rows[2].rate, Some(0.0));
}

#[test]
fn rate_is_none_when_everything_was_excused() {
    let mut reg = Register::new();
    let p = reg.add_participant("Ana", "").unwrap();
    let s = reg.add_session("Intro", "2026-11-02").unwrap();
    reg.mark(s, p, attendance_register::model::Status::Excused).unwrap();
    assert_eq!(report::participant_summaries(&reg)[0].rate, None);
    assert!(report::render_participant_report(&reg, None).contains("n/a"));
}

#[test]
fn rate_is_none_with_no_sessions() {
    let mut reg = Register::new();
    reg.add_participant("Ana", "").unwrap();
    assert_eq!(report::participant_summaries(&reg)[0].rate, None);
}

#[test]
fn session_turnout_counts_present_and_late() {
    let reg = common::small_register();
    let rows = report::session_summaries(&reg);
    assert_eq!(rows[0].present, 1);
    assert_eq!(rows[0].late, 1);
    assert_eq!(rows[0].absent, 1);
    assert_eq!(rows[0].turnout(), 2);
    assert_eq!(rows[1].turnout(), 1);
    assert_eq!(rows[1].absent, 1); // Cy, unmarked
}

#[test]
fn report_is_sorted_best_first_and_flags_low_rates() {
    let reg = common::small_register();
    let text = report::render_participant_report(&reg, Some(50.0));
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].starts_with("ID"));
    assert!(lines[1].contains("Ana"));
    assert!(lines[3].contains("Cy") && lines[3].ends_with("LOW"));
    assert!(!lines[1].contains("LOW"));
}

#[test]
fn empty_register_has_friendly_messages() {
    let reg = Register::new();
    assert_eq!(report::render_participant_report(&reg, None), "No participants yet.\n");
    assert_eq!(report::render_session_report(&reg), "No sessions yet.\n");
}

#[test]
fn export_has_one_line_per_pair_and_quotes_commas() {
    let reg = Register::load(Path::new("data/sample")).unwrap();
    let csv = report::export_csv(&reg);
    assert_eq!(csv.lines().count(), 1 + 4 * 5);
    assert!(csv.contains("\"Das, Ritu\""));
    // Ritu was never marked for session 4? She was present; Imran was unmarked -> absent.
    assert!(csv.contains("2026-11-23,Field monitoring,Imran Chowdhury,Group C,absent"));
}

#[test]
fn sample_data_numbers_are_as_documented() {
    let reg = Register::load(Path::new("data/sample")).unwrap();
    let rows = report::participant_summaries(&reg);
    let amina = &rows[0];
    assert_eq!(amina.rate, Some(100.0));
    let karim = &rows[1];
    assert_eq!((karim.attended, karim.absent), (2, 2));
    assert_eq!(karim.rate, Some(50.0));
    let imran = &rows[4];
    // present once, absent in sessions 1, 3 and (unmarked) 4.
    assert_eq!((imran.attended, imran.absent), (1, 3));
    assert_eq!(imran.rate, Some(25.0));
}
