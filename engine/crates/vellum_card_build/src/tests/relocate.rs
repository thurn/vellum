//! A build folder restored somewhere else, as a cloud build pack is, still finds the sources.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LIB: &str = "include!(concat!(env!(\"OUT_DIR\"), \"/cards.rs\"));\n";

/// A package whose build script writes the path to its `cards/` directory, as a set crate's
/// does, with `relocate.rs` compiled into it.
fn write_package(checkout: &Path) {
    let relocate =
        vellum_test_files::read_to_string("engine/crates/vellum_card_build/src/relocate.rs")
            .unwrap();
    let build = format!(
        r##"#[allow(dead_code)]
mod relocate;

fn main() {{
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let here = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rerun-if-changed=cards");
    relocate::watch_location(&out, &here);
    let from_out = relocate::relative(&out, &here);
    let source = format!("#[path = \"{{from_out}}/cards\"]\npub mod cards {{{{ pub mod one; }}}}\n");
    std::fs::write(out.join("cards.rs"), source).unwrap();
}}
"##
    );
    fs::create_dir_all(checkout.join("src")).unwrap();
    fs::create_dir_all(checkout.join("cards")).unwrap();
    let manifest = "[package]\nname = \"moved\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\
                    [workspace]\n";
    fs::write(checkout.join("Cargo.toml"), manifest).unwrap();
    fs::write(checkout.join("build.rs"), build).unwrap();
    fs::write(checkout.join("relocate.rs"), relocate).unwrap();
    fs::write(checkout.join("src/lib.rs"), LIB).unwrap();
    fs::write(checkout.join("cards/one.rs"), "").unwrap();
}

fn check(checkout: &Path, target: &Path) {
    let output = Command::new(env!("CARGO"))
        .args(["check", "--offline", "--quiet"])
        .current_dir(checkout)
        .env("CARGO_TARGET_DIR", target)
        .env("CARGO_BUILD_BUILD_DIR", target)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn moved(from: &Path, to: PathBuf) -> PathBuf {
    fs::create_dir_all(to.parent().unwrap()).unwrap();
    fs::rename(from, &to).unwrap();
    to
}

#[test]
fn a_build_folder_restored_at_another_depth_finds_the_card_files() {
    let dir = std::env::temp_dir().join(format!("vellum_card_build-moved-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let mut checkout = dir.join("builder/pack/vellum");
    write_package(&checkout);
    let mut target = dir.join("builder/pack/count-gate");
    check(&checkout, &target);
    // The checkouts and home directories of containers, each at its own depth from the other.
    let places = [
        ("home/user/vellum", "root/targets/count-gate"),
        ("workspace/vellum", "home/agent/targets/count-gate"),
    ];
    for (to_checkout, to_target) in places {
        checkout = moved(&checkout, dir.join(to_checkout));
        target = moved(&target, dir.join(to_target));
        // An edit, so that the crate is compiled again from the generated source.
        let edited = format!("{LIB}// Moved to {to_checkout}.\n");
        fs::write(checkout.join("src/lib.rs"), edited).unwrap();
        check(&checkout, &target);
    }
    fs::remove_dir_all(&dir).unwrap();
}
