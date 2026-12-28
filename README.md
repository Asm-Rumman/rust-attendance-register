# rust-attendance-register

A small command-line attendance register for trainings and workshops, written in Rust
with no external crates. You add participants and sessions, mark who came, and get
attendance rates per person, turnout per session and a CSV export for spreadsheets.

This is a learning project built for a portfolio. It is not used in any real programme,
and the sample data in `data/sample/` is invented.

## Problem it solves

Trainers often keep attendance on paper or in a spreadsheet where "excused" and "late"
are handled differently each time. This tool keeps the rules fixed and written down
(see [docs/DESIGN.md](docs/DESIGN.md)), stores everything in plain CSV, and answers the
two usual questions quickly: who is falling behind, and how many people came to each session.

## Features

* Participants with an optional group, sessions with a validated `YYYY-MM-DD` date
* Four statuses: `present`, `late`, `excused`, `absent` (single letters work too)
* `mark-all` fills in everyone not yet marked, so a roll call takes two commands
* Participant report sorted best first, with an optional `LOW` flag below a chosen rate
* Session report with turnout
* CSV export with names, ready for a spreadsheet
* Duplicate protection, id checks and clear error messages
* Plain CSV storage that can be edited by hand or kept in Git

## Tech stack

* Rust 2021 edition, standard library only
* Cargo for building and testing

## Project structure

    rust-attendance-register/
    ├── Cargo.toml
    ├── src/
    │   ├── main.rs      # tiny entry point
    │   ├── lib.rs       # module list
    │   ├── cli.rs       # argument parsing and commands
    │   ├── model.rs     # data types and errors
    │   ├── store.rs     # in-memory register, load and save
    │   ├── report.rs    # statistics and rendering
    │   ├── csvio.rs     # CSV line reader and writer
    │   └── date.rs      # date validation
    ├── tests/
    │   ├── common/mod.rs
    │   ├── store_tests.rs
    │   ├── report_tests.rs
    │   └── cli_tests.rs
    ├── data/sample/     # invented example data (3 CSV files)
    └── docs/            # DESIGN.md and USAGE.md

## Setup

You need a recent Rust toolchain (install from https://rustup.rs).

    git clone https://github.com/Asm-Rumman/rust-attendance-register.git
    cd rust-attendance-register
    cargo build --release

The program is then at `target/release/attendance`. During development you can use
`cargo run -- <command>` instead.

## Usage

    attendance add-participant "Amina Rahman" --group "Group A"
    attendance add-session "Safeguarding basics" 2026-11-02
    attendance mark 1 1 present
    attendance mark-all 1 absent
    attendance report --min-rate 60

Try it on the bundled sample data:

    attendance --dir data/sample report --min-rate 60

Output (a table with one line per participant, best attendance first):

    ID   Name            Group        Attended  Late Excused Absent    Rate
    1    Amina Rahman    Group A             4     0       0      0  100.0%
    4    Das, Ritu       Group B             3     0       1      0  100.0%
    3    Salma Akter     Group B             3     1       1      0  100.0%
    2    Karim Hossain   Group A             2     1       0      2   50.0%  LOW
    5    Imran Chowdhury Group C             1     0       0      3   25.0%  LOW

`Late` is part of `Attended`. Excused sessions are left out of the rate, and a missing
record counts as absent. `attendance sessions-report` prints present, late, excused and
absent counts and the turnout for each session. More examples are in
[docs/USAGE.md](docs/USAGE.md).

## Running the tests

    cargo test

There are unit tests for the CSV reader and date checks, and integration tests for
storage (round trip, duplicates, corrupt files), reports (rate rules, sorting, export)
and the command-line layer (a full workflow and bad input).

## Limitations and next steps

* CSV fields cannot contain line breaks
* Every command rewrites all three files, and two people editing at once is not handled
* Participants are addressed by id; looking them up by name would be friendlier
* Possible additions: editing and removing participants, date-range reports,
  a `--format json` option, and a per-group summary
