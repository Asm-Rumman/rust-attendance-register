//! In-memory register plus load/save to three CSV files in a data directory.

use std::fs;
use std::path::Path;

use crate::csvio;
use crate::date::validate_date;
use crate::model::{Participant, Record, RegisterError, Session, Status};

const PARTICIPANTS_FILE: &str = "participants.csv";
const SESSIONS_FILE: &str = "sessions.csv";
const ATTENDANCE_FILE: &str = "attendance.csv";

#[derive(Debug, Default, Clone)]
pub struct Register {
    pub participants: Vec<Participant>,
    pub sessions: Vec<Session>,
    pub records: Vec<Record>,
}

impl Register {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a participant and returns the new id. The same name in the same
    /// group (ignoring case) is rejected so lists do not fill with duplicates.
    pub fn add_participant(&mut self, name: &str, group: &str) -> Result<u32, RegisterError> {
        let name = name.trim();
        let group = group.trim();
        if name.is_empty() {
            return Err(RegisterError::Invalid("participant name is empty".into()));
        }
        let duplicate = self
            .participants
            .iter()
            .any(|p| p.name.eq_ignore_ascii_case(name) && p.group.eq_ignore_ascii_case(group));
        if duplicate {
            return Err(RegisterError::Invalid(format!(
                "participant '{}' already exists in group '{}'",
                name, group
            )));
        }
        let id = self.participants.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        self.participants.push(Participant {
            id,
            name: name.to_string(),
            group: group.to_string(),
        });
        Ok(id)
    }

    pub fn add_session(&mut self, title: &str, date: &str) -> Result<u32, RegisterError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(RegisterError::Invalid("session title is empty".into()));
        }
        validate_date(date)?;
        if self.sessions.iter().any(|s| s.title.eq_ignore_ascii_case(title) && s.date == date) {
            return Err(RegisterError::Invalid(format!(
                "session '{}' on {} already exists",
                title, date
            )));
        }
        let id = self.sessions.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        self.sessions.push(Session {
            id,
            title: title.to_string(),
            date: date.to_string(),
        });
        Ok(id)
    }

    pub fn participant(&self, id: u32) -> Option<&Participant> {
        self.participants.iter().find(|p| p.id == id)
    }

    pub fn session(&self, id: u32) -> Option<&Session> {
        self.sessions.iter().find(|s| s.id == id)
    }

    /// Records (or replaces) the status of one participant at one session.
    pub fn mark(&mut self, session_id: u32, participant_id: u32, status: Status) -> Result<(), RegisterError> {
        if self.session(session_id).is_none() {
            return Err(RegisterError::NotFound(format!("session {}", session_id)));
        }
        if self.participant(participant_id).is_none() {
            return Err(RegisterError::NotFound(format!("participant {}", participant_id)));
        }
        if let Some(r) = self
            .records
            .iter_mut()
            .find(|r| r.session_id == session_id && r.participant_id == participant_id)
        {
            r.status = status;
        } else {
            self.records.push(Record { session_id, participant_id, status });
        }
        Ok(())
    }

    /// Gives `status` to every participant who has no record for the session yet.
    /// Returns how many records were added.
    pub fn mark_unmarked(&mut self, session_id: u32, status: Status) -> Result<usize, RegisterError> {
        if self.session(session_id).is_none() {
            return Err(RegisterError::NotFound(format!("session {}", session_id)));
        }
        let missing: Vec<u32> = self
            .participants
            .iter()
            .filter(|p| !self.records.iter().any(|r| r.session_id == session_id && r.participant_id == p.id))
            .map(|p| p.id)
            .collect();
        for pid in &missing {
            self.records.push(Record { session_id, participant_id: *pid, status });
        }
        Ok(missing.len())
    }

    pub fn status_of(&self, session_id: u32, participant_id: u32) -> Option<Status> {
        self.records
            .iter()
            .find(|r| r.session_id == session_id && r.participant_id == participant_id)
            .map(|r| r.status)
    }

    /// Loads a register from `dir`. Missing files simply mean "empty".
    pub fn load(dir: &Path) -> Result<Register, RegisterError> {
        let mut reg = Register::new();

        for row in read_rows(&dir.join(PARTICIPANTS_FILE))? {
            if row.len() < 3 {
                return Err(RegisterError::Parse(format!("{}: expected 3 fields, got {}", PARTICIPANTS_FILE, row.len())));
            }
            reg.participants.push(Participant {
                id: parse_id(&row[0], PARTICIPANTS_FILE)?,
                name: row[1].clone(),
                group: row[2].clone(),
            });
        }
        for row in read_rows(&dir.join(SESSIONS_FILE))? {
            if row.len() < 3 {
                return Err(RegisterError::Parse(format!("{}: expected 3 fields, got {}", SESSIONS_FILE, row.len())));
            }
            validate_date(&row[2])?;
            reg.sessions.push(Session {
                id: parse_id(&row[0], SESSIONS_FILE)?,
                title: row[1].clone(),
                date: row[2].clone(),
            });
        }
        for row in read_rows(&dir.join(ATTENDANCE_FILE))? {
            if row.len() < 3 {
                return Err(RegisterError::Parse(format!("{}: expected 3 fields, got {}", ATTENDANCE_FILE, row.len())));
            }
            let record = Record {
                session_id: parse_id(&row[0], ATTENDANCE_FILE)?,
                participant_id: parse_id(&row[1], ATTENDANCE_FILE)?,
                status: row[2].parse()?,
            };
            if reg.session(record.session_id).is_none() || reg.participant(record.participant_id).is_none() {
                return Err(RegisterError::Parse(format!(
                    "{}: record points to unknown session {} or participant {}",
                    ATTENDANCE_FILE, record.session_id, record.participant_id
                )));
            }
            reg.records.push(record);
        }
        Ok(reg)
    }

    /// Writes the three files, creating the directory when needed.
    pub fn save(&self, dir: &Path) -> Result<(), RegisterError> {
        fs::create_dir_all(dir).map_err(|e| RegisterError::Io(format!("{}: {}", dir.display(), e)))?;

        let mut p = String::from("id,name,group\n");
        for x in &self.participants {
            p.push_str(&csvio::write_line(&[&x.id.to_string(), &x.name, &x.group]));
            p.push('\n');
        }
        write_file(&dir.join(PARTICIPANTS_FILE), &p)?;

        let mut s = String::from("id,title,date\n");
        for x in &self.sessions {
            s.push_str(&csvio::write_line(&[&x.id.to_string(), &x.title, &x.date]));
            s.push('\n');
        }
        write_file(&dir.join(SESSIONS_FILE), &s)?;

        let mut a = String::from("session_id,participant_id,status\n");
        for x in &self.records {
            a.push_str(&csvio::write_line(&[
                &x.session_id.to_string(),
                &x.participant_id.to_string(),
                x.status.as_str(),
            ]));
            a.push('\n');
        }
        write_file(&dir.join(ATTENDANCE_FILE), &a)
    }
}

fn parse_id(text: &str, file: &str) -> Result<u32, RegisterError> {
    text.trim()
        .parse()
        .map_err(|_| RegisterError::Parse(format!("{}: '{}' is not a valid id", file, text)))
}

fn read_rows(path: &Path) -> Result<Vec<Vec<String>>, RegisterError> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path).map_err(|e| RegisterError::Io(format!("{}: {}", path.display(), e)))?;
    csvio::parse_text(&text)
}

fn write_file(path: &Path, text: &str) -> Result<(), RegisterError> {
    fs::write(path, text).map_err(|e| RegisterError::Io(format!("{}: {}", path.display(), e)))
}
