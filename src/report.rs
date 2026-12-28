//! Attendance statistics and plain-text / CSV rendering.
//!
//! Rules (also in docs/DESIGN.md):
//! * a participant with no record for a session counts as absent;
//! * excused sessions are left out of that participant's denominator;
//! * present and late both count as attended.

use crate::csvio;
use crate::model::{Participant, Session, Status};
use crate::store::Register;

#[derive(Debug, Clone, PartialEq)]
pub struct ParticipantSummary {
    pub participant: Participant,
    pub attended: u32,
    pub late: u32,
    pub excused: u32,
    pub absent: u32,
    /// Attendance rate in percent, or `None` when every session was excused
    /// (or there are no sessions).
    pub rate: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionSummary {
    pub session: Session,
    pub present: u32,
    pub late: u32,
    pub excused: u32,
    pub absent: u32,
}

impl SessionSummary {
    pub fn turnout(&self) -> u32 {
        self.present + self.late
    }
}

pub fn participant_summaries(reg: &Register) -> Vec<ParticipantSummary> {
    reg.participants
        .iter()
        .map(|p| {
            let (mut present, mut late, mut excused, mut absent) = (0u32, 0u32, 0u32, 0u32);
            for s in &reg.sessions {
                match reg.status_of(s.id, p.id).unwrap_or(Status::Absent) {
                    Status::Present => present += 1,
                    Status::Late => late += 1,
                    Status::Excused => excused += 1,
                    Status::Absent => absent += 1,
                }
            }
            let attended = present + late;
            let denominator = attended + absent;
            let rate = if denominator == 0 {
                None
            } else {
                Some(attended as f64 * 100.0 / denominator as f64)
            };
            ParticipantSummary {
                participant: p.clone(),
                attended,
                late,
                excused,
                absent,
                rate,
            }
        })
        .collect()
}

pub fn session_summaries(reg: &Register) -> Vec<SessionSummary> {
    reg.sessions
        .iter()
        .map(|s| {
            let (mut present, mut late, mut excused, mut absent) = (0u32, 0u32, 0u32, 0u32);
            for p in &reg.participants {
                match reg.status_of(s.id, p.id).unwrap_or(Status::Absent) {
                    Status::Present => present += 1,
                    Status::Late => late += 1,
                    Status::Excused => excused += 1,
                    Status::Absent => absent += 1,
                }
            }
            SessionSummary { session: s.clone(), present, late, excused, absent }
        })
        .collect()
}

fn format_rate(rate: Option<f64>) -> String {
    match rate {
        Some(r) => format!("{:.1}%", r),
        None => "n/a".to_string(),
    }
}

/// Participant table, best attendance first. When `min_rate` is given, a
/// "LOW" flag marks anyone below it.
pub fn render_participant_report(reg: &Register, min_rate: Option<f64>) -> String {
    let mut rows = participant_summaries(reg);
    rows.sort_by(|a, b| {
        b.rate
            .unwrap_or(-1.0)
            .partial_cmp(&a.rate.unwrap_or(-1.0))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.participant.name.cmp(&b.participant.name))
    });

    if rows.is_empty() {
        return "No participants yet.\n".to_string();
    }
    let name_width = rows
        .iter()
        .map(|r| r.participant.name.chars().count())
        .max()
        .unwrap_or(4)
        .max(4);

    let mut out = String::new();
    out.push_str(&format!(
        "{:<4} {:<w$} {:<12} {:>8} {:>5} {:>7} {:>6} {:>7}\n",
        "ID", "Name", "Group", "Attended", "Late", "Excused", "Absent", "Rate",
        w = name_width
    ));
    for r in &rows {
        let flag = match (min_rate, r.rate) {
            (Some(min), Some(rate)) if rate < min => "  LOW",
            _ => "",
        };
        out.push_str(&format!(
            "{:<4} {:<w$} {:<12} {:>8} {:>5} {:>7} {:>6} {:>7}{}\n",
            r.participant.id,
            r.participant.name,
            r.participant.group,
            r.attended,
            r.late,
            r.excused,
            r.absent,
            format_rate(r.rate),
            flag,
            w = name_width
        ));
    }
    out
}

pub fn render_session_report(reg: &Register) -> String {
    let rows = session_summaries(reg);
    if rows.is_empty() {
        return "No sessions yet.\n".to_string();
    }
    let title_width = rows
        .iter()
        .map(|r| r.session.title.chars().count())
        .max()
        .unwrap_or(5)
        .max(5);
    let mut out = String::new();
    out.push_str(&format!(
        "{:<4} {:<10} {:<w$} {:>7} {:>5} {:>7} {:>6} {:>8}\n",
        "ID", "Date", "Title", "Present", "Late", "Excused", "Absent", "Turnout",
        w = title_width
    ));
    for r in &rows {
        out.push_str(&format!(
            "{:<4} {:<10} {:<w$} {:>7} {:>5} {:>7} {:>6} {:>8}\n",
            r.session.id,
            r.session.date,
            r.session.title,
            r.present,
            r.late,
            r.excused,
            r.absent,
            r.turnout(),
            w = title_width
        ));
    }
    out
}

/// One CSV line per participant per session, with names, for spreadsheets.
pub fn export_csv(reg: &Register) -> String {
    let mut out = String::from("date,session,participant,group,status\n");
    for s in &reg.sessions {
        for p in &reg.participants {
            let status = reg.status_of(s.id, p.id).unwrap_or(Status::Absent);
            out.push_str(&csvio::write_line(&[&s.date, &s.title, &p.name, &p.group, status.as_str()]));
            out.push('\n');
        }
    }
    out
}
