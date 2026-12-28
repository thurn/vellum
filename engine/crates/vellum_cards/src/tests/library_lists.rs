//! The rules library's scenarios reach the oracles only through the `BY_CARD` lists that
//! [`crate::library::by_card`] reads, so a scenario constant missing from them would never be
//! played, and nothing else would fail.

use std::path::{Path, PathBuf};

/// The `.rs` files under `dir`, recursively.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The text of a file's `BY_CARD` list, or the empty string if it has none.
fn by_card(path: &Path) -> String {
    let Ok(text) = std::fs::read_to_string(path) else {
        return String::new();
    };
    let Some(start) = text
        .find("static BY_CARD")
        .or_else(|| text.find("const BY_CARD"))
    else {
        return String::new();
    };
    // The first `];` closes the list, whether `rustfmt` left it on one line or not.
    let end = text[start..]
        .find("];")
        .map_or(text.len(), |end| start + end);
    text[start..end].to_owned()
}

/// Whether a `BY_CARD` list names the local constant `name`. A path such as `names::HIGH_TIDE`
/// is one token, so a card constant does not count for a scenario constant of the same name.
fn lists(by_card: &str, name: &str) -> bool {
    by_card
        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'))
        .any(|token| token == name)
}

/// A private submodule's scenarios may be listed by its parent module, re-exported
/// (`library/costs/convoke.rs` by `library/costs.rs`) or by path, as `convoke::SCENARIOS`, so
/// its parent's list counts as well.
#[test]
fn every_library_scenario_constant_is_in_a_by_card_list() {
    let root = vellum_test_files::root()
        .unwrap()
        .join("engine/crates/vellum_cards/src/library");
    let mut files = Vec::new();
    sources(&root, &mut files);
    let mut missing = Vec::new();
    for path in &files {
        let text = std::fs::read_to_string(path).unwrap();
        let own = by_card(path);
        let dir = path.parent().unwrap();
        let parent = if path.ends_with("mod.rs") {
            dir.parent().unwrap().join("mod.rs")
        } else if dir.join("mod.rs").exists() {
            dir.join("mod.rs")
        } else {
            dir.with_extension("rs")
        };
        let parent = by_card(&parent);
        let module = path.file_stem().unwrap().to_str().unwrap();
        for line in text.lines() {
            let Some(rest) = line.split_once("const ").map(|(_, rest)| rest) else {
                continue;
            };
            let Some((name, ty)) = rest.split_once(':') else {
                continue;
            };
            if !ty.trim_start().starts_with("&[Scenario]") || line.starts_with(' ') {
                continue;
            }
            let by_path = format!("{module}::{name}");
            if !lists(&own, name) && !lists(&parent, name) && !lists(&parent, &by_path) {
                missing.push(format!(
                    "{}: {name}",
                    path.strip_prefix(&root).unwrap().display()
                ));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "scenario constants in no BY_CARD list, so no oracle plays them: {missing:#?}"
    );
}
