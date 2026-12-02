{
    description = "Spectra's kit: the Rust kits, the QML kit and the Nix module helpers its shell and apps share";

    inputs = {
        nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
        flake-parts = {
            url = "github:hercules-ci/flake-parts";
            inputs.nixpkgs-lib.follows = "nixpkgs";
        };
        import-tree.url = "github:vic/import-tree";
        # Dependencies build once per Cargo.lock; a Rust edit rebuilds only our crates.
        crane.url = "github:ipetkov/crane";
        git-hooks = {
            url = "github:cachix/git-hooks.nix";
            inputs = {
                flake-compat.follows = "";
                nixpkgs.follows = "nixpkgs";
            };
        };
        treefmt-nix = {
            url = "github:numtide/treefmt-nix";
            inputs.nixpkgs.follows = "nixpkgs";
        };
    };

    # One flake-parts module per concern under nix/flake/.
    outputs = inputs: inputs.flake-parts.lib.mkFlake {inherit inputs;} (inputs.import-tree ./nix/flake);
}
