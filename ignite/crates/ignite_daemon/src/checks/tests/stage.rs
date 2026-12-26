//! Each result the daemon stores says where its check ran, so the hub can tell checks that
//! guard the landing gate from checks that only run when an agent asks for them.

use ignite_core::protocol::hub::RunStage;

use super::*;

/// A jsonl family in the always set, so the gate runs every check it lists.
const ALWAYS: &str = "[family.zlint]\nkind = \"regression\"\nadapter = \"jsonl\"\n\
    platforms = \"any\"\nalways = true\nlist = \"lister\"\nrun = \"runner {checks}\"\n\
    inputs = [\"src\"]\n";

#[test]
fn a_gate_stores_its_results_as_gate_runs_and_an_agents_test_as_agent_runs() {
    let world = world(ALWAYS, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"zlint:ok\"}\n{\"check\": \"zlint:cap\"}\n".to_owned();
    world
        .launcher
        .script("zlint:cap", &[Some("fail"), Some("fail")]);
    let tree = TreeId::new("tree-01").unwrap();
    let landing = RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: Some("tk.7".parse().unwrap()),
        session: None,
        reserve: None,
    };

    world.checks.gate(&world.ctx, &tree, &landing);
    let mut stored: Vec<_> = world
        .hub
        .stored_results()
        .into_iter()
        .map(|r| (r.key.check.to_string(), r.outcome, r.stage))
        .collect();
    stored.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        stored,
        [
            ("zlint:cap".to_owned(), Outcome::Fail, Some(RunStage::Gate)),
            ("zlint:ok".to_owned(), Outcome::Pass, Some(RunStage::Gate)),
        ]
    );

    // Run again, since the gate's failure is cached.
    world
        .checks
        .run(&world.ctx, &tree, &[name("zlint:cap")], &options(true));
    let last = world.hub.stored_results().pop().unwrap();
    assert_eq!(last.key.check.as_str(), "zlint:cap");
    assert_eq!(last.stage, Some(RunStage::Agent));
}

/// A gate leaves a family held for the next stage unlisted once it has listed it before, and
/// a check of it asked for by name is still listed and run.
#[test]
fn an_explicit_test_runs_a_check_of_a_family_the_gate_does_not_list() {
    let held = ALWAYS
        .replace("family.zlint", "family.doc")
        .replace("always = true", "always = false\nstage = \"candidate\"");
    let mut world = world(&held, &["src/a.py"], FakeHistory::default());
    world.ctx.config.gate.family_shares = true;
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.candidate.enabled = true;
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"doc:a\"}\n".to_owned();
    let tree = TreeId::new("tree-01").unwrap();
    let kept = format!(
        "{{\"sources\": \"{}\", \"checks\": [{{\"check\": \"doc:a\"}}]}}",
        "0".repeat(64)
    );
    world
        .checks
        .keep_names("doc", &serde_json::from_str(&kept).unwrap());
    let landing = RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        ..options(false)
    };

    let gated = world.checks.gate(&world.ctx, &tree, &landing);
    assert_eq!(gated.run.unselectable, ["doc"]);
    assert!(world.launcher.commands("lister").is_empty());
    let ran = world
        .checks
        .run(&world.ctx, &tree, &[name("doc:a")], &options(true));

    assert_eq!(ran.outcomes, [(name("doc:a"), Outcome::Pass)]);
}
