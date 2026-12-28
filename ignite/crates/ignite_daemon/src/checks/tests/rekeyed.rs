//! Commits that change a check's key without touching a path it hashed.

use super::*;

const MANIFEST: &str = r#"
[product.programs]
build = "make programs"
inputs = ["src", "art/*.png"]
outputs = ["target"]

[family.digested]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["programs"]
digest_inputs = ["data/scenes/*.json"]
list = "lister"
run = "runner {checks}"
inputs = ["src", "data/lists/*.txt"]

[family.tests]
kind = "regression"
adapter = "nextest"
platforms = "any"
needs = ["programs"]
list = "lister"
run = "runner"
inputs = ["crate-closure"]

[family.tests.package_inputs]
app = ["words/*.ftl"]
"#;

/// The landing keeps a pass between its passes only while none of these commits lands.
#[test]
fn a_command_a_digest_and_a_new_file_of_a_glob_each_may_change_a_key() {
    let w = world(MANIFEST, &["src"], FakeHistory::default());
    let group = &w.checks.settings.manifest.families["tests"].group;
    let manifest = format!("checks/{group}.toml");
    let digested = "digested:scene";
    let app = "tests:app::all::room";
    let other = "tests:other::all::room";
    for (check, landed, rekeys) in [
        (digested, manifest.as_str(), true),
        (app, &manifest, true),
        // A file that the check's digest stands for, so its key names no such path.
        (digested, "data/scenes/one.json", true),
        (app, "data/scenes/one.json", false),
        // A new file that a glob of the family, its product or the check's package names.
        (digested, "data/lists/new.txt", true),
        (digested, "art/new.png", true),
        (app, "words/new.ftl", true),
        (other, "words/new.ftl", false),
        // The key of a nextest check hashes what its build read, not its product's paths.
        (app, "art/new.png", false),
        // The key names these paths or directories itself, or nothing reads them.
        (digested, "src/lib.rs", false),
        (digested, "notes.txt", false),
        ("unknown:check", "notes.txt", true),
    ] {
        let landed = [landed.to_owned()];
        let found = w.checks.may_rekey(&w.ctx, &name(check), &landed, false);
        assert_eq!(found, rekeys, "{check} {landed:?}");
    }
}
