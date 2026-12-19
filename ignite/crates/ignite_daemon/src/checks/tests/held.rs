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
                    family: "pytest".to_owned(),
                    state: CheckState::Off,
                    areas: Vec::new(),
                    median_cost: Some(1.0),
                    unit: "instructions".to_owned(),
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
