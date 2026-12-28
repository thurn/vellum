//! `check_inputs`: a `jsonl` family that declares every input its checks may print is judged
//! by those and its declared inputs when the tree has no kept listing, rather than listed to
//! find out, and a check that prints any other input is refused.

use ignite_core::inputs::Package;
use ignite_core::protocol::hub::RunStage;
use serde_json::{Value, json};

use super::*;
use crate::checks::listings::{Listing, Origin};

/// A family whose checks play what a build makes, and print one data file of their own.
const REPOSITORY: &str = r#"
[product.player]
build = "make player"
inputs = ["engine/**"]
outputs = ["engine/target"]

[family.plays]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["player"]
list = "lister plays"
run = "runner {checks}"
inputs = ["tools/plays.py"]
check_inputs = ["data/fixtures.json"]
"#;

const TRACKED: &[&str] = &[
    "data/fixtures.json",
    "docs/notes.md",
    "engine/src/lib.rs",
    "tools/plays.py",
];

fn repository() -> World {
    let world = world(REPOSITORY, &[], FakeHistory::default());
    for path in [
        "data",
        "data/fixtures.json",
        "docs",
        "docs/notes.md",
        "engine",
    ] {
        world
            .git
            .set_object(path, Oid::new("a".repeat(40)).unwrap());
    }
    world
        .git
        .set_object("tools/plays.py", Oid::new("a".repeat(40)).unwrap());
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"plays:one\"}\n\
         {\"check\": \"plays:fixture\", \"inputs\": [\"data/fixtures.json\"]}\n"
        .to_owned();
    world
}

fn tree_with(world: &World, changed: &[&str]) -> FakeTrees {
    let mut trees = FakeTrees::new(&world.dir, changed);
    trees.tracked = TRACKED.iter().map(|s| (*s).to_owned()).collect();
    trees
}

fn landing() -> RunOptions {
    RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: Some("tk.7".parse().unwrap()),
        session: None,
        reserve: None,
    }
}

fn memory() -> rusqlite::Connection {
    ignite_store::local::open_in_memory().unwrap()
}

/// A landing that touched none of a family's inputs listed it anyway whenever no machine had
/// kept a listing of its tip, and listing such a family plays every check's subject. With
/// `check_inputs`, the gate judges it without a listing and leaves it out.
#[test]
fn a_change_to_nothing_it_reads_leaves_an_unlisted_family_out() {
    let world = repository();
    let checks = daemon(&world, memory(), tree_with(&world, &["docs/notes.md"]));

    let gated = checks.gate(&world.ctx, &TreeId::new("tree-01").unwrap(), &landing());

    assert_eq!(gated.run.out_of_scope, ["plays"]);
    assert!(
        world.launcher.commands("lister").is_empty(),
        "nothing listed"
    );
    assert!(world.builds.requests().is_empty(), "nothing built");
}

#[test]
fn a_change_to_a_declared_check_input_lists_the_family() {
    let world = repository();
    let checks = daemon(&world, memory(), tree_with(&world, &["data/fixtures.json"]));

    let gated = checks.gate(&world.ctx, &TreeId::new("tree-01").unwrap(), &landing());

    assert!(
        gated.run.out_of_scope.is_empty(),
        "{:?}",
        gated.run.out_of_scope
    );
    assert_eq!(world.launcher.commands("lister").len(), 1);
    assert_eq!(outcome(&gated.run, "plays:fixture"), Outcome::Pass);
}

/// A check printing an input the declaration does not name could be left out of a change to
/// it, so the listing refuses it and the declaration has to grow first.
#[test]
fn a_check_printing_an_undeclared_input_is_refused() {
    let world = repository();
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"plays:fixture\", \"inputs\": [\"docs/notes.md\"]}\n".to_owned();
    let checks = daemon(&world, memory(), tree_with(&world, &["engine/src/lib.rs"]));

    let gated = checks.gate(&world.ctx, &TreeId::new("tree-01").unwrap(), &landing());

    assert!(!gated.run.passed(), "{gated:?}");
    assert_ne!(outcome(&gated.run, "plays:fixture"), Outcome::Pass);
}

/// Two packages' checks, some digested, for keying a listing.
const KEYED: &str = r#"
[family.suite]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "lister suite"
run = "runner {checks}"
inputs = ["tools/plays.py", "docs/**"]
digest_inputs = ["docs/**"]

[family.suite.package_inputs]
cards = ["data/decks.json"]
"#;

const KEYED_TRACKED: &[&str] = &[
    "cards/src/lib.rs",
    "data/decks.json",
    "data/fixtures.json",
    "docs/notes.md",
    "engine/src/lib.rs",
    "tools/plays.py",
];

/// The inputs and key hash of each of `listed`, keyed as one listing of the `suite` family, and
/// how many path matches keying them took.
fn key_suite(listed: &[Value]) -> (Vec<(Vec<String>, InputHash)>, u64) {
    let world = world(KEYED, &[], FakeHistory::default());
    let directories = ["cards", "data", "docs", "engine"];
    for path in KEYED_TRACKED.iter().chain(&directories) {
        world
            .git
            .set_object(path, Oid::new("a".repeat(40)).unwrap());
    }
    let mut trees = FakeTrees::new(&world.dir, &[]);
    trees.tracked = KEYED_TRACKED.iter().map(|s| (*s).to_owned()).collect();
    trees.graph = CrateGraph {
        packages: ["cards", "engine"]
            .map(|name| Package {
                name: name.to_owned(),
                dir: name.to_owned(),
                target_dirs: Vec::new(),
                dep_dirs: Vec::new(),
                runtime_dep_dirs: Vec::new(),
                workspace: String::new(),
                root: String::new(),
            })
            .into(),
        ..CrateGraph::default()
    };
    let checks = daemon(&world, memory(), trees);
    let (view, tree) = checks
        .open(&world.ctx, &TreeId::new("tree-01").unwrap())
        .unwrap();
    let family = &view.settings.manifest.families["suite"].family;
    let listing = Listing {
        partial: false,
        checks: listed
            .iter()
            .map(|listed| serde_json::from_value(listed.clone()).unwrap())
            .collect(),
        origin: Origin::Scoped,
        reads: None,
    };
    let before = ignite_core::inputs::matches_tried();
    let (keyed, broken, _) = view.key_listing(&world.ctx, &tree, ("suite", family), &listing, None);
    let tried = ignite_core::inputs::matches_tried() - before;
    assert!(broken.is_empty(), "{broken:?}");
    let keyed = keyed
        .into_iter()
        .map(|k| {
            let paths = k.inputs.iter().map(|(path, _)| path.clone()).collect();
            (paths, k.key.hash)
        })
        .collect();
    (keyed, tried)
}

/// Listing `pytest` took minutes because each of thousands of checks matched the directory it
/// named against every tracked file, though they shared a few hundred input lists.
#[test]
fn checks_sharing_an_input_list_resolve_it_once() {
    let tried = |checks: usize| {
        let listed: Vec<Value> = (0..checks)
            .map(|i| json!({"check": format!("suite:{i}"), "inputs": ["engine"]}))
            .collect();
        key_suite(&listed).1
    };

    let one = tried(1);

    assert!(one > 0, "the directory was matched against the tree");
    assert_eq!(tried(200), one);
}

/// The input lists of `pytest` checks each hold a directory and some 200 files, and most differ
/// in only a few of them. Matching every list whole took 11 s of each keying in a test build, and
/// matching each pattern once took 0.2 s.
#[test]
fn input_lists_that_differ_match_the_patterns_they_share_once() {
    let files = ["data/decks.json", "data/fixtures.json", "docs/notes.md"];
    let together = json!({
        "check": "suite:all",
        "inputs": ["engine", files[0], files[1], files[2]],
    });
    let apart: Vec<Value> = files
        .iter()
        .map(|file| json!({"check": format!("suite:{file}"), "inputs": ["engine", file]}))
        .collect();

    assert_eq!(key_suite(&apart).1, key_suite(&[together]).1);
}

/// Checks keyed in one listing get the keys each gets when it is the only check listed, however
/// alike their input lists, packages and digests are.
#[test]
fn keying_checks_together_keeps_each_checks_key() {
    let listed: Vec<Value> = [
        (None, None, vec!["engine"]),
        (None, None, vec!["cards"]),
        (None, None, vec!["data/fixtures.json"]),
        (Some("cards"), None, vec!["crate-closure"]),
        (Some("engine"), None, vec!["crate-closure"]),
        (Some("cards"), Some("d1"), vec!["crate-closure"]),
        (Some("cards"), Some("d2"), vec!["crate-closure"]),
        (Some("cards"), None, vec!["engine"]),
        (None, Some("d1"), vec!["engine"]),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (package, digest, inputs))| {
        let mut listed = json!({"check": format!("suite:{i}"), "inputs": inputs});
        if let Some(package) = package {
            listed["package"] = json!(package);
        }
        if let Some(digest) = digest {
            listed["digest"] = json!(digest);
        }
        listed
    })
    .collect();
    let twice: Vec<Value> = listed.iter().chain(&listed).cloned().collect();

    let (together, _) = key_suite(&twice);

    let alone: Vec<_> = listed
        .iter()
        .map(|one| key_suite(std::slice::from_ref(one)).0.remove(0))
        .collect();
    assert_eq!(together[..listed.len()], alone);
    assert_eq!(together[listed.len()..], alone);
    assert_eq!(
        alone[3].0,
        ["cards", "data/decks.json", "docs", "tools/plays.py"]
    );
    assert_eq!(alone[4].0, ["docs", "engine", "tools/plays.py"]);
}

/// Each check of a family that names a file of its own held a copy of every path the family
/// reads, which for 26,000 checks took 5 GB. The copy is one for all of them, in the keys and
/// in tip verification's checks, and each key is still the hash of the whole list.
#[test]
fn checks_that_add_a_file_of_their_own_share_the_rest_of_their_inputs() {
    const CHECKS: usize = 50;
    let world = world(
        &KEYED.replace(
            r#""docs/**"]"#,
            r#""docs/**", "engine", "data/decks.json"]"#,
        ),
        &[],
        FakeHistory::default(),
    );
    let mut trees = FakeTrees::new(&world.dir, &[]);
    trees.tracked = KEYED_TRACKED.iter().map(|s| (*s).to_owned()).collect();
    let own = |i: usize| format!("data/own/{i:02}.rs");
    trees.tracked.extend((0..CHECKS).map(own));
    trees.tracked.sort();
    for path in trees
        .tracked
        .iter()
        .map(String::as_str)
        .chain(["docs", "engine", "data", "data/own"])
    {
        world
            .git
            .set_object(path, Oid::new("a".repeat(40)).unwrap());
    }
    let lines: Vec<String> = (0..CHECKS)
        .map(|i| json!({"check": format!("suite:{i:02}"), "inputs": [own(i)], "digest": "1"}))
        .map(|line| line.to_string())
        .collect();
    *world.launcher.listing.lock().unwrap() = lines.join("\n");
    let checks = daemon(&world, memory(), trees);
    let id = TreeId::new("tree-01").unwrap();
    let (view, tree) = checks.open(&world.ctx, &id).unwrap();
    let family = &view.settings.manifest.families["suite"].family;
    let mut run = CheckRun::default();
    let prepared = view.prepare(&world.ctx, &tree, &["suite"], &options(false), &mut run);

    let keyed = &prepared[0].keyed;
    assert_eq!(keyed.len(), CHECKS, "{:?}", prepared[0].broken);
    for (i, keyed) in keyed.iter().enumerate() {
        assert!(Arc::ptr_eq(
            keyed.inputs.shared(),
            prepared[0].keyed[0].inputs.shared()
        ));
        assert_eq!(keyed.inputs.own().len(), 1);
        let whole = keyed.inputs.to_vec();
        assert!(whole.len() > 3 && whole.iter().any(|(path, _)| *path == own(i)));
        assert_eq!(keyed.key.hash, view.hash(family, &whole, Some("1")));
    }
    let tip = checks.regression_checks(&world.ctx, &id).unwrap().checks;
    assert_eq!(tip.len(), CHECKS);
    for (check, keyed) in tip.iter().zip(keyed) {
        assert!(Arc::ptr_eq(check.inputs.shared(), tip[0].inputs.shared()));
        assert!(
            check
                .inputs
                .iter()
                .eq(keyed.inputs.iter().map(|(path, _)| path))
        );
    }
}
