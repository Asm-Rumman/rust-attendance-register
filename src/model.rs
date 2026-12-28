//! Core data types and the error type shared by the whole crate.

use std::fmt;
use std::str::FromStr;

/// Attendance status of one participant at one session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Present,
    Late,
    Excused,
    Absent,
}

impl Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Status::Present => "present",
            Status::Late => "late",
            Status::Excused => "excused",
            Status::Absent => "absent",
        }
    }

    /// Present and late both count as attended.
    pub fn counts_as_attended(&self) -> bool {
        matches!(self, Status::Present | Status::Late)
    }
}

impl FromStr for Status {
    type Err = RegisterError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "present" | "p" => Ok(Status::Present),
            "late" | "l" => Ok(Status::Late),
            "excused" | "e" => Ok(Status::Excused),
            "absent" | "a" => Ok(Status::Absent),
            other => Err(RegisterError::Invalid(format!(
                "unknown status '{}' (use present, late, excused or absent)",
                other
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Participant {
    pub id: u32,
    pub name: String,
    pub group: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: u32,
    pub title: String,
    /// ISO date, `YYYY-MM-DD`.
    pub date: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub session_id: u32,
    pub participant_id: u32,
    pub status: Status,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RegisterError {
    /// The user gave bad input (empty name, bad date, unknown status ...).
    Invalid(String),
    /// A participant or session id does not exist.
    NotFound(String),
    /// A stored file could not be parsed.
    Parse(String),
    /// A file could not be read or written.
    Io(String),
}

impl fmt::Display for RegisterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegisterError::Invalid(m) => write!(f, "invalid input: {}", m),
            RegisterError::NotFound(m) => write!(f, "not found: {}", m),
            RegisterError::Parse(m) => write!(f, "cannot parse data file: {}", m),
            RegisterError::Io(m) => write!(f, "file error: {}", m),
        }
    }
}

impl std::error::Error for RegisterError {}
