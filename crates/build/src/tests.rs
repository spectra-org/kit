use super::*;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

fn b(exe: &str, id: &str) -> Build {
    Build {
        exe: exe.into(),
        id: id.into(),
    }
}

#[test]
fn compare_tells_installs_rebuilds_and_unknowns_apart() {
    let ours = b("/nix/store/new/bin/.x-wrapped", "1-2.3");
    assert_eq!(compare(&ours, &ours.clone()), Diff::Same);
    assert_eq!(
        compare(&ours, &b("/nix/store/old/bin/.x-wrapped", "9-1.0")),
        Diff::Other
    );
    // The dev checkout against the package.
    assert_eq!(
        compare(&ours, &b("/home/u/spectra/target/debug/x", "1-2.3")),
        Diff::Other
    );
    assert_eq!(
        compare(&ours, &b("/nix/store/new/bin/.x-wrapped", "7-7.7")),
        Diff::Rebuilt
    );
    // A service from before 108: only its id.
    assert_eq!(compare(&ours, &b("", "1-2.3")), Diff::Same);
    assert_eq!(compare(&ours, &b("", "5-5.5")), Diff::Other);
    assert_eq!(compare(&ours, &b("", "")), Diff::Unknown);
    // We don't know our binary: never a mismatch.
    assert_eq!(compare(&Build::default(), &ours), Diff::Unknown);
    assert!(Diff::Other.differs() && Diff::Rebuilt.differs());
    assert!(!Diff::Same.differs() && !Diff::Unknown.differs());
}

#[test]
fn why_names_the_reason() {
    assert_eq!(why(false, Diff::Same, false), Some("another version"));
    assert_eq!(why(true, Diff::Other, false), Some("another install"));
    assert_eq!(why(true, Diff::Rebuilt, false), None);
    assert_eq!(why(true, Diff::Rebuilt, true), Some("another build"));
    assert_eq!(why(true, Diff::Unknown, true), None);
    assert_eq!(why(true, Diff::Same, true), None);
}

#[test]
fn once_asks_once_and_leaves_a_replacement_that_still_differs() {
    let mut o = Once::default();
    assert_eq!(o.ask(10, true), Ask::Replace);
    // The same service on a reconnect: not again.
    assert_eq!(o.ask(10, true), Ask::No);
    // Its replacement still differs: left alone, said once.
    assert_eq!(o.ask(11, true), Ask::Left);
    assert_eq!(o.ask(11, true), Ask::No);
    // A matching one resets; the next mismatch is asked again.
    assert_eq!(o.ask(12, false), Ask::No);
    assert_eq!(o.ask(13, true), Ask::Replace);
}

fn exec(path: &Path, body: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn wrappers_and_path_lead_to_the_real_executable() {
    let t = tempfile::tempdir().unwrap();
    let bin = t.path().join("store/pkg/bin");
    exec(&bin.join("x"), "#!/bin/sh\nexec .x-wrapped\n");
    exec(&bin.join(".x-wrapped"), "real");
    let real = bin.join(".x-wrapped").canonicalize().unwrap();
    assert_eq!(real_exe(&bin.join("x"), None), Some(real.clone()));
    // By name on PATH, through a profile symlink.
    let profile = t.path().join("profile/bin");
    std::fs::create_dir_all(&profile).unwrap();
    std::os::unix::fs::symlink(bin.join("x"), profile.join("x")).unwrap();
    let path = std::env::join_paths([t.path().join("none"), profile.clone()]).unwrap();
    assert_eq!(real_exe(Path::new("x"), Some(&path)), Some(real.clone()));
    assert_eq!(real_exe(Path::new("x"), None), None);
    assert_eq!(real_exe(&t.path().join("gone"), None), None);
    // Unwrapped: itself.
    exec(&bin.join("y"), "y");
    assert_eq!(
        real_exe(&bin.join("y"), None),
        Some(bin.join("y").canonicalize().unwrap())
    );
    let w = Build::of_file(&real);
    assert_eq!(w.exe, real.to_string_lossy());
    assert!(!w.id.is_empty());
    assert_eq!(Build::of_file(&t.path().join("gone")), Build::default());
}

/// Run as a child (`PROBE` set): prints the child's own build.
#[test]
fn probe() {
    if std::env::var_os("SPECTRA_BUILD_PROBE").is_some() {
        let r = Build::running();
        println!("PROBE\t{}\t{}\t", r.exe, r.id);
    }
}

/// What a copy of this test binary reports about itself.
fn running_build_of(exe: &Path) -> Build {
    let out = Command::new(exe)
        .args(["--exact", "tests::probe", "--nocapture", "--test-threads=1"])
        .env("SPECTRA_BUILD_PROBE", "1")
        .output()
        .unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    let l = s
        .lines()
        .find_map(|l| l.split_once("PROBE\t").map(|(_, r)| r))
        .unwrap_or_else(|| panic!("no probe line from {}: {s}", exe.display()));
    let mut f = l.split('\t');
    let (exe, id) = (f.next().unwrap(), f.next().unwrap());
    b(exe, id)
}

fn copy_exec(from: &Path, to: &Path) {
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    let tmp = to.with_extension("new");
    std::fs::copy(from, &tmp).unwrap();
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755)).unwrap();
    // A new file (new inode), as cargo and Nix make one.
    std::fs::rename(&tmp, to).unwrap();
}

/// End to end (108): two "installs" of one binary in temp dirs, one of them
/// behind a Nix-style wrapper, and a rebuild in place. A running copy's own
/// view (`/proc/self/exe`) against what a client derives from the path.
#[test]
fn two_builds_in_temp_dirs() {
    let me = std::env::current_exe().unwrap();
    let t = tempfile::tempdir().unwrap();
    let a = t.path().join("a/bin/.svc-wrapped");
    let b_ = t.path().join("b/bin/svc");
    copy_exec(&me, &a);
    copy_exec(&me, &b_);
    exec(
        &t.path().join("a/bin/svc"),
        &format!("#!/bin/sh\nexec {} \"$@\"\n", a.display()),
    );
    let wrapper_a = t.path().join("a/bin/svc");

    // The service runs from install A (through its wrapper).
    let running_a = running_build_of(&wrapper_a);
    assert_eq!(running_a, Build::of_file(&a));
    // A client of the same install: the same build.
    assert_eq!(
        compare(&Build::of_binary(&wrapper_a), &running_a),
        Diff::Same
    );
    // A client of install B: another install.
    assert_eq!(compare(&Build::of_binary(&b_), &running_a), Diff::Other);
    // Install A rebuilt in place: the same path, a new file.
    copy_exec(&me, &a);
    assert_eq!(
        compare(&Build::of_binary(&wrapper_a), &running_a),
        Diff::Rebuilt
    );
    // And the new one, running, matches.
    let again = running_build_of(&wrapper_a);
    assert_eq!(compare(&Build::of_binary(&wrapper_a), &again), Diff::Same);
}
