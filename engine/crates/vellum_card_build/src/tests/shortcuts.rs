use crate::shortcuts::shortcuts_source;

use super::Scratch;

#[test]
fn a_missing_shortcuts_directory_makes_an_empty_table() {
    let scratch = Scratch::new("shortcuts-missing");
    let source = shortcuts_source(&scratch.0.join("shortcuts"), &scratch.0).unwrap();
    assert!(source.contains("pub static SHORTCUTS: &[&vellum_card::ShortcutDef] = &[\n];"));
}

#[test]
fn each_shortcut_file_is_a_module_in_the_table_and_its_card_names_are_constants() {
    let scratch = Scratch::new("shortcuts-files");
    scratch.write("src/shortcuts/b_loop.rs", "card: Card::Counterspell,");
    scratch.write(
        "src/shortcuts/a_loop.rs",
        "card: Card::AncestralRecall, Card::Counterspell",
    );
    scratch.write("src/shortcuts/notes.txt", "Card::Island");
    let out = scratch.0.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let source = shortcuts_source(&scratch.0.join("src/shortcuts"), &out).unwrap();
    assert!(
        source.contains("#[path = \"../src/shortcuts\"]"),
        "{source}"
    );
    assert!(
        source.contains("    pub mod a_loop;\n    pub mod b_loop;\n"),
        "{source}"
    );
    assert!(
        source.contains("&shortcuts::a_loop::SHORTCUT,\n    &shortcuts::b_loop::SHORTCUT,\n];")
    );
    assert!(
        source.contains(
            "pub const AncestralRecall: &str = vellum_card_names::names::ANCESTRAL_RECALL;"
        )
    );
    assert_eq!(source.matches("pub const Counterspell").count(), 1);
    assert!(
        source.contains(
            "const _: () = shortcuts::a_loop::SHORTCUT.check();\n\
             const _: () = shortcuts::b_loop::SHORTCUT.check();\n"
        ),
        "{source}"
    );
    assert!(!source.contains("Island"), "{source}");
}

#[test]
fn a_shortcut_file_whose_name_is_no_module_fails_the_build() {
    let scratch = Scratch::new("shortcuts-bad-name");
    scratch.write("shortcuts/Big-Loop.rs", "");
    let error = shortcuts_source(&scratch.0.join("shortcuts"), &scratch.0).unwrap_err();
    assert!(error.contains("snake_case"), "{error}");
}
