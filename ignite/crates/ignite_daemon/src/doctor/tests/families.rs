//! Machine allowlists must describe the same checkout as the manifests.
use super::*;
use std::fs;

#[test]
fn a_product_only_an_unrunnable_family_needs_asks_for_no_tool() {
    let manifest = Manifest::from_files(&[(
        PathBuf::from("checks/all.toml"),
        r#"
        [product.tests]
        build = "make tests"
        inputs = ["src"]
        outputs = ["target"]
        [product.deps]
        build = "npm ci"
        inputs = ["package.json"]
        outputs = ["node_modules"]
        [family.units]
        kind = "regression"
        adapter = "nextest"
        platforms = "any"
        run = "cargo nextest run"
        needs = ["tests"]
        inputs = ["src"]
        [family.browser]
        kind = "regression"
        adapter = "nextest"
        platforms = ["macos"]
        run = "cargo nextest run"
        needs = ["deps"]
        inputs = ["src"]
        "#
        .to_owned(),
    )])
    .unwrap();
    let runnable = BTreeSet::from(["units".to_owned()]);
    let tools = needed_tools(&manifest, &runnable);
    assert!(tools.contains("make"), "{tools:?}");
    assert!(!tools.contains("npm"), "{tools:?}");
}

fn checkout(name: &str) -> PathBuf {
    let root = ignite_core::test_files::temp_dir().join(format!(
        "ignite-doctor-families-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("checks")).unwrap();
    fs::write(
        root.join("checks/suite.toml"),
        r#"
        [family.added]
        kind = "regression"
        adapter = "nextest"
        platforms = "any"
        run = "new-tool test"
        inputs = ["src"]
        "#,
    )
    .unwrap();
    root
}

fn report(root: &Path) -> String {
    let mut startup = config();
    startup.machine.get_mut("testbox").unwrap().families = Some(vec!["removed".into()]);
    diagnose(&DoctorInput {
        config: &startup,
        repo: root,
        state_home: Path::new("/state"),
        host: &healthy_host(),
        trees: &all_trees(),
        hub: &FakeHub::default(),
        probe: &Writable,
        manifest: read_manifest(root, &startup.repository.checks),
        version: None,
        fleet: None,
        build_slots: None,
    })
    .iter()
    .filter(|f| matches!(f.label.as_str(), "families" | "tools"))
    .map(Finding::line)
    .collect::<Vec<_>>()
    .join("\n")
}

#[test]
fn a_checkout_can_remove_a_family_and_require_a_new_tool_without_a_restart() {
    let root = checkout("updated");
    let path = root.join("ignite.toml");
    fs::write(&path, format!("{CONFIG}families = []")).unwrap();
    let none = report(&root);
    assert!(
        none.contains("can run 0 of 1") && !none.contains("PROBLEM"),
        "{none}"
    );
    for list in [r#"families = ["added"]"#, ""] {
        fs::write(&path, format!("{CONFIG}{list}")).unwrap();
        let updated = report(&root);
        assert!(
            updated.contains("can run 1 of 1: added")
                && updated.contains("new-tool")
                && !updated.contains("removed"),
            "{updated}"
        );
    }
    fs::write(&path, format!("{CONFIG}families = ['typo']")).unwrap();
    let typo = report(&root);
    assert!(
        typo.contains("PROBLEM")
            && typo.contains("no manifest declares: typo")
            && !typo.contains("removed"),
        "{typo}"
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn only_an_absent_checkout_file_uses_the_startup_allowlist() {
    let root = checkout("fallback");
    let path = root.join("ignite.toml");
    let absent = report(&root);
    assert!(absent.contains("no manifest declares: removed"), "{absent}");
    fs::write(&path, "[machine").unwrap();
    let malformed = report(&root);
    assert!(
        malformed.contains("PROBLEM")
            && malformed.contains("ignite.toml")
            && !malformed.contains("removed"),
        "{malformed}"
    );
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    let unreadable = report(&root);
    assert!(
        unreadable.contains("PROBLEM")
            && unreadable.contains("ignite.toml")
            && !unreadable.contains("removed"),
        "{unreadable}"
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_listed_family_for_another_platform_does_not_require_its_tools_here() {
    let root = checkout("platform");
    let path = root.join("checks/suite.toml");
    let other = if Os::current() == Some(Os::Macos) {
        "windows"
    } else {
        "macos"
    };
    let source = fs::read_to_string(&path)
        .unwrap()
        .replace(r#"platforms = "any""#, &format!("platforms = ['{other}']"));
    fs::write(&path, source).unwrap();
    fs::write(
        root.join("ignite.toml"),
        format!("{CONFIG}families = ['added']"),
    )
    .unwrap();
    let output = report(&root);
    assert!(
        output.contains("can run 0 of 1")
            && !output.contains("new-tool")
            && !output.contains("removed"),
        "{output}"
    );
    let _ = fs::remove_dir_all(root);
}
