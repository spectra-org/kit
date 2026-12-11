use std::collections::BTreeMap;

use super::*;

/// Spectra's shipped Catppuccin Macchiato roles (crates/theme-file/schemes).
fn catppuccin_roles() -> BTreeMap<String, String> {
    let text = include_str!("../schemes/catppuccin-macchiato.json");
    serde_json::from_str(text).unwrap()
}

/// base16-schemes' catppuccin-macchiato.yaml, what Stylix renders.
const STYLIX: [&str; 16] = [
    "#24273a", "#363a4f", "#494d64", "#6e738d", "#a5adcb", "#cad3f5", "#f4dbd6", "#b7bdf8",
    "#ed8796", "#f5a97f", "#eed49f", "#a6da95", "#8bd5ca", "#8aadf4", "#c6a0f6", "#f0c6c6",
];

#[test]
fn roles_give_stylix_catppuccin_but_flamingo() {
    let b = base16::from_roles(&catppuccin_roles()).unwrap();
    for (i, k) in base16::KEYS.iter().enumerate().take(15) {
        assert_eq!(b[*k], STYLIX[i], "{k}");
    }
    // No flamingo role: pink stands in; the shipped scheme brings its own block.
    assert_eq!(b["base0F"], "#f5bde6");
}

#[test]
fn a_missing_role_gives_none() {
    let mut r = catppuccin_roles();
    r.remove("surface");
    assert!(base16::from_roles(&r).is_none());
}

#[test]
fn block_must_be_complete_hex() {
    let mut v = serde_json::Map::new();
    for (i, k) in base16::KEYS.iter().enumerate() {
        v.insert(k.to_string(), STYLIX[i].to_uppercase().into());
    }
    let b = base16::from_block(&serde_json::Value::Object(v.clone())).unwrap();
    assert_eq!(b["base0F"], "#f0c6c6", "lower-cased");
    v.insert("base03".into(), "red".into());
    assert!(base16::from_block(&serde_json::Value::Object(v)).is_none());
}

#[test]
fn writes_the_current_version_and_reads_it_back() {
    let t = ThemeFile {
        scheme: "x".into(),
        mode: "light".into(),
        colours: catppuccin_roles(),
        base16: base16::from_roles(&catppuccin_roles()).unwrap(),
        transition: true,
        style: Some("filled".into()),
        ..Default::default()
    };
    let json = t.to_json();
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["version"], VERSION);
    let back = ThemeFile::parse(&json).unwrap();
    assert_eq!(back.version, VERSION);
    assert_eq!(back.base16, t.base16);
    assert_eq!(back.mode, "light");
}

#[test]
fn a_preview_is_written_only_while_one_is_live() {
    let t = ThemeFile {
        colours: catppuccin_roles(),
        ..Default::default()
    };
    assert!(!t.to_json().contains("preview"), "a pick: no key");
    assert!(!ThemeFile::parse(&t.to_json()).unwrap().preview);
    let p = ThemeFile { preview: true, ..t };
    assert!(ThemeFile::parse(&p.to_json()).unwrap().preview);
}

#[test]
fn an_old_file_gets_base16_from_its_roles() {
    let old = serde_json::json!({
        "scheme": "catppuccin-macchiato",
        "colours": catppuccin_roles(),
        "style": "filled", "font": "Rubik", "transition": true,
        "unknown": [1, 2]
    });
    let t = ThemeFile::parse(&old.to_string()).unwrap();
    assert_eq!(t.version, 0);
    assert_eq!(t.mode, "dark");
    assert_eq!(t.base16["base00"], "#24273a");
}

#[test]
fn newer_and_broken_files_are_refused() {
    assert_eq!(ThemeFile::parse(r#"{"version": 2}"#), Err(Error::Newer(2)));
    assert!(matches!(ThemeFile::parse("{"), Err(Error::Invalid(_))));
}

#[test]
fn theme_source_reads_the_four_words_and_defaults_to_auto() {
    #[derive(serde::Deserialize)]
    struct C {
        #[serde(default)]
        theme: crate::ThemeSettings,
    }
    let read = |t: &str| serde_json::from_str::<C>(t).map(|c| c.theme.source);
    assert_eq!(read("{}").unwrap(), crate::ThemeSource::Auto);
    for w in ["auto", "spectra", "desktop", "builtin"] {
        let s = read(&format!("{{\"theme\":{{\"source\":\"{w}\"}}}}")).unwrap();
        assert_eq!(s.as_str(), w);
    }
    assert!(read("{\"theme\":{\"source\":\"kde\"}}").is_err());
    assert!(read("{\"theme\":{\"sauce\":\"auto\"}}").is_err());
}
