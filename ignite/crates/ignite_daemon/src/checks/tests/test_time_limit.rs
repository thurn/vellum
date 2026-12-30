//! `test_limit_cpu_minutes`: `ignite test` refuses checks by their recorded CPU time.

use super::*;

#[test]
fn test_refuses_a_costly_selection_unless_it_is_cached_or_all_is_given() {
    // 80 and 30 CPU seconds, over the family's one minute together, and a check never timed.
    let costly = "unit:exhaust::every::p0";
    let cheaper = "unit:derive::b";
    let unrecorded = "unit:new::c";
    let record = |check: &str, cost: f64, unit: &str| CheckStats {
        last_result: None,
        check: name(check),
        family: "unit".into(),
        state: CheckState::On,
        areas: Vec::new(),
        median_cost: Some(cost),
        unit: unit.into(),
    };
    let mut history = FakeHistory::default();
    history.replies.insert(
        "unit".to_owned(),
        CheckStatsReply {
            startup_billions: None,
            startup_cpu_s: None,
            family: "unit".to_owned(),
            family_rate: 0.0,
            runs: None,
            checks: vec![
                record(costly, 80.0 * 17.5, "instructions"),
                record(cheaper, 30.0, "cpu_s"),
            ],
        },
    );
    let manifest = "[family.unit]\nkind = \"regression\"\nadapter = \"jsonl\"\n\
                    platforms = \"any\"\nlist = \"lister\"\nrun = \"runner {checks}\"\n\
                    inputs = [\"src\"]\ntest_limit_cpu_minutes = 1\n";
    let world = world(manifest, &[], history);
    *world.launcher.listing.lock().unwrap() = [costly, cheaper, unrecorded]
        .map(|check| format!("{{\"check\": \"{check}\"}}"))
        .join("\n");
    let verb = TestVerb {
        checks: world.checks.clone(),
        express: None,
    };
    let test = |args: &[&str]| {
        let request = Request {
            verb: "test".to_owned(),
            args: args.iter().map(|s| (*s).to_owned()).collect(),
            cwd: world.dir.join("sub"),
            session: None,
            wait_s: 1,
            pid: None,
        };
        verb.run(&world.ctx, &request)
    };

    let refused = test(&["unit:"]);
    assert_eq!(refused.exit, Exit::Usage, "{}", refused.text);
    for line in [
        "2 CPU minutes recorded, over its test_limit_cpu_minutes of 1",
        "1 CPU minutes in unit:exhaust::every\ncostly   0 CPU minutes in unit:derive\n",
        "`unit:<crate>::*`",
        "`ignite land` runs what the change affects",
    ] {
        assert!(refused.text.contains(line), "{line}: {}", refused.text);
    }
    assert!(world.launcher.commands("runner").is_empty());

    // Checks with no record count as nothing, and 30 seconds are within the limit.
    let within = test(&["unit:new", "unit:derive"]);
    assert_eq!(within.exit, Exit::Success, "{}", within.text);

    let all = test(&["--all", "unit:exhaust"]);
    assert_eq!(all.exit, Exit::Success, "{}", all.text);

    // The costly check is cached now, so the same names are within the limit.
    let cached = test(&["unit:"]);
    assert_eq!(cached.exit, Exit::Success, "{}", cached.text);
    // `--rerun` runs cached checks again, so it counts them.
    let rerun = test(&["--rerun", "unit:"]);
    assert_eq!(rerun.exit, Exit::Usage, "{}", rerun.text);
}
