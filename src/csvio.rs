//! Minimal CSV reading and writing.
//!
//! Supports commas, double-quoted fields and doubled quotes inside them.
//! Multi-line fields are not supported: every record is one line.

use crate::model::RegisterError;

/// Splits one CSV line into fields.
pub fn parse_line(line: &str) -> Result<Vec<String>, RegisterError> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    current.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                current.push(c);
            }
        } else if c == '"' && current.is_empty() {
            in_quotes = true;
        } else if c == ',' {
            fields.push(std::mem::take(&mut current));
        } else {
            current.push(c);
        }
    }
    if in_quotes {
        return Err(RegisterError::Parse(format!("unterminated quote in line: {}", line)));
    }
    fields.push(current);
    Ok(fields)
}

/// Quotes a field only when it needs it.
pub fn escape_field(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// Joins fields into one CSV line (no trailing newline).
pub fn write_line(fields: &[&str]) -> String {
    fields
        .iter()
        .map(|f| escape_field(f))
        .collect::<Vec<_>>()
        .join(",")
}

/// Parses a whole file: the first non-blank line is the header and is skipped,
/// blank lines are ignored. Returns the data rows.
pub fn parse_text(text: &str) -> Result<Vec<Vec<String>>, RegisterError> {
    let mut rows = Vec::new();
    let mut seen_header = false;
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        if !seen_header {
            seen_header = true;
            continue;
        }
        rows.push(parse_line(line)?);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_and_quoted_fields() {
        assert_eq!(parse_line("a,b,c").unwrap(), vec!["a", "b", "c"]);
        assert_eq!(
            parse_line("1,\"Rahman, A.\",\"say \"\"hi\"\"\"").unwrap(),
            vec!["1", "Rahman, A.", "say \"hi\""]
        );
    }

    #[test]
    fn keeps_empty_fields() {
        assert_eq!(parse_line("a,,c,").unwrap(), vec!["a", "", "c", ""]);
    }

    #[test]
    fn unterminated_quote_is_an_error() {
        assert!(parse_line("1,\"oops").is_err());
    }

    #[test]
    fn write_then_parse_round_trips() {
        let line = write_line(&["7", "Hasan, \"Tipu\"", "Dhaka"]);
        assert_eq!(parse_line(&line).unwrap(), vec!["7", "Hasan, \"Tipu\"", "Dhaka"]);
    }

    #[test]
    fn parse_text_skips_header_and_blank_lines() {
        let rows = parse_text("id,name\n\n1,Ana\r\n2,Bo\n").unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1][1], "Bo");
    }
}
