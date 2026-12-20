//! A request for a check's record should not build unrelated products.

use super::*;
use ignite_core::protocol::client::Reply;

fn why(world: &World, args: &[&str]) -> Reply {
    WhyVerb {
        checks: world.checks.clone(),
    }
    .run(
        &world.ctx,
        &Request {
            verb: "why".to_owned(),
            args: args.iter().map(|s| (*s).to_owned()).collect(),
            cwd: world.dir.clone(),
            session: None,
            wait_s: 1,
            pid: None,
        },
    )
}

#[test]
fn products_handles_and_unknown_names_give_guidance_without_listing() {
    let world = jsonl_world();
    for (word, hint) in [
        ("deps", "build product"),
        ("deps:case", "build product"),
        ("T-42", "ignite wait T-42"),
        ("deploy-abc1234", "ignite wait deploy-abc1234"),
        ("absent:check", "ignite why <family>:<check>"),
        ("unknown", "ignite why <family>:<check>"),
        ("", "ignite why <family>:<check>"),
    ] {
        let reply = why(&world, &[word]);
        assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
        assert!(reply.text.contains(hint), "{}", reply.text);
    }
    let reply = why(&world, &["deps", "--inputs"]);
    assert_eq!(reply.exit, Exit::Usage);
    assert!(reply.text.contains("unit"), "{}", reply.text);
    assert!(world.launcher.runs.lock().unwrap().is_empty());
    assert!(world.builds.requests().is_empty());
}

#[test]
fn a_family_lists_only_itself_and_its_newest_names_can_resolve_a_glob() {
    let world = jsonl_world();
    let reply = why(&world, &["unit"]);
    assert_eq!(reply.exit, Exit::Usage);
    assert!(
        reply.text.contains("2 checks match unit: unit:a, unit:b"),
        "{}",
        reply.text
    );
    assert_eq!(world.launcher.commands("lister").len(), 1);
    let reply = why(&world, &["unit:*"]);
    assert_eq!(reply.exit, Exit::Usage);
    assert!(
        reply.text.contains("2 checks match unit:*"),
        "{}",
        reply.text
    );

    // The new inputs need a fresh listing. Only the old names say where to look.
    world
        .git
        .set_object("src", Oid::new("e".repeat(40)).unwrap());
    let reply = why(&world, &["*it:b", "--inputs"]);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("tree eeeeeee"), "{}", reply.text);
    assert_eq!(world.launcher.commands("lister").len(), 2);
    assert!(world.launcher.commands("cargo").is_empty());
}

#[test]
fn a_kept_substring_and_an_ambiguous_glob_need_no_new_listing() {
    let world = seeded();
    let before = world.launcher.runs.lock().unwrap().len();
    let reply = why(&world, &["enters-attached"]);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("median cost 0.79 billion"));
    assert!(reply.text.contains("runs     in the gate"));
    let reply = why(&world, &["*/run-?"]);
    assert_eq!(reply.exit, Exit::Usage);
    assert!(reply.text.starts_with("10 checks match"), "{}", reply.text);
    assert_eq!(world.launcher.runs.lock().unwrap().len(), before);
}

#[test]
fn the_hub_can_narrow_a_cold_search_or_report_ambiguity_before_a_build() {
    let mut history = FakeHistory::default();
    for (family, case) in [("unit", "one"), ("rs", "two")] {
        let check = name(&format!("{family}:core::{case}"));
        history.replies.insert(
            family.to_owned(),
            CheckStatsReply {
                family: family.to_owned(),
                family_rate: 0.0,
                runs: None,
                startup_billions: None,
                startup_cpu_s: None,
                checks: vec![CheckStats {
                    check,
                    family: family.to_owned(),
                    last_result: None,
                    state: CheckState::On,
                    areas: Vec::new(),
                    median_cost: Some(2.5),
                    unit: "cpu_s".to_owned(),
                }],
            },
        );
    }
    let world = world(MANIFEST, &[], history);
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:core::one"}"#.to_owned();
    let reply = why(&world, &["core::"]);
    assert_eq!(reply.exit, Exit::Usage);
    assert!(
        reply.text.contains("rs:core::two, unit:core::one"),
        "{}",
        reply.text
    );
    assert!(world.launcher.runs.lock().unwrap().is_empty());
    assert!(world.builds.requests().is_empty());

    let reply = why(&world, &["core::one"]);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains("median cost 2.5 CPU s"),
        "{}",
        reply.text
    );
    assert!(reply.text.contains("cache    "), "{}", reply.text);
    assert_eq!(world.launcher.commands("lister").len(), 1);
    assert!(world.launcher.commands("cargo").is_empty());
}

#[test]
fn a_family_name_wins_over_an_identically_named_product() {
    let manifest = MANIFEST.replace("deps", "unit");
    let world = world(&manifest, &[], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:one"}"#.to_owned();
    let reply = why(&world, &["unit"]);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.starts_with("check    unit:one"));
    assert_eq!(world.launcher.commands("lister").len(), 1);
    assert!(world.launcher.commands("cargo").is_empty());
}

#[test]
fn a_partial_family_prefix_can_find_a_new_check_without_an_inventory() {
    for word in ["it:b", "un*:b"] {
        let world = jsonl_world();
        let reply = why(&world, &[word]);
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert!(reply.text.starts_with("check    unit:b"));
        assert_eq!(world.launcher.commands("lister").len(), 1);
        assert!(world.launcher.commands("cargo").is_empty());
    }
}

#[test]
fn an_exact_known_name_reads_its_record_without_listing_but_inputs_still_list() {
    let mut history = FakeHistory::default();
    history.replies.insert(
        "unit".to_owned(),
        CheckStatsReply {
            family: "unit".to_owned(),
            family_rate: 0.0,
            runs: None,
            startup_billions: None,
            startup_cpu_s: None,
            checks: ["unit:core::one", "unit:core::two"]
                .map(|check| CheckStats {
                    check: name(check),
                    family: "unit".to_owned(),
                    last_result: None,
                    state: CheckState::On,
                    areas: Vec::new(),
                    median_cost: Some(2.5),
                    unit: "cpu_s".to_owned(),
                })
                .into(),
        },
    );
    let world = world(MANIFEST, &[], history);
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"unit:core::one\"}\n{\"check\":\"unit:core::two\"}".to_owned();

    // The family's listing needs `deps` built and none is kept, so listing it could wait
    // behind other trees' builds. The hub's record answers without either.
    let reply = why(&world, &["unit:core::one"]);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.starts_with("check    unit:core::one"));
    assert!(
        reply.text.contains("median cost 2.5 CPU s"),
        "{}",
        reply.text
    );
    assert!(
        reply
            .text
            .contains("neither the cache nor the gate has a verdict"),
        "{}",
        reply.text
    );
    assert!(
        reply.text.contains("ignite why unit:core::one --inputs"),
        "{}",
        reply.text
    );
    assert!(!reply.text.contains("cache    "), "{}", reply.text);
    assert!(world.launcher.runs.lock().unwrap().is_empty());
    assert!(world.builds.requests().is_empty());

    // `--inputs` reads the tree's current inputs, so it lists the family at them.
    let reply = why(&world, &["unit:core::one", "--inputs"]);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("tree "), "{}", reply.text);
    assert_eq!(world.launcher.commands("lister").len(), 1);

    // With that listing kept, the record gives the local cache's view, and a glob still
    // reports the ambiguity, all without listing again.
    let reply = why(&world, &["unit:core::one"]);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("cache    "), "{}", reply.text);
    let reply = why(&world, &["unit:core::*"]);
    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert!(reply.text.starts_with("2 checks match"), "{}", reply.text);
    assert_eq!(world.launcher.commands("lister").len(), 1);
}
