{
    # The QML kit as files (the shell and the app packages copy it in), its fonts,
    # the tree checks every repo runs (spectra-lint), and the Nix module helpers
    # the shell's and the apps' modules import.
    flake.lib.modules = ../modules;
    perSystem = {pkgs, ...}: {
        packages = {
            spectra-qml-kit = pkgs.callPackage ../../qml/nix/package.nix {};
            fonts = pkgs.callPackage ../../qml/nix/fonts.nix {};
            # std only: plain rustc, so a repo's `lint` check builds it in seconds.
            spectra-lint = pkgs.runCommandCC "spectra-lint" {nativeBuildInputs = [pkgs.rustc];} ''
                rustc --edition 2024 -O --crate-type lib --crate-name spectra_lint ${../../crates/lint/src}/lib.rs -o libspectra_lint.rlib
                mkdir -p $out/bin
                rustc --edition 2024 -O ${../../crates/lint/src}/main.rs --extern spectra_lint=libspectra_lint.rlib -o $out/bin/spectra-lint
            '';
        };
    };
}
