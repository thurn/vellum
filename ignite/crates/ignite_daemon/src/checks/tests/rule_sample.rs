//! The sample a family's gate runs when a change edits the rules the family judges by.

use super::*;

const RULE_MANIFEST: &str = r#"
[product.player]
build = "build-player"
inputs = ["rules"]
outputs = ["out"]

[family.ui]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["player"]
rule_inputs = ["rules/**"]
list = "lister"
run = "runner {checks}"
inputs = ["rules", "scenes"]
"#;

const RULE: &str = "rules/overlap.rs";
const BEFORE: &str = "// Nothing overlaps.\npub fn overlap() -> u8 { 1 }\n";

/// A gate that chooses nothing by score, under the CPU limit of the landing gate, for a change
/// that leaves [`RULE`] as `after`.
fn rule_world(after: &str) -> World {
    let mut w = world(RULE_MANIFEST, &[RULE], FakeHistory::default());
    w.ctx.config.gate.threshold = 0.5;
    w.ctx.config.gate.seconds = 0.0;
    w.ctx.config.gate.zero_extra_builds = true;
    let base = Commit::new("ba5e123").unwrap();
    w.git.set_file(&base, RULE, BEFORE);
    fs::create_dir(w.dir.join("rules")).unwrap();
    fs::write(w.dir.join(RULE), after).unwrap();
    move_to(&w, 'a');
    let mut trees = FakeTrees::new(&w.dir, &[RULE]);
    trees.tracked = [RULE, "scenes/a.txt"].map(str::to_owned).to_vec();
    w.checks = daemon(&w, ignite_store::local::open_in_memory().unwrap(), trees);
    *w.launcher.listing.lock().unwrap() = [
        r#"{"check": "ui:a/desktop", "rule_sample": true}"#,
        r#"{"check": "ui:a/phone"}"#,
        r#"{"check": "ui:b/phone", "rule_sample": true}"#,
    ]
    .join("\n");
    w
}

/// Gives the files the checks read other contents, as a rebase does, so that no earlier result
/// answers for them.
fn move_to(w: &World, c: char) {
    let oid = Oid::new(c.to_string().repeat(40)).unwrap();
    for path in ["rules", RULE, "scenes", "scenes/a.txt"] {
        w.git.set_object(path, oid.clone());
    }
}

fn gate(w: &World) -> Vec<(CheckName, Outcome)> {
    let tree = TreeId::new("tree-01").unwrap();
    let gated = w.checks.gate(&w.ctx, &tree, &options(false));
    assert!(gated.run.build_failures.is_empty());
    gated.run.outcomes
}

fn sample(b: Outcome) -> [(CheckName, Outcome); 2] {
    [
        (name("ui:a/desktop"), Outcome::Pass),
        (name("ui:b/phone"), b),
    ]
}

#[test]
fn a_changed_rule_builds_for_and_runs_the_sample_in_the_first_gate_only() {
    let w = rule_world("pub fn overlap() -> u8 { 2 }\n");
    assert_eq!(gate(&w), sample(Outcome::Pass));

    // The change is rebased, so its checks have new input hashes. Its rules are the same.
    move_to(&w, 'b');
    assert_eq!(gate(&w), []);

    // The rules themselves differ from the ones the sample passed under.
    fs::write(w.dir.join(RULE), "pub fn overlap() -> u8 { 3 }\n").unwrap();
    move_to(&w, 'c');
    assert_eq!(gate(&w), sample(Outcome::Pass));
}

#[test]
fn a_change_to_comments_or_tests_alone_runs_no_sample() {
    for after in [
        BEFORE.replace("Nothing overlaps", "No element overlaps another"),
        format!("{BEFORE}#[cfg(test)]\nmod tests {{ #[test] fn one() {{}} }}\n"),
    ] {
        let w = rule_world(&after);
        assert_eq!(gate(&w), [], "{after}");
    }
}

#[test]
fn a_sample_that_failed_runs_again_after_a_rebase() {
    let w = rule_world("pub fn overlap() -> u8 { 2 }\n");
    w.launcher
        .script("ui:b/phone", &[Some("fail"), Some("fail")]);
    assert_eq!(gate(&w), sample(Outcome::Fail));
    move_to(&w, 'b');
    assert_eq!(gate(&w), sample(Outcome::Pass));
}
