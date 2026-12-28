//! The same generators called by Cargo, fed small core and module Fluent directories.

use std::path::{Path, PathBuf};

use vellum_messages_build::{core_source, module_source};

struct Fixture(PathBuf);

impl Fixture {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("vellum-fluent-{name}-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn words(&self) -> &Path {
        &self.0
    }

    fn error(&self) -> String {
        module_source("sample", self.words())
            .unwrap_err()
            .replace('\\', "/")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn fluent_codegen_keeps_module_ids_and_named_args_local() {
    let core = Fixture::new("core");
    core.write("core.ftl", "title = Core { $core-label }\n");
    let before = core_source(core.words()).unwrap();

    let first = Fixture::new("first");
    first.write(
        "en-US/menu.ftl",
        "title = { -brand }\n    .tip = { summary } for { $type }\n-brand = First\n",
    );
    first.write(
        "en-US/summary.ftl",
        "summary = { $count ->\n    [one] One\n   *[other] Many\n    }\n",
    );
    // A partial translation can omit .tip and even the variables that English uses.
    first.write("fr/menu.ftl", "title = Premier\nsummary = Plusieurs\n");
    let first_text = module_source("first-mode", first.words()).unwrap();
    assert!(first_text.contains("module: \"first-mode\", id: \"title\", args: vec![]"));
    assert!(
        first_text.contains("pub fn title_tip(type_: impl Into<message_api::Arg>, count: i64)")
    );
    assert!(first_text.contains(
        "id: \"title.tip\", args: vec![(\"type\", type_.into()), (\"count\", message_api::Arg::Number(count))]"
    ));
    assert!(!first_text.contains("pub fn brand"));

    let second = Fixture::new("second");
    second.write("en-US/menu.ftl", "title = Second { $name }\n");
    let second_text = module_source("second-mode", second.words()).unwrap();
    assert!(
        second_text.contains(
            "module: \"second-mode\", id: \"title\", args: vec![(\"name\", name.into())]"
        )
    );
    assert!(!second_text.contains("first-mode"));
    assert_eq!(core_source(core.words()).unwrap(), before);
    assert!(!before.contains("first-mode") && !before.contains("second-mode"));
}

#[test]
fn fluent_codegen_reports_unknown_translation_variable() {
    let words = Fixture::new("unknown-variable");
    words.write("en-US/menu.ftl", "title = { $name }\n");
    words.write("fr/menu.ftl", "# Title\n\ntitle = { $other }\n");
    let error = words.error();
    assert!(
        error.contains("fr/menu.ftl:3: title uses unknown variable $other"),
        "{error}"
    );
    assert!(error.contains("en-US/menu.ftl:1"), "{error}");
}

#[test]
fn fluent_codegen_reports_missing_english_fallback() {
    let words = Fixture::new("missing-fallback");
    words.write("fr/menu.ftl", "title = Titre\n");
    let error = words.error();
    assert!(
        error.ends_with("en-US: missing English fallback directory"),
        "{error}"
    );

    words.write("en-US/menu.ftl", "headline = Heading\n");
    let error = words.error();
    assert!(
        error.contains("fr/menu.ftl:1: title has no English fallback"),
        "{error}"
    );
}

#[test]
fn fluent_codegen_reports_nonlocal_references() {
    let words = Fixture::new("reference");
    words.write("en-US/menu.ftl", "title =\n    .tip = { other-module }\n");
    let error = words.error();
    assert!(
        error.contains("en-US/menu.ftl:2: `title.tip` refers to `other-module`"),
        "{error}"
    );

    words.write("en-US/menu.ftl", "title = { -brand }\n");
    let error = words.error();
    assert!(
        error.contains("en-US/menu.ftl:1: `title` refers to `-brand`"),
        "{error}"
    );
}

#[test]
fn fluent_codegen_reports_colliding_rust_variables() {
    let words = Fixture::new("variable-collision");
    words.write("en-US/menu.ftl", "title = { $some-name } { $some_name }\n");
    let error = words.error();
    assert!(
        error.contains(
            "en-US/menu.ftl:1: multiple variables in title would generate the parameter some_name"
        ),
        "{error}"
    );
}
