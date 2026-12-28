//! Attendance register library: model, CSV storage, reports and the command-line layer.
//!
//! The binary in `main.rs` is a thin wrapper over [`cli::run`], so everything
//! can be tested without spawning a process.

pub mod cli;
pub mod csvio;
pub mod date;
pub mod model;
pub mod report;
pub mod store;
