//! Partial gate lists must never supply a later candidate with an incomplete inventory.
use super::*;

fn setup() -> World {
    let manifest = r#"
[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
inputs = ["src"]
list = "lister"
run = "runner {checks}"
gate_list_paths = ["src/**/*.py"]
"#;
    let mut w = world(manifest, &["src/b.py", "src/a.py"], FakeHistory::default());
    w.ctx.config.gate.zero_extra_builds = true;
    fs::create_dir_all(w.dir.join("src")).unwrap();
    fs::write(w.dir.join("src/a.py"), "first").unwrap();
    fs::write(w.dir.join("src/b.py"), "untracked").unwrap();
    *w.launcher.listing.lock().unwrap() = "{\"check\":\"unit:a\"}\n".to_owned();
    w
}

fn lists(w: &World) -> Vec<Option<String>> {
    w.launcher
        .runs
        .lock()
        .unwrap()
        .iter()
        .filter(|s| s.args[0] == "lister")
        .map(|s| {
            s.env
                .iter()
                .find(|(k, _)| k == "IGNITE_GATE_PATHS")
                .map(|(_, v)| v.clone())
        })
        .collect()
}

#[test]
fn subset_cache_includes_untracked_bytes_and_never_replaces_the_complete_listing() {
    let w = setup();
    let tree = TreeId::new("tree-01").unwrap();
    let partial = Some(r#"["src/a.py","src/b.py"]"#.to_owned());
    for _ in 0..2 {
        let result = w.checks.gate(&w.ctx, &tree, &options(false));
        assert!(result.run.passed(), "{:?}", result.run);
        assert!(!result.run.authoritative_listings.contains_key("unit"));
        assert!(w.checks.latest_listing("unit").is_none());
    }
    assert_eq!(lists(&w), std::slice::from_ref(&partial));
    fs::write(w.dir.join("src/b.py"), "edited").unwrap();
    assert!(w.checks.gate(&w.ctx, &tree, &options(false)).run.passed());
    *w.launcher.listing.lock().unwrap() =
        "{\"check\":\"unit:a\"}\n{\"check\":\"unit:other\"}\n".to_owned();
    assert!(run_on(&w.checks, &w, &["unit:other"]).passed());
    assert_eq!(lists(&w), [partial.clone(), partial, None]);
    assert!(w.checks.gate(&w.ctx, &tree, &options(false)).run.passed());
    assert_eq!(w.checks.latest_listing("unit").unwrap().checks.len(), 2);
}

#[test]
fn a_deletion_or_rollback_uses_the_complete_listing() {
    let mut w = setup();
    let tree = TreeId::new("tree-01").unwrap();
    w.ctx.config.gate.zero_extra_builds = false;
    assert!(w.checks.gate(&w.ctx, &tree, &options(false)).run.passed());
    assert_eq!(lists(&w), [None]);
    w.ctx.config.gate.zero_extra_builds = true;
    fs::remove_file(w.dir.join("src/b.py")).unwrap();
    let mut trees = FakeTrees::new(&w.dir, &["src/a.py", "src/b.py"]);
    trees.deleted.push("src/b.py".to_owned());
    w.git.set_object("src", Oid::new("b".repeat(40)).unwrap());
    let checks = daemon(&w, open_local(&local_file(&w)), trees);
    assert!(checks.gate(&w.ctx, &tree, &options(false)).run.passed());
    assert_eq!(lists(&w), [None, None]);
}

#[test]
fn partial_discovery_keeps_the_digest_but_never_supplies_a_candidate_inventory() {
    let (w, _) = super::super::named::grouped();
    let tree = TreeId::new("tree-01").unwrap();
    let red = r#"{"check":"unit:red/play/a","digest":"one"}"#;
    let blue = r#"{"check":"unit:blue/play/b","digest":"two"}"#;
    for (line, check) in [(red, "unit:red/play/a"), (blue, "unit:blue/play/b")] {
        *w.launcher.listing.lock().unwrap() = line.into();
        assert_eq!(run(&w, &[check]).ran, 1);
        assert_eq!(run(&w, &[check]).from_cache, 1);
        assert!(w.checks.latest_listing("unit").is_none());
        assert!(w.hub.listing_keys().is_empty());
    }
    *w.launcher.listing.lock().unwrap() = format!("{red}\n{blue}\n");
    let mut tip = options(false);
    tip.class = Class::Tip;
    tip.stage = RunStage::TipBefore;
    let full = w
        .checks
        .run(&w.ctx, &tree, &[name("unit:red/play/a")], &tip);
    assert_eq!(full.from_cache, 1, "{full:?}");
    assert_eq!(w.checks.latest_listing("unit").unwrap().checks.len(), 2);
    assert_eq!(w.hub.listing_keys().len(), 1);
    assert_eq!(run(&w, &["unit:blue/play/b"]).from_cache, 1);
    assert_eq!(
        w.launcher.commands("lister"),
        [
            vec!["lister", "red"],
            vec!["lister", "blue"],
            vec!["lister"],
        ]
    );
    w.git.set_object("src", Oid::new("b".repeat(40)).unwrap());
    *w.launcher.listing.lock().unwrap() = red.replace("one", "changed");
    assert_eq!(run(&w, &["unit:red/play/a"]).ran, 1);
    assert_eq!(w.launcher.commands("lister")[3], ["lister", "red"]);
    assert_eq!(w.checks.latest_listing("unit").unwrap().checks.len(), 2);
}

#[test]
fn a_failed_group_listing_falls_back_to_the_ordinary_listing_errors() {
    let (w, _) = super::super::named::grouped();
    *w.launcher.list_exit.lock().unwrap() = 1;
    let failed = run(&w, &["unit:red/play/a"]);
    assert_eq!(failed.incomplete_families.len(), 1);
    assert!(w.launcher.commands("runner").is_empty());
    assert_eq!(
        w.launcher.commands("lister"),
        [
            vec!["lister", "red"],
            vec!["lister"],
            vec!["lister"],
            vec!["lister"],
        ]
    );
}

/// A landing added a hand-written oracle scenario to a card file. Editing the card made the
/// scenario dump binary stale, and a gate that builds no product the change does not require
/// left the family to the tip unlisted, so its new checks first played, and failed, there. A
/// family whose checks run in the gate when their own inputs change now builds what it needs
/// to list a file the change edits, and runs the new check.
#[test]
fn a_new_check_listed_from_an_edited_file_is_built_for_and_runs_in_the_gate() {
    let manifest = |own: bool| {
        format!(
            r#"
[product.bins]
build = "build bins"
inputs = ["src/**"]
outputs = ["target"]

[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["bins"]
inputs = ["src"]
list = "lister"
run = "runner {{checks}}"
gate_list_paths = ["src/**/*.py"]
own_inputs_run_in_gate = {own}
"#
        )
    };
    let tree = TreeId::new("tree-01").unwrap();
    for own in [false, true] {
        let mut w = world(&manifest(own), &["src/a.py"], FakeHistory::default());
        w.ctx.config.gate.zero_extra_builds = true;
        fs::create_dir_all(w.dir.join("src")).unwrap();
        fs::write(w.dir.join("src/a.py"), "a new scenario").unwrap();
        for path in ["src", "src/a.py"] {
            w.git.set_object(path, Oid::new("a".repeat(40)).unwrap());
        }
        *w.launcher.listing.lock().unwrap() =
            "{\"check\":\"unit:a/new\",\"inputs\":[\"src/a.py\"]}\n".to_owned();
        let gated = w.checks.gate(&w.ctx, &tree, &options(false));
        assert!(gated.run.passed(), "{:?}", gated.run);
        if own {
            assert!(gated.run.cold_families.is_empty(), "{:?}", gated.run);
            assert_eq!(lists(&w), [Some(r#"["src/a.py"]"#.to_owned())]);
            assert!(w.builds.requests().iter().any(|(_, p, _)| p == "bins"));
            assert_eq!(outcome(&gated.run, "unit:a/new"), Outcome::Pass);
        } else {
            // Without the setting, `gate_list_paths` only narrows a listing whose products
            // are already current, as for the card moments of a family run at the candidate.
            assert_eq!(gated.run.cold_families, ["unit"]);
            assert!(lists(&w).is_empty());
            assert!(w.builds.requests().is_empty());
        }
    }
}
