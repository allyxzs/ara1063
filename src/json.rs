//! Minimal JSON helpers (no external crates): parse corridor objects, escape strings.
use crate::nucleo::Corridor;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

/// Parse {"corridors":[{...}, ...]} (also accepts a bare array).
pub fn parse_corridors(input: &str) -> Result<Vec<Corridor>, String> {
    // Corridor objects sit one level inside a wrapper object, or at the
    // top level of a bare array.
    let target_depth = if input.trim_start().starts_with('[') { 0 } else { 1 };
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == target_depth {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == target_depth {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            out.push(Corridor {
                                name,
                                mode: field_str(obj, "mode").ok_or("missing mode")?,
                                speed_kmh: field_num(obj, "speed_kmh").ok_or("missing speed_kmh")?,
                                conflicts_per_day: field_num(obj, "conflicts_per_day")
                                    .ok_or("missing conflicts_per_day")?,
                                lighting_pct: field_num(obj, "lighting_pct")
                                    .ok_or("missing lighting_pct")?,
                                pedestrians_per_hour: field_num(obj, "pedestrians_per_hour")
                                    .ok_or("missing pedestrians_per_hour")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no corridors found".into());
    }
    Ok(out)
}
