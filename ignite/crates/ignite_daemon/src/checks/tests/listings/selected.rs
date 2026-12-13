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
