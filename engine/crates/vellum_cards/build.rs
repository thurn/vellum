//! Lists the set crates: `vellum_card_build` writes the tables' parts and the card names.

fn main() {
    // Clippy's builds set `lint_only` to leave out the set crates (`Cargo.toml`).
    println!("cargo:rustc-check-cfg=cfg(lint_only)");
    vellum_card_build::registry();
}
