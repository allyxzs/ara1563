//! Minimal JSON helpers (no external crates): parse mark objects, escape strings.
use crate::nucleo::{Input, Mark};

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    // handle escaped quotes minimally
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(n) = chars.next() {
                out.push(n);
            }
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}
fn field_bool(obj: &str, key: &str) -> bool {
    let pat = format!("\"{}\"", key);
    if let Some(i) = obj.find(&pat) {
        let rest = obj[i + pat.len()..].trim_start();
        if let Some(rest) = rest.strip_prefix(':') {
            return rest.trim_start().starts_with("true");
        }
    }
    false
}
fn field_num(obj: &str, key: &str) -> i64 {
    let pat = format!("\"{}\"", key);
    if let Some(i) = obj.find(&pat) {
        let rest = obj[i + pat.len()..].trim_start();
        if let Some(rest) = rest.strip_prefix(':') {
            let rest = rest.trim_start();
            let mut end = 0;
            for (j, c) in rest.char_indices() {
                if c.is_ascii_digit() || c == '-' {
                    end = j + c.len_utf8();
                } else {
                    break;
                }
            }
            return rest[..end].parse().unwrap_or(0);
        }
    }
    0
}

/// Parse {"reference_date":"...","marks":[{...}, ...]}.
pub fn parse_input(input: &str) -> Result<Input, String> {
    let reference_date =
        field_str(input, "reference_date").unwrap_or_else(|| "2026-12-18".to_string());
    let mut marks = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            marks.push(Mark {
                                name,
                                classes: field_str(obj, "classes").unwrap_or_default(),
                                goods: field_str(obj, "goods").unwrap_or_default(),
                                status: field_str(obj, "status").unwrap_or_else(|| "idea".into()),
                                searched_exact: field_bool(obj, "searched_exact"),
                                searched_similar: field_bool(obj, "searched_similar"),
                                classes_defined: field_bool(obj, "classes_defined"),
                                owner_defined: field_bool(obj, "owner_defined"),
                                specimen_ready: field_bool(obj, "specimen_ready"),
                                conflicts_resolved: field_bool(obj, "conflicts_resolved"),
                                conflicts_count: field_num(obj, "conflicts_count"),
                                renewal_date: field_str(obj, "renewal_date").unwrap_or_default(),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if marks.is_empty() {
        return Err("no marks found".into());
    }
    Ok(Input {
        reference_date,
        marks,
    })
}
