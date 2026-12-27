//! A fix already on staging can have no changed paths at all.
use super::*;
use ignite_core::protocol::hub::OpenRegression;

#[test]
fn an_empty_change_still_gates_each_held_check_with_its_exact_key() {
    let mut history = FakeHistory::default();
    let names = ["pytest:a", "pytest:b", "pytest:c"];
    history.replies.insert(
        "pytest".to_owned(),
        CheckStatsReply {
            startup_billions: None,
            startup_cpu_s: None,
            family: "pytest".to_owned(),
            family_rate: 0.0,
            runs: None,
            checks: names
                .iter()
                .map(|check| CheckStats {
                    last_result: None,
                    check: name(check),
                    family: "pytest".into(),
                    state: CheckState::Off,
                    areas: Vec::new(),
                    median_cost: Some(1.0),
                    unit: "instructions".into(),
                })
                .collect(),
        },
    );
    let world = world(
        r#"
[family.pytest]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "lister"
run = "runner {checks}"
inputs = ["src"]
check_inputs = ["src"]
"#,
        &[],
        history,
    );
    let mut listing = String::new();
    for check in names {
        writeln!(listing, "{{\"check\":\"{check}\"}}").unwrap();
    }
    *world.launcher.listing.lock().unwrap() = listing;
    world.hub.set_open_regressions(
        names
            .iter()
            .map(|check| OpenRegression {
                check: name(check),
                ticket: if *check == "pytest:c" { "T2" } else { "T1" }
                    .parse()
                    .unwrap(),
                off: true,
                retiring: false,
            })
            .collect(),
    );
    let options = RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        ticket: Some("T1".parse().unwrap()),
        ..options(false)
    };
    let gate = world
        .checks
        .gate(&world.ctx, &"tree-01".parse().unwrap(), &options);
    assert!(gate.run.passed(), "{:?}", gate.run.outcomes);
    assert_eq!(gate.run.passed_keys.len(), 2);
    for check in ["pytest:a", "pytest:b"] {
        assert!(gate.run.passed_keys.contains(&key_of(&world, check)));
    }
}

#[test]
fn verify_held_builds_and_runs_only_the_held_check_skipping_unrelated_families() {
    let world = world(
        r#"
[product.held-bin]
build = "build-held"
inputs = ["src"]
outputs = ["out/held-bin"]

[product.unrelated-bin]
build = "build-unrelated"
inputs = ["src"]
outputs = ["out/unrelated-bin"]

[family.held]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["held-bin"]
list = "lister"
run = "runner {checks}"
inputs = ["src"]
check_inputs = ["src"]

[family.unrelated]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["unrelated-bin"]
list = "lister"
run = "runner {checks}"
inputs = ["src"]
check_inputs = ["src"]
"#,
        &[],
        FakeHistory::default(),
    );
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"held:a\"}\n{\"check\":\"held:b\"}\n".to_owned();
    let options = RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        ticket: Some("T1".parse().unwrap()),
        ..options(false)
    };

    let run = world.checks.verify_held(
        &world.ctx,
        &"tree-01".parse().unwrap(),
        &[name("held:a")],
        &[],
        &options,
        &|_| false,
    );

    assert!(run.passed(), "{:?}", run.outcomes);
    let built: Vec<String> = world
        .builds
        .requests()
        .into_iter()
        .map(|(_, product, _)| product)
        .collect();
    assert!(
        !built.is_empty() && built.iter().all(|product| product == "held-bin"),
        "{built:?}"
    );
    assert_eq!(run.passed_keys, vec![key_of(&world, "held:a")]);
    assert_eq!(run.outcomes, vec![(name("held:a"), Outcome::Pass)]);
}

#[test]
fn verify_held_lists_retire_family_authoritatively_without_building_run_products() {
    let world = world(
        r#"
[product.run-only]
build = "build-run-only"
inputs = ["src"]
outputs = ["out/run-only"]

[family.held]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list_needs = []
needs = ["run-only"]
list = "lister"
run = "runner {checks}"
inputs = ["src"]
check_inputs = ["src"]
"#,
        &[],
        FakeHistory::default(),
    );
    *world.launcher.listing.lock().unwrap() = "{\"check\":\"held:alive\"}\n".to_owned();
    let options = RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        ticket: Some("T1".parse().unwrap()),
        ..options(false)
    };

    let run = world.checks.verify_held(
        &world.ctx,
        &"tree-01".parse().unwrap(),
        &[],
        &["held".to_owned()],
        &options,
        &|_| false,
    );

    assert!(run.passed(), "{:?}", run.outcomes);
    assert!(run.outcomes.is_empty());
    assert!(
        world.builds.requests().is_empty(),
        "retire-only listing should not build run-only products"
    );
    assert_eq!(
        run.authoritative_listings.get("held"),
        Some(&[name("held:alive")].into_iter().collect())
    );
}

/// A landing by verdict runs a held check again on its replay. A family whose commands name the
/// stage keys its results by that stage, so the run has to be the gate's to find its result.
#[test]
fn a_replay_answers_a_held_check_from_the_gate_of_a_family_that_names_its_stage() {
    let mut world = world(
        r#"
[family.held]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
list = "lister --{stage}"
run = "runner --{stage} {checks}"
inputs = ["src"]
"#,
        &["src/a.py"],
        FakeHistory::default(),
    );
    world.ctx.config.gate.family_shares = true;
    *world.launcher.listing.lock().unwrap() = "{\"check\":\"held:a\"}\n".to_owned();
    let landing = RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        ticket: Some("T1".parse().unwrap()),
        ..options(false)
    };
    let tree = "tree-01".parse().unwrap();
    let gate = world.checks.gate(&world.ctx, &tree, &landing);
    assert_eq!(gate.run.passed_keys.len(), 1, "{:?}", gate.run.outcomes);

    let replay = RunOptions {
        verb: "replay".to_owned(),
        ..landing
    };
    let checks = [name("held:a")];
    let run = world
        .checks
        .verify_held(&world.ctx, &tree, &checks, &[], &replay, &|_| false);

    assert_eq!((run.ran, run.from_cache), (0, 1));
    assert_eq!(run.passed_keys, gate.run.passed_keys);
}
