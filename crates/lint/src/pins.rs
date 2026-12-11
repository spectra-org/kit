//! Cross-repo pins (145): a repo names each Spectra repo it uses twice, as
//! Cargo git dependencies (`tag = "v…"`) and as a flake input
//! (`?ref=refs/tags/v…`); both, and the two locks, must name one tag (or, between releases, its master branch: `branch = "master"`, `?ref=master`; or one commit, `rev`). A local
//! override in flake.lock (tools/workspace, the export's dry run) is skipped.

use std::collections::BTreeMap;
use std::path::Path;

use crate::walk;

const ORG: &str = "github.com/spectra-org/";

/// repo -> [(where, tag)]
type Pins = BTreeMap<String, Vec<(String, String)>>;

/// The quoted value after `key` in `line` (`key = "v"`, `"key": "v"`).
fn value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let i = line.find(key)?;
    let rest = line[i + key.len()..].trim_start_matches(['"', ' ', '=', ':']);
    rest.split('"').next()
}

/// The repo a URL names under the org, and the rest after it.
fn repo_of(url: &str) -> Option<(&str, &str)> {
    let rest = &url[url.find(ORG)? + ORG.len()..];
    let end = rest.find(['?', '#', '"', '/']).unwrap_or(rest.len());
    Some((&rest[..end], &rest[end..]))
}

fn cargo_toml(rel: &str, text: &str, pins: &mut Pins, bad: &mut Vec<String>) {
    for (n, line) in text.lines().enumerate() {
        let Some(git) = value(line, "git") else {
            continue;
        };
        let Some((repo, _)) = repo_of(git) else {
            continue;
        };
        match value(line, "tag")
            .or_else(|| value(line, "rev"))
            .or_else(|| value(line, "branch").filter(|b| *b == "master"))
        {
            Some(t) => pins
                .entry(repo.into())
                .or_default()
                .push((format!("{rel}:{}", n + 1), t.into())),
            None => bad.push(format!("{rel}:{}: {repo} is not pinned to a tag", n + 1)),
        }
    }
}

fn cargo_lock(text: &str, pins: &mut Pins) {
    for line in text.lines().filter(|l| l.starts_with("source = ")) {
        let Some((repo, rest)) = repo_of(line) else {
            continue;
        };
        if let Some(t) = value(rest, "?tag=")
            .or_else(|| value(rest, "?rev="))
            .or_else(|| value(rest, "?branch="))
            .map(|t| t.split('#').next().unwrap_or(t))
        {
            pins.entry(repo.into())
                .or_default()
                .push(("Cargo.lock".into(), t.into()));
        }
    }
}

fn flake_nix(text: &str, pins: &mut Pins) {
    for (n, line) in text.lines().enumerate() {
        let Some((repo, rest)) = repo_of(line) else {
            continue;
        };
        let tag = rest
            .split_once("ref=refs/tags/")
            .or_else(|| rest.split_once("rev="))
            .or_else(|| rest.split_once("ref="))
            .map(|(_, t)| t)
            .map(|t| t.split(['"', '&']).next().unwrap_or(t));
        let tag = tag.map_or_else(|| "(no tag)".to_string(), str::to_string);
        pins.entry(repo.into())
            .or_default()
            .push((format!("flake.nix:{}", n + 1), tag));
    }
}

/// The `"original"` objects of flake.lock that name a repo of the org.
fn flake_lock(text: &str, pins: &mut Pins) {
    let mut rest = text;
    while let Some(i) = rest.find("\"original\": {") {
        let body = &rest[i..];
        let end = body.find('}').unwrap_or(body.len());
        let obj = &body[..end];
        rest = &body[end..];
        let url = value(obj, "\"url\"").unwrap_or("");
        let gh = value(obj, "\"owner\"") == Some("spectra-org");
        let repo = if gh {
            value(obj, "\"repo\"").map(str::to_string)
        } else {
            repo_of(url).map(|(r, _)| r.to_string())
        };
        let Some(repo) = repo else { continue };
        let tag = value(obj, "\"rev\"")
            .or_else(|| value(obj, "\"ref\""))
            .unwrap_or("(no tag)");
        let tag = tag.strip_prefix("refs/tags/").unwrap_or(tag);
        pins.entry(repo)
            .or_default()
            .push(("flake.lock".into(), tag.into()));
    }
}

pub fn check(root: &Path) -> Vec<String> {
    let mut pins = Pins::new();
    let mut bad = Vec::new();
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap_or_default();
    let mut tomls = Vec::new();
    walk::files(root, &mut tomls);
    tomls.retain(|p| p.ends_with("Cargo.toml") && !walk::rel(root, p).contains("/fixtures/"));
    tomls.sort();
    for p in &tomls {
        let text = std::fs::read_to_string(p).unwrap_or_default();
        cargo_toml(&walk::rel(root, p), &text, &mut pins, &mut bad);
    }
    let cargo: Vec<String> = pins.keys().cloned().collect();
    let flake = read("flake.nix");
    let mut inputs = Pins::new();
    flake_nix(&flake, &mut inputs);
    for r in &cargo {
        if root.join("flake.nix").exists() && !inputs.contains_key(r) {
            bad.push(format!(
                "Cargo.toml uses {r}, flake.nix has no {r} input at the same tag"
            ));
        }
    }
    for (r, v) in inputs {
        pins.entry(r).or_default().extend(v);
    }
    cargo_lock(&read("Cargo.lock"), &mut pins);
    flake_lock(&read("flake.lock"), &mut pins);
    for (repo, at) in &pins {
        let mut tags: Vec<&str> = at.iter().map(|(_, t)| t.as_str()).collect();
        tags.sort();
        tags.dedup();
        if tags.len() > 1 {
            let list: Vec<String> = at.iter().map(|(w, t)| format!("{w} {t}")).collect();
            bad.push(format!(
                "{repo} is pinned to {}: one tag everywhere ({})",
                tags.join(" and "),
                list.join(", ")
            ));
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOML: &str = "a = { git = \"https://github.com/spectra-org/kit\", tag = \"v0.3.0\" }\n";
    const FLAKE: &str =
        "kit = {\n url = \"git+https://github.com/spectra-org/kit?ref=refs/tags/v0.3.0\";\n";
    const LOCK: &str = "source = \"git+https://github.com/spectra-org/kit?tag=v0.3.0#abc\"\n";
    const FLOCK: &str = "\"original\": {\n \"ref\": \"refs/tags/v0.3.0\",\n \"type\": \"git\",\n \"url\": \"https://github.com/spectra-org/kit\"\n }";

    fn pins(toml: &str, flake: &str, lock: &str, flock: &str) -> (Pins, Vec<String>) {
        let (mut p, mut bad) = (Pins::new(), Vec::new());
        cargo_toml("c/Cargo.toml", toml, &mut p, &mut bad);
        flake_nix(flake, &mut p);
        cargo_lock(lock, &mut p);
        flake_lock(flock, &mut p);
        (p, bad)
    }

    #[test]
    fn reads_all_four() {
        let (p, bad) = pins(TOML, FLAKE, LOCK, FLOCK);
        assert!(bad.is_empty());
        let tags: Vec<&str> = p["kit"].iter().map(|(_, t)| t.as_str()).collect();
        assert_eq!(tags, ["v0.3.0"; 4]);
    }

    #[test]
    fn a_commit_pin_reads_like_a_tag() {
        let r = "0123abc";
        let (p, bad) = pins(
            &format!("a = {{ git = \"https://github.com/spectra-org/kit\", rev = \"{r}\" }}\n"),
            &format!("kit = {{\n url = \"git+https://github.com/spectra-org/kit?rev={r}\";\n"),
            &format!("source = \"git+https://github.com/spectra-org/kit?rev={r}#{r}\"\n"),
            &format!(
                "\"original\": {{\n \"rev\": \"{r}\",\n \"type\": \"git\",\n \"url\": \"https://github.com/spectra-org/kit\"\n }}"
            ),
        );
        assert!(bad.is_empty(), "{bad:?}");
        let at: Vec<&str> = p["kit"].iter().map(|(_, t)| t.as_str()).collect();
        assert_eq!(at, [r; 4]);
    }

    #[test]
    fn the_master_branch_reads_like_a_tag() {
        let (p, bad) = pins(
            "a = { git = \"https://github.com/spectra-org/kit\", branch = \"master\" }\n",
            "kit = {\n url = \"git+https://github.com/spectra-org/kit?ref=master\";\n",
            "source = \"git+https://github.com/spectra-org/kit?branch=master#abc\"\n",
            "\"original\": {\n \"ref\": \"master\",\n \"type\": \"git\",\n \"url\": \"https://github.com/spectra-org/kit\"\n }",
        );
        assert!(bad.is_empty(), "{bad:?}");
        let at: Vec<&str> = p["kit"].iter().map(|(_, t)| t.as_str()).collect();
        assert_eq!(at, ["master"; 4]);
    }

    #[test]
    fn a_local_override_in_the_lock_is_skipped() {
        let local = "\"original\": {\n \"type\": \"git\",\n \"url\": \"file:///x/kit\"\n }";
        let (p, _) = pins("", "", "", local);
        assert!(p.is_empty());
    }

    #[test]
    fn an_untagged_git_dependency_is_a_problem() {
        let (_, bad) = pins(
            "a = { git = \"https://github.com/spectra-org/kit\", branch = \"main\" }",
            "",
            "",
            "",
        );
        assert_eq!(bad.len(), 1);
    }

    #[test]
    fn a_mismatch_fails() {
        let d = std::env::temp_dir().join(format!("spectra-lint-pins-{}", std::process::id()));
        std::fs::create_dir_all(d.join("c")).unwrap();
        std::fs::write(d.join("c/Cargo.toml"), TOML).unwrap();
        std::fs::write(d.join("flake.nix"), FLAKE).unwrap();
        assert!(check(&d).is_empty());
        std::fs::write(d.join("flake.nix"), FLAKE.replace("v0.3.0", "v0.3.1")).unwrap();
        let bad = check(&d);
        assert_eq!(bad.len(), 1, "{bad:?}");
        assert!(bad[0].contains("v0.3.0 and v0.3.1"), "{bad:?}");
        std::fs::write(d.join("flake.nix"), "").unwrap();
        assert!(check(&d)[0].contains("no kit input"));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
