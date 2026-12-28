#![allow(dead_code)] // each test file uses a different part of these helpers

//! Helpers shared by the integration tests.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use attendance_register::model::Status;
use attendance_register::store::Register;

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A fresh empty directory under the system temp folder.
pub fn temp_dir(label: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("attendance-test-{}-{}-{}", label, std::process::id(), n));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Three participants, two sessions, a few marks.
pub fn small_register() -> Register {
    let mut reg = Register::new();
    let a = reg.add_participant("Ana", "A").unwrap();
    let b = reg.add_participant("Bo", "A").unwrap();
    let c = reg.add_participant("Cy", "B").unwrap();
    let s1 = reg.add_session("Intro", "2026-11-02").unwrap();
    let s2 = reg.add_session("Practice", "2026-11-09").unwrap();
    reg.mark(s1, a, Status::Present).unwrap();
    reg.mark(s1, b, Status::Late).unwrap();
    reg.mark(s1, c, Status::Absent).unwrap();
    reg.mark(s2, a, Status::Present).unwrap();
    reg.mark(s2, b, Status::Excused).unwrap();
    // Cy has no record for session 2: counts as absent.
    reg
}
