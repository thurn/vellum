//! Exercise module isolation through the landing planner and its replay path.
use super::*;

const ALPHA: &str = "modules/alpha/src/lib.rs";
const BETA: &str = "modules/beta/src/lib.rs";
const WORDS: &str = "modules/alpha/words/en-US/main.ftl";
const STORY: &str = "modules/alpha/stories/menu.json";
const DEPENDENCY: &str = "modules/alpha/Cargo.toml";
const ADDED: &str = "modules/alpha/src/new.rs";
const DELETED: &str = "modules/alpha/src/old.rs";
const API: &str = "rust/rules_api/src/lib.rs";
const CORE: &str = "rust/implementation/src/lib.rs";
const APP: &str = "rust/app/src/main.rs";

const PACKAGES: &[(&str, &str, &[&str])] = &[
    ("implementation", "rust/implementation", &[]),
    ("rules_api", "rust/rules_api", &["implementation"]),
    ("client_api", "rust/client_api", &["implementation"]),
    ("test_support", "rust/test_support", &["rules_api"]),
    ("alpha", "modules/alpha", &["rules_api", "test_support"]),
    ("beta", "modules/beta", &["client_api"]),
    ("client_extra", "rust/client_extra", &[]),
    ("app", "rust/app", &["alpha", "beta", "client_extra"]),
];

const PRODUCT: &str = r#"
[product.rust-tests]
build = "cargo build --tests {packages}"
inputs = ["Cargo.lock"]
outputs = ["target"]
"#;

fn module_workspace(
    changed: &[&str],
    deleted: &[&str],
    extra_listing: bool,
    omit_alpha: bool,
) -> World {
    let mut manifest = PRODUCT.to_owned();
    let mut listing = String::new();
    for (package, trigger) in [
        (
            "alpha",
            Some(
                r#"["modules/alpha/**", "rust/rules_api/**", "rust/implementation/**", "rust/test_support/**"]"#,
            ),
        ),
        (
            "beta",
            Some(r#"["modules/beta/**", "rust/client_api/**", "rust/implementation/**"]"#),
        ),
        ("client_extra", None),
        ("app", None),
    ] {
        if omit_alpha && package == "alpha" {
            continue;
        }
        // The app adapter checks the assembly itself. Its transitive package graph
        // still includes both modules, so an app build would pull them both in.
        let input = if package == "app" {
            APP.to_owned()
        } else {
            format!("crate:{package}")
        };
        writeln!(
            manifest,
            r#"
[family.{package}]
kind = "regression"
adapter = "jsonl"
platforms = "any"
stage = "gate"
needs = ["rust-tests"]
list_needs = []
list = "lister {package}"
run = "runner {{checks}}"
inputs = ["{input}"]
gate_skip_under = ["modules"]
"#,
        )
        .unwrap();
        if let Some(trigger) = trigger {
            writeln!(manifest, "gate_inputs = {{ \"{package}:check\" = {trigger} }}\ngate_inputs_run_on_replay = true").unwrap();
        }
        if package == "app" {
            writeln!(manifest, "check_inputs = [\"{APP}\"]").unwrap();
        }
        if extra_listing && package == "client_extra" {
            writeln!(manifest, "list_inputs = [\"{ALPHA}\"]").unwrap();
        }
        writeln!(
            listing,
            r#"{{"check":"{package}:check","inputs":["{input}"],"package":"{package}"}}"#,
        )
        .unwrap();
    }

    let mut world = world(&manifest, changed, FakeHistory::default());
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.total_cpu_minutes = 0;
    let file = world.dir.join(ALPHA);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, "").unwrap();
    let mut trees = FakeTrees::new(&world.dir, changed);
    trees.deleted = deleted.iter().map(|path| (*path).to_owned()).collect();
    trees.tracked = [
        "Cargo.lock",
        ALPHA,
        BETA,
        WORDS,
        STORY,
        DEPENDENCY,
        API,
        CORE,
        "rust/client_api/src/lib.rs",
        "rust/client_extra/src/lib.rs",
        "rust/test_support/src/lib.rs",
        APP,
    ]
    .into_iter()
    .filter(|path| !deleted.contains(path))
    .chain(
        changed
            .iter()
            .copied()
            .filter(|path| !deleted.contains(path)),
    )
    .map(str::to_owned)
    .collect();
    let packages: Vec<_> = PACKAGES
        .iter()
        .map(|(package, dir, dependencies)| {
            let dependencies: Vec<_> = dependencies
                .iter()
                .map(|name| {
                    let (_, path, _) = PACKAGES.iter().find(|(p, _, _)| p == name).unwrap();
                    serde_json::json!({"name":name, "kind":null, "path":format!("/repo/{path}")})
                })
                .collect();
            serde_json::json!({
                "name": package,
                "manifest_path": format!("/repo/{dir}/Cargo.toml"),
                "dependencies": dependencies,
            })
        })
        .collect();
    let metadata = serde_json::json!({"packages": packages, "workspace_root": "/repo"});
    trees
        .graph
        .add_workspace(&metadata.to_string(), "/repo")
        .unwrap();
    for path in trees
        .tracked
        .iter()
        .map(String::as_str)
        .chain(PACKAGES.iter().map(|(_, dir, _)| *dir))
    {
        world
            .git
            .set_object(path, Oid::new("a".repeat(40)).unwrap());
    }
    *world.launcher.listing.lock().unwrap() = listing;
    world.checks = daemon(
        &world,
        ignite_store::local::open_in_memory().unwrap(),
        trees,
    );
    world
}

fn assert_work(world: &World, listed: &[&str], packages: &[&str], checks: &[&str]) {
    let mut listings: Vec<_> = world
        .launcher
        .commands("lister")
        .into_iter()
        .map(|args| args[1].clone())
        .collect();
    listings.sort_unstable();
    assert_eq!(listings, listed, "adapter listings");
    let requests = built(world);
    assert!(
        requests.iter().all(|packages| !packages.is_empty()),
        "whole workspace build"
    );
    let mut builds = requests.into_iter().flatten().collect::<Vec<_>>();
    builds.sort_unstable();
    assert_eq!(builds, packages, "built packages");
    let mut runs: Vec<_> = world
        .launcher
        .commands("runner")
        .into_iter()
        .flat_map(|args| args.into_iter().skip(1))
        .collect();
    runs.sort_unstable();
    assert_eq!(runs, checks, "adapter runs");
}

fn assert_landing(world: &World, listed: &[&str], packages: &[&str], checks: &[&str]) {
    let gated = land(world);
    assert!(gated.run.passed(), "{gated:?}");
    let mut outcomes = ran(&gated);
    outcomes.sort_unstable();
    assert_eq!(outcomes, checks, "gate outcomes");
    assert_work(world, listed, packages, checks);
}

#[test]
fn module_gate_isolates_source_language_story_dependency_add_and_delete() {
    for (path, deleted) in [
        (ALPHA, &[][..]),
        (WORDS, &[][..]),
        (STORY, &[][..]),
        (DEPENDENCY, &[][..]),
        (ADDED, &[][..]),
        (DELETED, &[DELETED][..]),
    ] {
        let world = module_workspace(&[path], deleted, false, false);
        assert_landing(&world, &["alpha"], &["alpha"], &["alpha:check"]);
    }
}

#[test]
fn module_gate_reuses_warm_listing_and_result() {
    let world = module_workspace(&[ALPHA], &[], false, false);
    assert_landing(&world, &["alpha"], &["alpha"], &["alpha:check"]);
    let warm = land(&world);
    assert!(warm.run.passed(), "{warm:?}");
    assert_work(&world, &["alpha"], &["alpha"], &["alpha:check"]);
}

#[test]
fn module_gate_lists_mixed_and_core_changes_and_runs_affected_modules() {
    for (paths, affected, checks) in [
        (
            &[ALPHA, BETA][..],
            &["alpha", "beta"][..],
            &["alpha:check", "beta:check"][..],
        ),
        (&[API][..], &["alpha"][..], &["alpha:check"][..]),
        (&[ALPHA, API][..], &["alpha"][..], &["alpha:check"][..]),
        (
            &[CORE][..],
            &["alpha", "beta"][..],
            &["alpha:check", "beta:check"][..],
        ),
    ] {
        let world = module_workspace(paths, &[], false, false);
        assert_landing(&world, &["alpha", "beta", "client_extra"], affected, checks);
    }
}

#[test]
#[should_panic(expected = "adapter listings")]
fn module_gate_detects_an_unrelated_listing() {
    let world = module_workspace(&[ALPHA], &[], true, false);
    assert_landing(&world, &["alpha"], &["alpha"], &["alpha:check"]);
}

#[test]
#[should_panic(expected = "gate outcomes")]
fn module_gate_detects_an_omitted_module() {
    let world = module_workspace(&[ALPHA], &[], false, true);
    assert_landing(&world, &["alpha"], &["alpha"], &["alpha:check"]);
}

#[test]
fn module_gate_replay_requires_both_sides_to_touch_the_check() {
    for (change, landed, listed, packages, checks) in [
        (
            ALPHA,
            WORDS,
            &["alpha"][..],
            &["alpha"][..],
            &["alpha:check"][..],
        ),
        (
            ALPHA,
            DEPENDENCY,
            &["alpha"][..],
            &["alpha"][..],
            &["alpha:check"][..],
        ),
        (ALPHA, BETA, &["alpha"][..], &[][..], &[][..]),
        (BETA, ALPHA, &["beta"][..], &[][..], &[][..]),
        (
            API,
            STORY,
            &["alpha"][..],
            &["alpha"][..],
            &["alpha:check"][..],
        ),
    ] {
        let world = module_workspace(&[change], &[], false, false);
        let gate = ChecksGate {
            checks: world.checks.clone(),
        };
        let tree = GateTree {
            tree: TreeId::new("tree-01").unwrap(),
            path: world.dir.clone(),
        };
        let sides = Sides {
            change: vec![change.to_owned()],
            landed: vec![landed.to_owned()],
            ..Sides::default()
        };
        let families = gate.replayed_gate_families(&sides.change);
        let mut run = options(false);
        run.verb = "replay".to_owned();
        run.class = Class::Land;
        run.stage = RunStage::Gate;
        let verdicts =
            gate.run_checks_and_families(&world.ctx, &tree, &[], &families, Some(&sides), &run);
        assert!(
            verdicts.iter().all(|v| v.outcome == Outcome::Pass),
            "{verdicts:?}"
        );
        assert_eq!(
            verdicts
                .iter()
                .map(|v| v.check.as_str())
                .collect::<Vec<_>>(),
            checks
        );
        assert_work(&world, listed, packages, checks);
    }
}

/// Replays `change` after a commit gives `landed` new contents, as the landing of `land` does
/// when staging moves.
fn replay(world: &World, change: &str, landed: &str, version: &str) -> Vec<String> {
    // As in git, a new file also gives its package's directory a new object.
    let package = landed.splitn(3, '/').take(2).collect::<Vec<_>>().join("/");
    for path in [landed, &package] {
        world
            .git
            .set_object(path, Oid::new(version.repeat(40)).unwrap());
    }
    let gate = ChecksGate {
        checks: world.checks.clone(),
    };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let sides = Sides {
        change: vec![change.to_owned()],
        landed: vec![landed.to_owned()],
        ..Sides::default()
    };
    let families = gate.replayed_gate_families(&sides.change);
    let mut run = options(false);
    run.verb = "replay".to_owned();
    run.class = Class::Land;
    run.stage = RunStage::Gate;
    run.ticket = Some("tk.7".parse().unwrap());
    let verdicts =
        gate.run_checks_and_families(&world.ctx, &tree, &[], &families, Some(&sides), &run);
    assert!(
        verdicts.iter().all(|v| v.outcome == Outcome::Pass),
        "{verdicts:?}"
    );
    verdicts.iter().map(|v| v.check.to_string()).collect()
}

#[test]
fn module_gate_replay_lists_again_only_after_a_module_input_changes() {
    let world = module_workspace(&[ALPHA], &[], false, false);
    assert_landing(&world, &["alpha"], &["alpha"], &["alpha:check"]);
    let listings = || world.launcher.commands("lister").len();

    // Another module's source and manifest are no input of `alpha`.
    for landed in [BETA, "modules/beta/Cargo.toml"] {
        assert!(replay(&world, ALPHA, landed, "b").is_empty(), "{landed}");
        assert_eq!(listings(), 1, "{landed}");
    }
    // The module's own manifest and a shared API are inputs, so each edit lists it once more
    // and runs its check again. A further pass over the same files does neither.
    let runs = || world.launcher.commands("runner").len();
    for (count, landed, version) in [(2, DEPENDENCY, "c"), (3, API, "d")] {
        for pass in ["first", "second"] {
            assert_eq!(replay(&world, ALPHA, landed, version), ["alpha:check"]);
            assert_eq!(listings(), count, "{landed}, {pass} pass");
            assert_eq!(runs(), count, "{landed}, {pass} pass");
        }
    }
    let listed = world.launcher.commands("lister");
    assert!(listed.iter().all(|args| args[1] == "alpha"), "{listed:?}");
}

#[test]
fn a_repair_does_not_use_a_module_gate_subset_as_a_replay_inventory() {
    let mut w = module_workspace(&[ALPHA], &[], false, false);
    let mut settings = w.checks.settings.clone();
    settings
        .manifest
        .families
        .get_mut("alpha")
        .unwrap()
        .family
        .gate_list_paths = vec!["modules/alpha/**".into()];
    w.checks = Arc::new(w.checks.with_settings(settings));
    assert_landing(&w, &["alpha"], &["alpha"], &["alpha:check"]);
    let run = RunOptions {
        verb: "land".into(),
        class: Class::Land,
        stage: RunStage::Gate,
        ticket: Some("tk.7".parse().unwrap()),
        ..options(false)
    };
    let retry = w.checks.run_in_scope(
        &w.ctx,
        &TreeId::new("tree-01").unwrap(),
        &[name("alpha:check")],
        &run,
    );
    assert_eq!(retry.outcomes, [(name("alpha:check"), Outcome::Pass)]);
    assert_eq!(w.launcher.commands("lister").len(), 2);
    assert!(replay(&w, ALPHA, BETA, "b").is_empty());
    assert_eq!(replay(&w, ALPHA, API, "c"), ["alpha:check"]);
    assert_eq!(w.launcher.commands("lister").len(), 3);
}
