//! Tiny ISO date validation (no external crates).

use crate::model::RegisterError;

fn is_leap(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Checks that `text` is a real calendar date written as `YYYY-MM-DD`.
pub fn validate_date(text: &str) -> Result<(), RegisterError> {
    let bad = || RegisterError::Invalid(format!("'{}' is not a valid date, use YYYY-MM-DD", text));
    let parts: Vec<&str> = text.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return Err(bad());
    }
    let year: u32 = parts[0].parse().map_err(|_| bad())?;
    let month: u32 = parts[1].parse().map_err(|_| bad())?;
    let day: u32 = parts[2].parse().map_err(|_| bad())?;
    if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return Err(bad());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_real_dates() {
        assert!(validate_date("2026-12-28").is_ok());
        assert!(validate_date("2024-02-29").is_ok());
    }

    #[test]
    fn rejects_bad_dates() {
        assert!(validate_date("2026-02-29").is_err());
        assert!(validate_date("2026-13-01").is_err());
        assert!(validate_date("28-12-2026").is_err());
        assert!(validate_date("2026-1-5").is_err());
        assert!(validate_date("hello").is_err());
    }
}
