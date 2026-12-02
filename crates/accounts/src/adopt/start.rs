//! Adoption and the lost-account restore in one go, at an app service's
//! start with a config that loaded: reads the app's file, adopts,
//! brings lost accounts back from earlier copies of the config, saves and
//! logs. Never over a file that could not be read; never writes the config.

use std::path::Path;

use super::earlier::Earlier;
use super::{Adoption, adopt, log_line, restore};
use crate::model::Declared;
use crate::store;

/// `earlier` is only called when the restore has not run yet.
pub fn at_start(
    app: &str,
    file: &Path,
    declared: &[Declared],
    earlier: impl FnOnce() -> Vec<Earlier>,
    used_before: bool,
    config: &str,
) {
    let mut s = match store::read(file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{app}: {}: {e}; not adopting", file.display());
            return;
        }
    };
    let adopted = match adopt(&mut s, declared, used_before) {
        Adoption::Done => None,
        Adoption::Ran(names) => Some(names),
    };
    let restored = (!s.restored)
        .then(|| restore::restore(&mut s, declared, &earlier(), used_before))
        .flatten();
    if adopted.is_none() && restored.is_none() {
        return;
    }
    if let Err(e) = store::save(file, &s) {
        eprintln!("{app}: {}: {e}", file.display());
        return;
    }
    let lines = [
        log_line(app, &adopted.unwrap_or_default(), config),
        restore::log_line(app, &restored.unwrap_or_default()),
    ];
    for l in lines.into_iter().flatten() {
        eprintln!("{l}");
    }
}
