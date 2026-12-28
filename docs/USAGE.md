# Usage examples

All commands accept `--dir <folder>` before the command name. Without it the data
folder is `$ATTENDANCE_DIR`, or `./register-data` when that variable is not set.

## A first training from scratch

    attendance add-participant "Amina Rahman" --group "Group A"
    attendance add-participant "Karim Hossain" --group "Group A"
    attendance add-session "Safeguarding basics" 2026-11-02
    attendance mark 1 1 present
    attendance mark 1 2 late
    attendance report

Printed after `mark 1 1 present`:

    Marked participant 1 as present for session 1

## Quick roll call

When most people are absent, mark the few who came and fill the rest in one step:

    attendance mark 3 1 present
    attendance mark 3 2 late
    attendance mark-all 3 absent

`mark-all` never overwrites a status that was already set.

## Finding low attendance

    attendance report --min-rate 60

People below 60 percent get a `LOW` flag at the end of their line.

## Opening the data in a spreadsheet

    attendance export > attendance-long.csv

The file has one line per session and participant: `date,session,participant,group,status`.

## Trying it with the sample data

    attendance --dir data/sample report
    attendance --dir data/sample sessions-report
