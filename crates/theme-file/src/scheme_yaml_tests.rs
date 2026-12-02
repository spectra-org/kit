use super::*;

/// base16-schemes' catppuccin-macchiato.yaml (tinted-theming format).
const MACCHIATO: &str = r##"system: "base16"
name: "Catppuccin Macchiato"
author: "https://github.com/catppuccin/catppuccin"
variant: "dark"
palette:
  base00: "#24273a" # base
  base01: "#363a4f" # surface0
  base02: "#494d64" # surface1
  base03: "#6e738d" # overlay0
  base04: "#a5adcb" # subtext0
  base05: "#cad3f5" # text
  base06: "#f4dbd6" # rosewater
  base07: "#b7bdf8" # lavender
  base08: "#ed8796" # red
  base09: "#f5a97f" # peach
  base0A: "#eed49f" # yellow
  base0B: "#a6da95" # green
  base0C: "#8bd5ca" # teal
  base0D: "#8aadf4" # blue
  base0E: "#c6a0f6" # mauve
  base0F: "#f0c6c6" # flamingo
"##;

/// The older base16 format: top-level keys, hex without `#`, no variant.
const LEGACY_LIGHT: &str = "scheme: 'Paper'\nauthor: x\n\
base00: \"F2EEDE\"\nbase01: \"EAE4CC\"\nbase02: \"D6D0B9\"\nbase03: \"9C9681\"\n\
base04: \"756F5D\"\nbase05: \"2A2826\"\nbase06: \"1D1C1B\"\nbase07: \"101010\"\n\
base08: \"AA3731\"\nbase09: \"CB9000\"\nbase0A: \"BA8800\"\nbase0B: \"448C27\"\n\
base0C: \"0083B2\"\nbase0D: \"325CC0\"\nbase0E: \"7A3E9D\"\nbase0F: \"AA3731\"\n";

#[test]
fn parses_the_tinted_theming_format() {
    let s = parse(MACCHIATO).unwrap();
    assert_eq!(s.name.as_deref(), Some("Catppuccin Macchiato"));
    assert!(s.dark);
    assert_eq!(s.base16.len(), 16);
    assert_eq!(s.base16["base00"], "#24273a");
    assert_eq!(s.base16["base0F"], "#f0c6c6");
}

#[test]
fn parses_the_legacy_format_and_guesses_light_from_base00() {
    let s = parse(LEGACY_LIGHT).unwrap();
    assert_eq!(s.name.as_deref(), Some("Paper"));
    assert!(!s.dark, "no variant: a light base00 means light");
    assert_eq!(s.base16["base00"], "#f2eede");
}

#[test]
fn the_variant_wins_over_the_guess() {
    let s = parse(&MACCHIATO.replace("variant: \"dark\"", "variant: light")).unwrap();
    assert!(!s.dark);
}

#[test]
fn a_missing_or_bad_colour_is_an_error() {
    let e = parse(&MACCHIATO.replace("  base0F: \"#f0c6c6\" # flamingo\n", "")).unwrap_err();
    assert!(e.contains("base0F"), "{e}");
    let e = parse(&MACCHIATO.replace("#f0c6c6", "#f0c6")).unwrap_err();
    assert!(e.contains("base0F"), "{e}");
    assert!(parse("not: [yaml").is_err());
}

#[test]
fn roles_are_complete_and_follow_base16_rs() {
    let s = parse(MACCHIATO).unwrap();
    let r = roles(&s.base16, s.dark);
    for role in ROLES {
        assert!(base16::is_hex(&r[role]), "{role}");
    }
    // The inverse of `base16::from_roles`: these give the same base16 block back.
    assert_eq!(base16::from_roles(&r).unwrap(), s.base16);
    // Dark: the lowest surfaces and the on-colours are darker than base00.
    assert_eq!(r["surfaceContainer"], "#1e2030");
    assert!(r["surfaceContainerLowest"].as_str() < "#1e2030");
    assert_eq!(r["onPrimary"], r["surfaceContainerLowest"]);
}

#[test]
fn light_roles_go_lighter() {
    let s = parse(LEGACY_LIGHT).unwrap();
    let r = roles(&s.base16, s.dark);
    let lum = |h: &str| u32::from_str_radix(&h[1..3], 16).unwrap();
    assert!(lum(&r["surfaceContainerLowest"]) > lum(&r["surface"]));
    assert_eq!(r["onSurface"], "#2a2826");
}
