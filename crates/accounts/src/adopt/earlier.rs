//! Earlier copies of a config file next to it: what home-manager
//! leaves when it replaces a file with a store link (`<file>.hm-backup`,
//! or its `backupFileExtension`), an editor's or a user's `.bak`. Only
//! read, never written or removed.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::model::Declared;

/// The endings looked for, as `<file>.<ending>` (and `<file>~`).
pub const ENDINGS: &[&str] = &["hm-backup", "backup", "bak", "old", "orig"];

/// The accounts one earlier copy declared.
#[derive(Clone, Debug, PartialEq)]
pub struct Earlier {
    /// The copy's file name (for the log line).
    pub file: String,
    pub accounts: Vec<Declared>,
}

fn modified(p: &Path) -> Option<SystemTime> {
    let m = std::fs::metadata(p).ok().filter(|m| m.is_file())?;
    m.modified().ok()
}

/// The earlier copies of `file` that exist, newest first.
pub fn copies(file: &Path) -> Vec<PathBuf> {
    let Some(name) = file.file_name().map(|n| n.to_string_lossy().into_owned()) else {
        return Vec::new();
    };
    let mut names: Vec<String> = ENDINGS.iter().map(|e| format!("{name}.{e}")).collect();
    names.push(format!("{name}~"));
    let mut found: Vec<(SystemTime, PathBuf)> = names
        .into_iter()
        .map(|n| file.with_file_name(n))
        .filter_map(|p| Some((modified(&p)?, p)))
        .collect();
    found.sort_by_key(|a| std::cmp::Reverse(a.0));
    found.into_iter().map(|(_, p)| p).collect()
}

/// How an app reads the accounts out of one of its config files' text
/// (`Err`: the copy is skipped with a log line).
pub type Parse<'a> = &'a dyn Fn(&str) -> Result<Vec<Declared>, String>;

/// Reads the earlier copies of every file in `files`, newest first over
/// all of them. `app` prefixes the log lines.
pub fn read(app: &str, files: &[(PathBuf, Parse<'_>)]) -> Vec<Earlier> {
    let mut all: Vec<(SystemTime, Earlier)> = Vec::new();
    for (file, parse) in files {
        for p in copies(file) {
            let (Ok(text), Some(when)) = (std::fs::read_to_string(&p), modified(&p)) else {
                continue;
            };
            match parse(&text) {
                Ok(accounts) => {
                    let file = p
                        .file_name()
                        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                    all.push((when, Earlier { file, accounts }));
                }
                Err(e) => eprintln!("{app}: {}: {e}; not read", p.display()),
            }
        }
    }
    all.sort_by_key(|a| std::cmp::Reverse(a.0));
    all.into_iter().map(|(_, e)| e).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_aged(p: &Path, text: &str, secs_ago: u64) {
        std::fs::write(p, text).unwrap();
        let t = SystemTime::now() - std::time::Duration::from_secs(secs_ago);
        std::fs::File::options()
            .write(true)
            .open(p)
            .unwrap()
            .set_modified(t)
            .unwrap();
    }

    #[test]
    fn finds_the_copies_newest_first() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("music.toml");
        assert!(copies(&f).is_empty());
        write_aged(&d.path().join("music.toml.bak"), "", 100);
        write_aged(&d.path().join("music.toml.hm-backup"), "", 10);
        write_aged(&d.path().join("music.toml.x"), "", 1);
        let names: Vec<_> = copies(&f)
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["music.toml.hm-backup", "music.toml.bak"]);
    }

    #[test]
    fn reads_them_with_the_apps_parser() {
        let d = tempfile::tempdir().unwrap();
        write_aged(&d.path().join("a.toml.hm-backup"), "one", 50);
        write_aged(&d.path().join("b.toml.bak"), "two", 5);
        write_aged(&d.path().join("b.toml.old"), "broken", 1);
        let parse = |t: &str| -> Result<Vec<Declared>, String> {
            if t == "broken" {
                return Err("bad".into());
            }
            Ok(vec![Declared {
                name: t.into(),
                kind: "k".into(),
                fields: Default::default(),
            }])
        };
        let files: [(PathBuf, Parse<'_>); 2] = [
            (d.path().join("a.toml"), &parse),
            (d.path().join("b.toml"), &parse),
        ];
        let got = read("test", &files);
        let names: Vec<_> = got.iter().map(|e| e.file.as_str()).collect();
        assert_eq!(names, ["b.toml.bak", "a.toml.hm-backup"]);
        assert_eq!(got[0].accounts[0].name, "two");
    }
}
