use super::*;
use crate::tip::ListingPhase;

const MANIFEST: &str = r#"
[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
stage = "gate"
list = "lister --{stage}"
run = "runner {checks}"
inputs = ["src"]

[family.sweep]
kind = "regression"
adapter = "jsonl"
platforms = "any"
stage = "nightly"
cpu_minutes = 10
list = "lister --sweep"
run = "runner {checks}"
inputs = ["src"]
"#;

#[test]
fn train_lists_the_unsampled_failure_and_requires_protected_checks_and_repair_witnesses() {
    let mut history = FakeHistory::default();
    history.replies.insert(
        "unit".into(),
        CheckStatsReply {
            startup_billions: None,
            startup_cpu_s: None,
            family: "unit".into(),
            family_rate: 0.0,
            runs: None,
            checks: ["unit:protected", "unit:disabled"]
                .into_iter()
                .map(|check| CheckStats {
                    check: name(check),
                    family: "unit".into(),
                    state: CheckState::Off,
                    last_result: None,
                    areas: Vec::new(),
                    median_cost: None,
                    unit: "instructions".into(),
                })
                .collect(),
        },
    );
    let mut world = world(MANIFEST, &["src/a.py"], history);
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    world.hub.set_open_regressions(Vec::new());
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.family_shares = true;
    world.ctx.config.rules.protected = vec!["unit:protected".into()];
    let tree = TreeId::new("tree-01").unwrap();

    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:sample"}"#.into();
    let candidate = world.checks.regression_checks(&world.ctx, &tree).unwrap();
    assert_eq!(candidate.checks.len(), 1);
    assert_eq!(candidate.checks[0].check, name("unit:sample"));
    assert!(
        world
            .launcher
            .commands("lister")
            .iter()
            .any(|args| args[1] == "--candidate")
    );

    world.ctx.config.train.enabled = true;
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:sample"}
{"check":"unit:failure"}
{"check":"unit:protected"}
{"check":"unit:disabled"}
{"check":"sweep:repair"}
{"check":"sweep:matrix"}"#
        .into();
    let required = [name("sweep:repair")].into();
    let train = world
        .checks
        .regression_with_witnesses(
            &world.ctx,
            &tree,
            ListingPhase::All,
            &required,
            &std::collections::BTreeSet::new(),
        )
        .unwrap();
    let listed: BTreeMap<_, _> = train
        .checks
        .iter()
        .map(|c| (c.check.clone(), c.reuse))
        .collect();
    assert_eq!(
        listed,
        [
            (name("unit:sample"), true),
            (name("unit:failure"), true),
            (name("unit:protected"), false),
            (name("sweep:repair"), true),
        ]
        .into()
    );
    assert!(train.unlisted.is_empty(), "{:?}", train.unlisted);
    assert!(
        world
            .launcher
            .commands("lister")
            .iter()
            .any(|args| args[1] == "--author")
    );

    world
        .launcher
        .script("unit:failure", &[Some("fail"), Some("fail")]);
    let run = world.checks.run(
        &world.ctx,
        &tree,
        &[name("unit:failure")],
        &RunOptions {
            class: Class::Tip,
            stage: RunStage::TipBefore,
            ..options(false)
        },
    );
    assert_eq!(outcome(&run, "unit:failure"), Outcome::Fail);
}

#[test]
fn train_reads_each_native_inventory_from_its_own_verifier() {
    let manifest = MANIFEST.replace("platforms = \"any\"", "platforms = [\"macos\", \"linux\"]");
    // A deferral never excuses a platform with a canonical train host.
    let manifest = manifest.replace(
        "platforms = [",
        "defer_platforms = [\"linux\"]\nplatforms = [",
    );
    let mut world = world(&manifest, &["src/a.py"], FakeHistory::default());
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.train.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.family_shares = true;
    world.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    world
        .ctx
        .config
        .machine
        .entry("peer".into())
        .or_default()
        .os = Some(Os::Linux);
    let tree = TreeId::new("tree-01").unwrap();

    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:mac"}"#.into();
    let before = world.checks.regression_checks(&world.ctx, &tree).unwrap();
    assert_eq!(before.unlisted.len(), 1);
    assert_eq!(before.unlisted[0].platforms, [Os::Linux]);

    let mut settings = world.checks.settings.clone();
    settings.os = Os::Linux;
    settings.hostname = "peer".into();
    let peer = world.checks.with_settings(settings);
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:linux"}"#.into();
    peer.regression_checks(&world.ctx, &tree).unwrap();

    let after = world.checks.regression_checks(&world.ctx, &tree).unwrap();
    let listed: BTreeMap<_, _> = after
        .checks
        .iter()
        .map(|c| (c.check.clone(), c.key.platform))
        .collect();
    assert_eq!(
        listed,
        [
            (name("unit:mac"), Some(Os::Macos)),
            (name("unit:linux"), Some(Os::Linux)),
        ]
        .into()
    );
    assert!(after.unlisted.is_empty(), "{:?}", after.unlisted);
}
