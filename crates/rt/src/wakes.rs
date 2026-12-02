//! Debug wake counters: how often each source woke the process (a timer
//! by its call site, a bus event by its kind, a message, a child process).
//! Off until `enable`; while off a count is one relaxed atomic load, and a
//! key is built only when on.

use std::collections::HashMap;
use std::panic::Location;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

static ON: AtomicBool = AtomicBool::new(false);

fn counts() -> &'static Mutex<HashMap<String, u64>> {
    static COUNTS: OnceLock<Mutex<HashMap<String, u64>>> = OnceLock::new();
    COUNTS.get_or_init(Default::default)
}

/// Starts counting (for the rest of the process).
pub fn enable() {
    ON.store(true, Ordering::Relaxed);
}

pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Counts one wake of `source`.
pub fn count(source: &str) {
    if on() {
        add(source);
    }
}

/// Counts one wake of the source `key` names; `key` runs only when on.
pub fn count_with(key: impl FnOnce() -> String) {
    if on() {
        add(&key());
    }
}

pub(crate) fn count_timer(at: &'static Location<'static>) {
    if on() {
        add(&format!("timer {}:{}", at.file(), at.line()));
    }
}

fn add(key: &str) {
    let mut c = counts().lock().unwrap();
    match c.get_mut(key) {
        Some(n) => *n += 1,
        None => {
            c.insert(key.to_string(), 1);
        }
    }
}

/// The counts since the last `take`, busiest first; starts over.
pub fn take() -> Vec<(String, u64)> {
    let mut v: Vec<_> = std::mem::take(&mut *counts().lock().unwrap())
        .into_iter()
        .collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v
}

/// One report line: each source's rate over `secs`, the busiest `max`.
pub fn report(counts: &[(String, u64)], secs: f64, max: usize) -> String {
    let total: u64 = counts.iter().map(|c| c.1).sum();
    let mut s = format!("wakes: {:.1}/s", total as f64 / secs);
    for (k, n) in counts.iter().take(max) {
        s.push_str(&format!("; {k} {:.1}/s", *n as f64 / secs));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_when_on_and_reports_the_busiest_first() {
        // One test owns the global switch (tests run in parallel).
        count("wakes-test off");
        assert!(!take().iter().any(|(k, _)| k == "wakes-test off"));
        enable();
        count("wakes-test a");
        count_with(|| "wakes-test b".into());
        count_with(|| "wakes-test b".into());
        let got: Vec<_> = take()
            .into_iter()
            .filter(|(k, _)| k.starts_with("wakes-test"))
            .collect();
        assert_eq!(
            got,
            [
                ("wakes-test b".to_string(), 2),
                ("wakes-test a".to_string(), 1)
            ]
        );
        assert_eq!(report(&got, 2.0, 1), "wakes: 1.5/s; wakes-test b 1.0/s");
        smol::block_on(crate::time::sleep(std::time::Duration::from_millis(1)));
        assert!(
            take()
                .iter()
                .any(|(k, _)| k.starts_with("timer ") && k.contains("wakes.rs")),
            "a timer counts by its call site"
        );
    }
}
