use std::ffi::OsString;

/// The environment as a lookup: [`env`] in use, a map in tests.
pub type Env<'a> = &'a dyn Fn(&str) -> Option<OsString>;

/// The process environment.
pub fn env(key: &str) -> Option<OsString> {
    std::env::var_os(key)
}

/// `key` when set and not empty.
pub fn set(env: Env, key: &str) -> Option<OsString> {
    env(key).filter(|v| !v.is_empty())
}

#[cfg(test)]
pub(crate) fn with(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
    let m: std::collections::HashMap<String, OsString> = pairs
        .iter()
        .map(|(k, v)| (k.to_string(), OsString::from(v)))
        .collect();
    move |k| m.get(k).cloned()
}
