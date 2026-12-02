use serde::Serialize;

/// One message as a JSON line (the framing of every service socket).
pub fn line<T: Serialize>(m: &T) -> String {
    let mut s = serde_json::to_string(m).unwrap_or_default();
    s.push('\n');
    s
}
