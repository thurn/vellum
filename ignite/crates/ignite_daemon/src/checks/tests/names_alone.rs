//! A family whose `list` plays every check for its digest is listed by name alone when the change
//! gives every check a new key anyway. No check may keep a result that the change could alter.

use super::*;

const PLAIN: &str = r#"
[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
inputs = ["src"]
digest_inputs = ["cards/*.rs"]
list = "lister"
run = "runner {checks}"
"#;
const DIGESTS: &str = r#"
{"check":"unit:x","inputs":["cards/x.rs"],"digest":"x1"}
{"check":"unit:y","inputs":["cards/y.rs"],"digest":"y1"}
"#;
const NAMES: &str = r#"
{"check":"unit:x","inputs":["cards/x.rs"]}
{"check":"unit:y","inputs":["cards/y.rs"]}
"#;

fn oid(digit: &str) -> Oid {
    Oid::new(digit.repeat(40)).unwrap()
}

/// Gives `path` the version `digit`, and with it the folder of the cards when it is a card.
fn edit(w: &World, path: &str, digit: &str) {
    w.git.set_object(path, oid(digit));
    if path.starts_with("cards/") {
        w.git.set_object("cards", oid(digit));
    }
}

/// A tree that changes `changed` and deletes `deleted`, with every file at its first version.
fn setup(manifest: &str, changed: &[&str], deleted: &[&str]) -> World {
    let mut w = world(manifest, changed, FakeHistory::default());
    for path in ["src", "cards/x.rs", "cards/y.rs"] {
        edit(&w, path, "a");
    }
    let mut trees = FakeTrees::new(&w.dir, changed);
    trees.tracked = ["src/a.py", "cards/x.rs", "cards/y.rs"]
        .map(str::to_owned)
        .to_vec();
    trees.deleted = deleted.iter().map(|path| (*path).to_owned()).collect();
    w.checks = daemon(&w, ignite_store::local::open_in_memory().unwrap(), trees);
    w
}

fn with_names() -> String {
    format!("{PLAIN}list_names = \"lister names\"\n")
}

fn say(w: &World, listing: &str) {
    listing.clone_into(&mut w.launcher.listing.lock().unwrap());
}

/// The arguments of each listing so far: `names`, or none for one with digests.
fn listings(w: &World) -> Vec<String> {
    let commands = w.launcher.commands("lister");
    commands.iter().map(|args| args[1..].join(" ")).collect()
}

fn gate(w: &World) -> CheckRun {
    let tree = TreeId::new("tree-01").unwrap();
    let gated = w.checks.gate(&w.ctx, &tree, &options(false));
    assert!(gated.run.passed(), "{:?}", gated.run);
    gated.run
}

#[test]
fn a_change_to_what_every_check_hashes_lists_names_and_runs_the_same_checks() {
    let changed = ["src/a.py", "cards/x.rs"];
    let full = setup(PLAIN, &changed, &[]);
    say(&full, DIGESTS);
    let named = setup(&with_names(), &changed, &[]);
    say(&named, NAMES);
    assert_eq!(gate(&named).outcomes, gate(&full).outcomes);
    assert_eq!(listings(&full), [""]);
    assert_eq!(listings(&named), ["names"]);
    // It is no inventory of the family, for this machine or any other.
    assert!(named.checks.latest_listing("unit").is_none());
    assert!(named.hub.listing_keys().is_empty());
    // A test by name in the same tree finds the gate's result.
    assert_eq!(run(&named, &["unit:x"]).from_cache, 1);
}

/// Without a digest, nothing says which cards a check's generated scenarios depend on, so an
/// edit to any card, or to the engine, must run the check again.
#[test]
fn a_check_listed_by_name_reruns_after_an_edit_to_the_engine_or_to_any_card() {
    let w = setup(&with_names(), &["src/a.py"], &[]);
    say(&w, NAMES);
    assert_eq!(run(&w, &["unit:x"]).ran, 1);
    assert_eq!(run(&w, &["unit:x"]).from_cache, 1);
    for edited in ["src", "cards/y.rs"] {
        edit(&w, edited, "b");
        assert_eq!(run(&w, &["unit:x"]).ran, 1, "after an edit to {edited}");
    }
    assert_eq!(listings(&w), ["names"; 3]);
}

#[test]
fn a_change_to_cards_alone_reruns_exactly_the_checks_whose_digest_changed() {
    let w = setup(&with_names(), &["cards/y.rs"], &[]);
    say(&w, DIGESTS);
    assert_eq!(run(&w, &["unit:x", "unit:y"]).ran, 2);
    // The edit to one card changes what is generated for the other.
    edit(&w, "cards/y.rs", "b");
    say(&w, &DIGESTS.replace("x1", "x2"));
    assert_eq!(run(&w, &["unit:x"]).ran, 1);
    edit(&w, "cards/y.rs", "c");
    assert_eq!(run(&w, &["unit:x"]).from_cache, 1);
    assert!(!listings(&w).contains(&"names".to_owned()));
}

#[test]
fn a_listing_by_name_that_prints_nothing_is_a_fault() {
    let w = setup(&with_names(), &["src/a.py"], &[]);
    let tree = TreeId::new("tree-01").unwrap();
    let gated = w.checks.gate(&w.ctx, &tree, &options(false));
    assert!(!gated.run.passed());
    assert_eq!(gated.run.incomplete_families.len(), 1);
}

#[test]
fn a_deleted_card_and_tip_verification_list_the_digests() {
    let deleted = setup(&with_names(), &["src/a.py", "cards/z.rs"], &["cards/z.rs"]);
    say(&deleted, DIGESTS);
    gate(&deleted);
    assert_eq!(listings(&deleted), [""]);

    let w = setup(&with_names(), &["src/a.py"], &[]);
    say(&w, DIGESTS);
    let mut tip = options(false);
    tip.class = Class::Tip;
    tip.stage = RunStage::TipBefore;
    let tree = TreeId::new("tree-01").unwrap();
    assert_eq!(w.checks.run(&w.ctx, &tree, &[name("unit:x")], &tip).ran, 1);
    assert_eq!(listings(&w), [""]);
    assert_eq!(w.checks.latest_listing("unit").unwrap().checks.len(), 2);
}
