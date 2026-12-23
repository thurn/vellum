use super::*;

fn keep() -> Vec<String> {
    [
        "rust/target",
        "rust/second/target",
        "rust/target/lint",
        "ui/node_modules",
    ]
    .map(String::from)
    .to_vec()
}

#[test]
fn a_file_of_the_second_workspace_wants_its_target_and_the_outer_one() {
    let files = ["rust/second/crates/scene/src/lib.rs".to_owned()];
    assert_eq!(
        wanted(&keep(), &files),
        ["rust/target", "rust/second/target"]
    );
}

#[test]
fn files_elsewhere_want_only_the_directories_beside_them() {
    let files = ["ui/src/app.ts".to_owned(), "docs/notes.md".to_owned()];
    assert_eq!(wanted(&keep(), &files), ["ui/node_modules"]);
    assert!(wanted(&keep(), &[]).is_empty());
}

#[test]
fn a_lease_prebuilds_the_products_beside_the_tickets_files_first() {
    let config = config(&[
        ("cli", "rust/target"),
        ("fuzz", "rust/target"),
        ("tool-tests", "tool/target"),
    ]);
    let tool = ["tool/crates/daemon/src/lib.rs".to_owned()];
    assert_eq!(config.prebuild_order(&tool), ["tool-tests", "cli", "fuzz"]);
    let game = ["rust/crates/kernel/src/lib.rs".to_owned()];
    assert_eq!(config.prebuild_order(&game), ["cli", "fuzz", "tool-tests"]);
    assert_eq!(config.prebuild_order(&[]), ["cli", "fuzz", "tool-tests"]);
}

/// A tree configuration whose prebuild products write the directories given.
fn config(products: &[(&str, &str)]) -> TreeConfig {
    let outputs: BTreeMap<String, Vec<String>> = products
        .iter()
        .map(|(name, dir)| ((*name).to_owned(), vec![(*dir).to_owned()]))
        .collect();
    let keep: BTreeSet<String> = products.iter().map(|(_, dir)| (*dir).to_owned()).collect();
    TreeConfig {
        repo: "repo".into(),
        dir: "repo/trees".into(),
        remote: "origin".to_owned(),
        saved: "ignite/".to_owned(),
        branches: Vec::new(),
        ticket_tree_ceiling: 1,
        landing_trees: 0,
        keep: keep.into_iter().collect::<Vec<_>>().into(),
        prebuild: outputs.keys().cloned().collect::<Vec<_>>().into(),
        compiled_outputs: BTreeSet::from(["out".to_owned()]).into(),
        prebuild_outputs: outputs.into(),
        prebuild_dirs: BTreeMap::new().into(),
        prebuild_triggers: BTreeMap::new().into(),
        prebuild_package_scoped: BTreeSet::new().into(),
        family_prebuilds: BTreeMap::new().into(),
        outside_reclaim: None.into(),
        checkout_only: false,
        checkout_headroom: 0,
    }
}

#[test]
fn products_excludes_candidate_and_nightly_only_products_from_prebuild() {
    let manifest = ignite_core::manifest::Manifest::from_files(&[(
        std::path::PathBuf::from("checks.toml"),
        r#"
[product.app]
build = "cargo build -p app"
inputs = ["crate-lib:app"]
outputs = ["target", "ui/target"]

[product.headless]
build = "cargo build -p headless"
inputs = ["crate-lib:headless"]
outputs = ["target", "ui/target"]

[product.nightly-bin]
build = "cargo build -p nightly"
inputs = ["crate:nightly"]
outputs = ["ui/target/nightly"]

[family.gate-check]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["headless"]
list = "list"
run = "run {checks}"
inputs = ["ui/**"]

[family.candidate-check]
stage = "candidate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["app"]
list = "list"
run = "run {checks}"
inputs = ["ui/**"]

[family.nightly-check]
stage = "nightly"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["nightly-bin"]
list = "list"
run = "run {checks}"
inputs = ["ui/**"]
"#
        .to_owned(),
    )])
    .unwrap();
    let (keep, prebuild, _outputs) = TreeConfig::products(&manifest);
    assert_eq!(prebuild, ["headless"]);
    assert!(keep.contains(&"ui/target/nightly".to_owned()));
    assert!(keep.contains(&"target".to_owned()));
}

#[test]
fn lease_prebuild_products_prefers_workspace_local_outputs_over_shared_root_target() {
    let outputs: BTreeMap<String, Vec<String>> = [
        ("boundary", vec!["target"]),
        ("engine-tests", vec!["target", "engine/target"]),
        ("headless", vec!["target", "ui/target"]),
        ("tool-tests", vec!["tool/target"]),
    ]
    .into_iter()
    .map(|(name, dirs)| {
        (
            name.to_owned(),
            dirs.into_iter().map(String::from).collect(),
        )
    })
    .collect();
    let keep: BTreeSet<String> = outputs.values().flatten().cloned().collect();
    let config = TreeConfig {
        repo: "repo".into(),
        dir: "repo/trees".into(),
        remote: "origin".to_owned(),
        saved: "ignite/".to_owned(),
        branches: Vec::new(),
        ticket_tree_ceiling: 1,
        landing_trees: 0,
        keep: keep.into_iter().collect::<Vec<_>>().into(),
        prebuild: outputs.keys().cloned().collect::<Vec<_>>().into(),
        compiled_outputs: BTreeSet::from(["target".to_owned()]).into(),
        prebuild_outputs: outputs.into(),
        prebuild_dirs: BTreeMap::new().into(),
        prebuild_triggers: BTreeMap::new().into(),
        prebuild_package_scoped: BTreeSet::new().into(),
        family_prebuilds: BTreeMap::new().into(),
        outside_reclaim: None.into(),
        checkout_only: false,
        checkout_headroom: 0,
    };
    let engine = ["engine/crates/kernel/src/lib.rs".to_owned()];
    assert_eq!(
        config.prebuild_order(&engine),
        ["engine-tests", "boundary", "headless", "tool-tests"]
    );
    assert_eq!(
        config.lease_prebuild_products(&engine, &[]),
        ["engine-tests"]
    );
    let ui = ["ui/crates/hud/src/lib.rs".to_owned()];
    assert_eq!(config.lease_prebuild_products(&ui, &[]), ["headless"]);
}

/// A ticket that repairs a check prebuilds what that check's family needs, whatever files it
/// names, and a ticket that names neither files nor families prebuilds nothing: its session
/// builds what its first command asks for. An idle prebuild warms at most one product: the
/// one demanded by the most ready tickets, breaking ties by earliest ready ticket.
#[test]
fn a_lease_prebuilds_what_its_families_need_and_idle_picks_highest_demand_product() {
    let manifest = ignite_core::manifest::Manifest::from_files(&[(
        std::path::PathBuf::from("checks.toml"),
        r#"
[product.engine-tests]
build = "cargo build -p engine"
inputs = ["crate-closure"]
outputs = ["target", "engine/target"]

[product.headless]
build = "cargo build -p headless"
inputs = ["crate-lib:headless"]
outputs = ["target", "ui/target"]

[family.engine]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["engine-tests"]
list = "list"
run = "run {checks}"
inputs = ["engine/**"]

[family.screens]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["headless"]
list = "list"
run = "run {checks}"
inputs = ["ui/**"]

[family.lint]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "list"
run = "run {checks}"
inputs = ["**"]
"#
        .to_owned(),
    )])
    .unwrap();
    let (keep, prebuild, outputs) = TreeConfig::products(&manifest);
    let config = TreeConfig {
        repo: "repo".into(),
        dir: "repo/trees".into(),
        remote: "origin".to_owned(),
        saved: "ignite/".to_owned(),
        branches: Vec::new(),
        ticket_tree_ceiling: 1,
        landing_trees: 0,
        keep: keep.into(),
        family_prebuilds: TreeConfig::family_prebuilds(&manifest, &prebuild).into(),
        prebuild_dirs: TreeConfig::prebuild_dirs(&manifest, &prebuild).into(),
        prebuild_triggers: TreeConfig::prebuild_triggers(&manifest, &prebuild).into(),
        prebuild_package_scoped: TreeConfig::prebuild_package_scoped(&manifest, &prebuild).into(),
        prebuild: prebuild.into(),
        compiled_outputs: BTreeSet::new().into(),
        prebuild_outputs: outputs.into(),
        outside_reclaim: None.into(),
        checkout_only: false,
        checkout_headroom: 0,
    };
    let engine = ["engine/crates/kernel/src/lib.rs".to_owned()];
    let families = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        config.lease_prebuild_products(&engine, &families(&["screens"])),
        ["headless"]
    );
    assert_eq!(
        config.lease_prebuild_products(&[], &families(&["screens", "engine"])),
        ["engine-tests", "headless"]
    );
    assert!(
        config
            .lease_prebuild_products(&[], &families(&["lint"]))
            .is_empty()
    );
    assert!(config.lease_prebuild_products(&[], &[]).is_empty());

    // Tied 1-1: idle prebuild picks the first ready ticket's product (`headless`).
    let ready = [
        (Vec::new(), families(&["screens"])),
        (engine.to_vec(), Vec::new()),
        (Vec::new(), families(&["lint"])),
    ];
    assert_eq!(config.idle_prebuild_products(&ready), ["headless"]);
    // Majority 2-1: idle prebuild picks `engine-tests` even though `screens` is first.
    let majority_engine = [
        (Vec::new(), families(&["screens"])),
        (engine.to_vec(), Vec::new()),
        (engine.to_vec(), Vec::new()),
    ];
    assert_eq!(
        config.idle_prebuild_products(&majority_engine),
        ["engine-tests"]
    );
    assert!(config.idle_prebuild_products(&ready[2..]).is_empty());
    assert_eq!(
        config.lease_prebuild_products(&engine, &[]),
        ["engine-tests"]
    );
}

#[test]
fn speculative_prebuilds_skip_zero_extra_only_and_package_scoped_products() {
    let manifest = ignite_core::manifest::Manifest::from_files(&[(
        std::path::PathBuf::from("checks.toml"),
        r#"[product.boundary]
dir = "ui"
build = "cargo check -p ui"
inputs = ["crate-lib:ui"]
outputs = ["target"]
[product.engine-bins]
dir = "engine"
build = "cargo build -p engine-cli"
inputs = ["crate-lib:engine-cli"]
outputs = ["target", "engine/target/debug"]
[product.engine-tests]
dir = "engine"
build = "cargo nextest run --no-run {packages}"
inputs = ["crate-closure"]
outputs = ["target", "engine/target/debug"]
[product.headless]
dir = "ui"
build = "cargo build -p headless"
inputs = ["crate-lib:headless"]
outputs = ["target", "ui/target/debug"]
[product.ui-tests]
dir = "ui"
build = "cargo nextest run --no-run {packages}"
inputs = ["crate-closure"]
outputs = ["target", "ui/target/debug"]
[product.python-env]
build = "uv sync"
inputs = ["tools/**"]
outputs = ["tools/.venv"]
[family.boundary]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
zero_extra_builds_only = true
zero_extra_builds_always_when = ["engine/crates/protocol/src/*.rs"]
needs = ["python-env", "boundary"]
list = "list"
run = "run {checks}"
inputs = ["tools/src/ui.py", "engine/crates/protocol/**"]
[family.engine]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["engine-tests"]
list = "list"
run = "run {checks}"
inputs = ["engine/**"]
[family.scenarios]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["engine-bins"]
list = "list"
run = "run {checks}"
inputs = ["engine/**"]
[family.screens]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["headless"]
list = "list"
run = "run {checks}"
inputs = ["ui/**"]
[family.ui-unit]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["ui-tests", "headless"]
list = "list"
run = "run {checks}"
inputs = ["ui/**"]
[family.pytest]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["python-env"]
list = "list"
run = "run {checks}"
inputs = ["tools/**"]"#
            .to_owned(),
    )])
    .unwrap();
    let config = config(&[]);
    config.reload(&manifest);

    let tools = [
        "tools/src/ingest.py".to_owned(),
        "data/catalog.json".to_owned(),
    ];
    assert!(config.lease_prebuild_products(&tools, &[]).is_empty());

    // Engine edits warm fixed-target `engine-bins`, not whole-workspace `{packages}` `engine-tests`.
    let kernel = ["engine/crates/kernel/src/lib.rs".to_owned()];
    assert_eq!(
        config.lease_prebuild_products(&kernel, &[]),
        ["engine-bins"]
    );

    // Protocol edits skip `zero_extra_builds_only` `boundary` and `{packages}` `engine-tests`.
    let protocol_src = ["engine/crates/protocol/src/lib.rs".to_owned()];
    assert_eq!(
        config.lease_prebuild_products(&protocol_src, &[]),
        ["engine-bins"]
    );

    // UI edits warm `headless`, not whole-workspace `{packages}` `ui-tests`.
    let ui = ["ui/crates/hud/src/lib.rs".to_owned()];
    assert_eq!(config.lease_prebuild_products(&ui, &[]), ["headless"]);

    // Explicit repair tickets still prebuild both `boundary` and `{packages}` test products.
    assert_eq!(
        config.lease_prebuild_products(&tools, &["boundary".to_owned()]),
        ["boundary"]
    );
    assert_eq!(
        config.lease_prebuild_products(&tools, &["engine".to_owned()]),
        ["engine-tests"]
    );

    // Idle prebuilds skip tools-only and `{packages}` products, and pick one product at most.
    assert!(
        config
            .idle_prebuild_products(&[(tools.to_vec(), Vec::new())])
            .is_empty()
    );
    assert!(
        config
            .idle_prebuild_products(&[(Vec::new(), vec!["engine".to_owned()])])
            .is_empty()
    );
    assert_eq!(
        config.idle_prebuild_products(&[
            (tools.to_vec(), Vec::new()),
            (protocol_src.to_vec(), Vec::new()),
            (ui.to_vec(), Vec::new()),
            (ui.to_vec(), Vec::new()),
        ]),
        ["headless"]
    );
}

#[test]
fn an_empty_directory_counts_as_missing() {
    let root =
        ignite_core::test_files::temp_dir().join(format!("ignite-choice-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("rust/target/debug")).unwrap();
    fs::create_dir_all(root.join("rust/second/target")).unwrap();
    let wanted = ["rust/target", "rust/second/target", "ui/node_modules"];
    assert_eq!(missing(&root, &wanted), 2);
    let _ = fs::remove_dir_all(&root);
}
