//! Bakes the path of qs into dev builds (`SPECTRA_QS_FALLBACK`), so
//! `<app> app` finds Quickshell from a terminal outside the dev shell.
//! Builds run in the dev shell or the Nix build, where qs is on PATH; an
//! explicit `SPECTRA_QS_FALLBACK` in the build environment (the dev shell
//! sets it) wins. Nothing found: nothing baked.
fn main() {
    println!("cargo:rerun-if-env-changed=PATH");
    println!("cargo:rerun-if-env-changed=SPECTRA_QS_FALLBACK");
    let found = std::env::var("SPECTRA_QS_FALLBACK")
        .ok()
        .filter(|p| !p.is_empty())
        .or_else(|| {
            let path = std::env::var_os("PATH")?;
            std::env::split_paths(&path)
                .map(|d| d.join("qs"))
                .find(|c| c.is_file())
                .map(|c| c.to_string_lossy().into_owned())
        });
    if let Some(p) = found {
        println!("cargo:rustc-env=SPECTRA_QS_FALLBACK={p}");
    }
}
