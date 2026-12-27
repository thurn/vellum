//! Assemble the rules tests' card table from their set dependencies.

use std::{env, fmt::Write as _, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=Cargo.toml");
    let manifest = include_str!("Cargo.toml")
        .parse::<toml_edit::DocumentMut>()
        .unwrap();
    let sets = manifest["target"]["cfg(not(lint_only))"]["dev-dependencies"]
        .as_table()
        .unwrap();
    let mut cards = String::new();
    let mut store = String::new();
    // Clippy omits the set dependencies and never runs the tests.
    if env::var_os("CARGO_CFG_LINT_ONLY").is_none() {
        for (name, _) in sets {
            if name.starts_with("cards_") {
                writeln!(cards, "    &{name}::CARDS,").unwrap();
                writeln!(store, "    &{name}::STORE_CARDS,").unwrap();
            }
        }
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(
        out.join("cards.rs"),
        format!("CardTable::of_parts(&[{cards}], &[{store}])"),
    )
    .unwrap();
}
