# Design notes

## Modules

| Module | Responsibility |
| --- | --- |
| `model` | `Participant`, `Session`, `Record`, `Status` and the `RegisterError` type |
| `date` | `YYYY-MM-DD` validation including leap years |
| `csvio` | Reading and writing one CSV line (quotes, commas, doubled quotes) |
| `store` | The in-memory `Register`, its rules (no duplicates, valid ids) and loading/saving three files |
| `report` | Statistics and text/CSV rendering |
| `cli` | Argument parsing and commands; writes to any `Write`, so tests capture the output |

`main.rs` only collects arguments, picks the default folder and prints errors.

## Storage

Three plain CSV files in one folder, each with a header line:

* `participants.csv`: `id,name,group`
* `sessions.csv`: `id,title,date`
* `attendance.csv`: `session_id,participant_id,status`

Plain files were chosen so the data can be opened in any spreadsheet and kept in Git
or a shared folder. Every command loads the files, changes them in memory and saves
them again; this is simple and fast enough for hundreds of participants.

## Counting rules

1. A participant with no record for a session counts as **absent**.
2. **Excused** sessions are removed from that person's denominator.
3. **Present** and **late** both count as attended (the `Late` column in the report is
   a part of `Attended`, shown so late arrivals stay visible).
4. `rate = attended / (attended + absent) * 100`. If the denominator is zero the rate
   is shown as `n/a`.

## Error handling

All fallible functions return `Result<_, RegisterError>`:

* `Invalid` for bad user input
* `NotFound` for ids that do not exist
* `Parse` for damaged data files (including records that point to unknown ids)
* `Io` for file system problems

The binary prints `error: <message>` to standard error and exits with code 1.

## Why no external crates

The project builds offline with only the standard library, which keeps the
dependency list empty and the learning surface small.
