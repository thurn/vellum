//! The session's integration tests that need no card pool, in one test binary.

mod prompt;
mod script;
mod subgame;

/// With `autotests = false`, a test file without a module here would never run.
#[test]
fn every_test_file_is_a_module_here() {
    let declared = include_str!("main.rs");
    for entry in vellum_test_files::read_dir("engine/crates/vellum_session_cardless_tests/tests")
        .expect("the tests directory")
    {
        let path = entry.expect("a directory entry").path();
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        assert!(
            stem == "main" || declared.contains(&format!("\nmod {stem};")),
            "add `mod {stem};` to tests/main.rs"
        );
    }
}
