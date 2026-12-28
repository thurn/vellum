//! Names the `cfg` that a count benchmark's build sets, which leaves out what no count runs.

fn main() {
    println!("cargo:rustc-check-cfg=cfg(deck_cards)");
    println!("cargo:rerun-if-changed=build.rs");
}
