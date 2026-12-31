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

/// Runs a train listing with a scripted compiler failure before the listing command starts.
pub(crate) fn failed_product_listing(output: PathBuf) -> crate::tip::Unlisted {
    let manifest = super::MANIFEST.split("[family.rs]").next().unwrap();
    let mut world = world(manifest, &[], FakeHistory::default());
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.train.enabled = true;
    world.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Linux);
    Arc::get_mut(&mut world.checks).unwrap().settings.os = Os::Linux;
    let tree = TreeId::new("tree-01").unwrap();
    world.builds.script(
        &tree,
        "deps",
        ignite_core::traits::BuildResult::Failed {
            output,
            usage: Usage::default(),
        },
    );

    let listing = world.checks.regression_checks(&world.ctx, &tree).unwrap();

    assert_eq!(world.builds.requests().len(), 1);
    assert!(world.launcher.commands("lister").is_empty());
    let [missing] = listing.unlisted.try_into().unwrap();
    missing
}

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

/// After a daemon restart, a build the previous daemon started could not be published while a
/// verb process still read the tree's products, and every tip round that waited on it got a
/// build failure. The round left the family unlisted, so a release train could not finish its
/// listing. A build whose record says the change is not at fault is now built once more; a
/// build that fails for its source is not.
#[test]
fn a_tip_listing_builds_again_once_after_a_build_that_is_not_at_fault() {
    let manifest = r#"
[product.binary]
build = "builder"
inputs = ["src"]
outputs = ["out"]

[family.frames]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["binary"]
list = "lister frames"
run = "runner {checks}"
inputs = ["src"]
"#;
    let world = world(manifest, &[], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"frames:a\"}\n".to_owned();
    let tree = TreeId::new("tree-01").unwrap();
    let failed = |name: &str, text: &str| {
        let output = temp_dir().join(format!("{name}.txt"));
        fs::write(&output, text).unwrap();
        ignite_core::traits::BuildResult::Failed {
            output,
            usage: Usage::default(),
        }
    };
    let binary_requests = || {
        world
            .builds
            .requests_for()
            .into_iter()
            .filter(|(product, _)| product == "binary")
            .map(|(_, who)| who.retry_failure)
            .collect::<Vec<_>>()
    };

    let interrupted = format!(
        "{}a build the previous daemon started could not be published: published products in use\n",
        crate::build::NOT_STARTED
    );
    world
        .builds
        .script_once(&tree, "binary", failed("interrupted", &interrupted));
    let set = world.checks.regression_checks(&world.ctx, &tree).unwrap();
    assert!(set.unlisted.is_empty(), "{:?}", set.unlisted);
    assert!(set.checks.iter().any(|c| c.check == name("frames:a")));
    assert_eq!(binary_requests(), [false, true], "built once more");

    world
        .git
        .set_object("src", Oid::new("b".repeat(40)).unwrap());
    world.builds.script_once(
        &tree,
        "binary",
        failed("broken", "error[E0308]: mismatched types\n"),
    );
    let set = world.checks.regression_checks(&world.ctx, &tree).unwrap();
    assert_eq!(set.unlisted.len(), 1, "{:?}", set.unlisted);
    assert_eq!(binary_requests(), [false, true, false], "not built again");
}

/// On 2026-12-16 a train waited from 3:08 AM to 4:56 AM Pacific, and said nothing, for eleven
/// witnesses whose checks later commits in the same train had renamed or deleted.
#[test]
fn a_witness_a_complete_listing_no_longer_names_is_dropped_but_a_failed_listing_still_waits() {
    let tree = TreeId::new("tree-01").unwrap();
    let witnesses = [name("unit:renamed"), name("unit:sample")].into();
    let list = |manifest: &str| {
        let mut world = world(manifest, &["src/a.py"], FakeHistory::default());
        world.ctx.config.candidate.enabled = true;
        world.ctx.config.train.enabled = true;
        world.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
        world.hub.set_open_regressions(Vec::new());
        *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:sample"}"#.into();
        world
            .checks
            .regression_with_witnesses(
                &world.ctx,
                &tree,
                ListingPhase::All,
                &witnesses,
                &std::collections::BTreeSet::new(),
            )
            .unwrap()
    };

    let platform = MANIFEST.replacen(
        "platforms = [\"any\"]",
        "platforms = [\"macos\", \"linux\"]\ndefer_platforms = [\"linux\"]",
        1,
    );
    for manifest in [MANIFEST, platform.as_str()] {
        let listed = list(manifest);
        assert!(listed.unlisted.is_empty(), "{:?}", listed.unlisted);
        assert_eq!(listed.dropped_witnesses, [name("unit:renamed")]);
        assert!(listed.checks.iter().any(|c| c.check == name("unit:sample")));

        let failed = list(&manifest.replacen("lister --{stage}", "broken", 1));
        assert!(failed.dropped_witnesses.is_empty());
        let names: Vec<_> = failed.unlisted.iter().map(|u| u.name.clone()).collect();
        assert_eq!(names, [name("unit:listing")]);
    }
}

/// The sweep at a shipped `master` lists its checks as a train does, before the move, and runs
/// them after it. A family whose `list` names `{stage}` keys its results by that command, so a
/// run that resolved `--nightly` stored every result at a key the listing never had. On
/// 2026-12-19 none of the sweep's 290,000 results matched, and it never finished. A tip run
/// after the move now resolves the listing's command and is still recorded as `tipafter`.
#[test]
fn a_tip_run_after_master_moves_stores_its_results_at_the_listed_keys() {
    let mut world = world(MANIFEST, &["src/a.py"], FakeHistory::default());
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.train.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.family_shares = true;
    world.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    world.hub.set_open_regressions(Vec::new());
    let tree = TreeId::new("tree-01").unwrap();
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:sample"}"#.into();
    let listed = world
        .checks
        .regression_with_witnesses(
            &world.ctx,
            &tree,
            ListingPhase::All,
            &std::collections::BTreeSet::new(),
            &std::collections::BTreeSet::new(),
        )
        .unwrap();
    let key = listed
        .checks
        .iter()
        .find(|c| c.check == name("unit:sample"))
        .map(|c| c.key.clone())
        .unwrap();

    let after = RunOptions {
        class: Class::Tip,
        stage: RunStage::TipAfter,
        ..options(false)
    };
    let (run, ran) = world.checks.run_batches(
        &world.ctx,
        &tree,
        "unit",
        &[(0, vec![name("unit:sample")])],
        &after,
        &super::BatchCallbacks {
            pair: None,
            claim: &|_| true,
            failed: &|_| {},
            stop: None,
            passed: &|_| {},
        },
    );
    assert_eq!(ran, 1);
    assert_eq!(outcome(&run, "unit:sample"), Outcome::Pass);
    assert!(
        world
            .launcher
            .commands("lister")
            .iter()
            .all(|args| args[1] == "--author"),
        "{:?}",
        world.launcher.commands("lister")
    );
    let stored = world.hub.stored_results();
    let sample: Vec<_> = stored
        .iter()
        .filter(|r| r.key.check == name("unit:sample"))
        .collect();
    assert_eq!(sample.len(), 1, "{stored:?}");
    assert_eq!(sample[0].key, key);
    assert_eq!(sample[0].stage, Some(RunStage::TipAfter));
}

const DEADLINE_MANIFEST: &str = r#"
[product.vet-bin]
build = "build vet-bin"
inputs = ["src"]
outputs = ["out-vet"]

[product.prot-bin]
build = "build prot-bin"
inputs = ["src"]
outputs = ["out-prot"]

[product.slow-bin]
build = "build slow-bin"
inputs = ["src"]
outputs = ["out-slow"]

[family.vet]
kind = "regression"
adapter = "jsonl"
platforms = "any"
stage = "gate"
builds = true
list_needs = ["vet-bin"]
list = "lister --vet"
run = "runner {checks}"
inputs = ["src"]

[family.prot]
kind = "regression"
adapter = "jsonl"
platforms = "any"
stage = "gate"
list_needs = ["prot-bin"]
list = "lister --prot"
run = "runner {checks}"
inputs = ["src"]

[family.slow]
kind = "regression"
adapter = "jsonl"
platforms = "any"
stage = "gate"
list_needs = ["slow-bin"]
list = "lister --slow"
run = "runner {checks}"
inputs = ["src"]
"#;

#[test]
fn deadline_family_filter_skips_building_and_listing_other_families() {
    let mut world = world(DEADLINE_MANIFEST, &["src/a.py"], FakeHistory::default());
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.train.enabled = true;
    world.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    world.hub.set_open_regressions(Vec::new());
    let tree = TreeId::new("tree-01").unwrap();
    *world.launcher.listing.lock().unwrap() = r#"{"check":"vet:a"}
{"check":"prot:named"}
{"check":"slow:heavy"}"#
        .into();

    let allowed: std::collections::BTreeSet<String> = ["prot".to_owned()].into();
    let listed = world
        .checks
        .regression_with_witnesses_in(
            &world.ctx,
            &tree,
            ListingPhase::All,
            &std::collections::BTreeSet::new(),
            &std::collections::BTreeSet::new(),
            crate::tip::FamilyFilter::Required(&allowed, None),
        )
        .unwrap();

    let families: std::collections::BTreeSet<_> =
        listed.checks.iter().map(|c| c.family.as_str()).collect();
    assert_eq!(families, ["vet", "prot"].into());

    let built: Vec<String> = world
        .builds
        .requests()
        .into_iter()
        .map(|(_, product, _)| product)
        .collect();
    assert!(built.iter().any(|p| p == "vet-bin"), "{built:?}");
    assert!(built.iter().any(|p| p == "prot-bin"), "{built:?}");
    assert!(!built.iter().any(|p| p == "slow-bin"), "{built:?}");

    let listers: Vec<Vec<String>> = world.launcher.commands("lister");
    assert!(
        listers.iter().any(|a| a.contains(&"--vet".to_owned())),
        "{listers:?}"
    );
    assert!(
        listers.iter().any(|a| a.contains(&"--prot".to_owned())),
        "{listers:?}"
    );
    assert!(
        !listers.iter().any(|a| a.contains(&"--slow".to_owned())),
        "{listers:?}"
    );

    // Also verify `ListingPhase::Other` skips both build and non-allowed families.
    let other = world
        .checks
        .regression_with_witnesses_in(
            &world.ctx,
            &tree,
            ListingPhase::Other,
            &std::collections::BTreeSet::new(),
            &std::collections::BTreeSet::new(),
            crate::tip::FamilyFilter::Required(&allowed, None),
        )
        .unwrap();
    let other_families: std::collections::BTreeSet<_> =
        other.checks.iter().map(|c| c.family.as_str()).collect();
    assert_eq!(other_families, ["prot"].into());
}

/// When an optional family waits for a product, let the build finish but
/// don't start its list command after the deadline.
#[test]
fn an_optional_build_can_outlast_the_listing_deadline() {
    struct BuildClock(Arc<FakeBuilds>);
    impl ignite_core::traits::Clock for BuildClock {
        fn now(&self) -> Timestamp {
            if self.0.requests().is_empty() {
                Timestamp::EPOCH
            } else {
                Timestamp::EPOCH.plus_seconds(60.0)
            }
        }
    }

    let mut world = world(DEADLINE_MANIFEST, &["src/a.py"], FakeHistory::default());
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.train.enabled = true;
    world.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    world.hub.set_open_regressions(Vec::new());
    world.ctx.clock = Arc::new(BuildClock(world.builds.clone()));
    let tree = TreeId::new("tree-01").unwrap();
    let optional = world
        .checks
        .regression_with_witnesses_in(
            &world.ctx,
            &tree,
            ListingPhase::Other,
            &std::collections::BTreeSet::new(),
            &std::collections::BTreeSet::new(),
            crate::tip::FamilyFilter::Optional {
                required: &["prot".to_owned()].into(),
                deadline: Timestamp::EPOCH.plus_seconds(60.0),
                narrowed: crate::tip::Narrowed {
                    edited: &std::collections::BTreeMap::new(),
                    required: true,
                },
            },
        )
        .unwrap();
    let products: Vec<_> = world
        .builds
        .requests()
        .into_iter()
        .map(|(_, product, _)| product)
        .collect();
    assert_eq!(products, ["slow-bin"]);
    assert!(world.launcher.commands("lister").is_empty());
    assert!(optional.unlisted.is_empty());
}

/// A `[train] helpers` machine on Linux sweeping `master` looks up the macOS canonical owner's
/// kept listing of a portable family first, and lists the family locally when the hub has
/// already evicted that listing (instead of dropping the family's checks from the sweep).
#[test]
fn a_helper_sweep_lists_a_portable_family_locally_when_the_owners_listing_was_evicted() {
    let manifest = r#"
[family.portable]
stage = "gate"
cpu_minutes = 1.0
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "lister --portable"
run = "runner {checks}"
inputs = ["src"]
"#;
    let mut world = world(manifest, &["src/a.py"], FakeHistory::default());
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.train.enabled = true;
    world.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Linux);
    world.ctx.config.machine.insert(
        "mac".into(),
        ignite_core::config::Machine {
            os: Some(Os::Macos),
            ..Default::default()
        },
    );
    let mut settings = world.checks.settings.clone();
    settings.os = Os::Linux;
    let checks = world.checks.with_settings(settings);
    world.hub.set_open_regressions(Vec::new());
    *world.launcher.listing.lock().unwrap() = r#"{"check":"portable:a"}"#.into();
    let tree = TreeId::new("tree-01").unwrap();
    let edited = std::collections::BTreeMap::new();
    let every = crate::tip::FamilyFilter::Edited(crate::tip::Narrowed {
        edited: &edited,
        required: false,
    });
    // A sweep wraps its filter in the families it leaves to its next round, even when it leaves
    // none. While the fallback did not see through that, helpers dropped every such family.
    let postponed = std::collections::BTreeSet::new();
    let sweep = crate::tip::FamilyFilter::Except(&every, &postponed);

    // Without being a helper, Linux leaves the portable family waiting for the macOS listing.
    let without_helper = checks
        .regression_with_witnesses_in(
            &world.ctx,
            &tree,
            ListingPhase::All,
            &std::collections::BTreeSet::new(),
            &std::collections::BTreeSet::new(),
            sweep,
        )
        .unwrap();
    assert!(without_helper.checks.is_empty());
    assert!(world.launcher.commands("lister").is_empty());

    // As a `[train] helpers` machine sweeping `master`, Linux falls back to listing the
    // portable family locally when the hub no longer holds the macOS owner's listing.
    world.ctx.config.train.helpers = vec!["local".into()];
    let swept = checks
        .regression_with_witnesses_in(
            &world.ctx,
            &tree,
            ListingPhase::All,
            &std::collections::BTreeSet::new(),
            &std::collections::BTreeSet::new(),
            sweep,
        )
        .unwrap();
    assert_eq!(
        swept
            .checks
            .iter()
            .map(|c| c.check.as_str())
            .collect::<Vec<_>>(),
        vec!["portable:a"]
    );
    assert!(swept.unlisted.is_empty());
    assert!(
        !world.launcher.commands("lister").is_empty(),
        "expected local fallback listing when the hub holds no macOS listing"
    );
}

/// With family shares on, a tip round ranks a family by its checks' costs and product catches
/// and never reads their runs in each area. The record is then read without those counts, which
/// were most of the 525 MB record of a family with 327,000 checks.
#[test]
fn shares_are_scored_from_records_without_area_counts() {
    use ignite_core::protocol::hub::AreaStats;
    let scoring = |shares: bool| {
        let mut history = FakeHistory::default();
        history.replies.insert(
            "sweep".into(),
            CheckStatsReply {
                startup_billions: None,
                startup_cpu_s: None,
                family: "sweep".into(),
                family_rate: 0.5,
                runs: Some(10),
                checks: vec![CheckStats {
                    check: name("sweep:a"),
                    family: "sweep".into(),
                    state: CheckState::On,
                    last_result: None,
                    areas: vec![AreaStats {
                        area: "src/".into(),
                        runs: 10,
                        failures: 5,
                    }],
                    median_cost: Some(34.0),
                    unit: "instructions".into(),
                }],
            },
        );
        let mut world = world(MANIFEST, &["src/a.py"], history);
        world.ctx.config.candidate.enabled = true;
        world.ctx.config.gate.zero_extra_builds = true;
        world.ctx.config.gate.family_shares = shares;
        let scoring = world
            .checks
            .scoring(
                &world.ctx,
                &TreeId::new("tree-01").unwrap(),
                &["src/a.py".into()],
                &[(name("sweep:a"), "sweep".into(), None)],
            )
            .unwrap();
        let [record] = &scoring.checks[..] else {
            panic!("{scoring:?}");
        };
        let areas = record.history.as_ref().unwrap().areas.len();
        (areas, record.share.map(|share| share.seconds))
    };
    // 34 billion instructions are two CPU seconds, and an unmeasured listing costs the same.
    assert_eq!(scoring(true), (0, Some(4.0)));
    assert_eq!(scoring(false), (1, None));
}

/// A round reads the records while it lists. The scoring after the listing finds those copies,
/// so it asks the hub for nothing.
#[test]
fn records_read_during_the_listing_are_the_ones_the_scoring_uses() {
    let history = FakeHistory::default();
    let asked = history.asked.clone();
    let mut world = world(MANIFEST, &["src/a.py"], history);
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.family_shares = true;
    let tree = TreeId::new("tree-01").unwrap();
    let changed = ["src/a.py".to_owned()];
    world
        .checks
        .read_records(&world.ctx, &tree, &changed)
        .unwrap();
    assert!(asked.lock().unwrap().contains(&"unit".to_owned()));
    asked.lock().unwrap().clear();
    let checks = [(name("unit:a"), "unit".into(), None)];
    let scoring = world
        .checks
        .scoring(&world.ctx, &tree, &changed, &checks)
        .unwrap();
    assert_eq!(scoring.checks.len(), 1);
    assert_eq!(*asked.lock().unwrap(), Vec::<String>::new());
}

/// The selection of a train leaves out a check whose record says that its family runs after
/// `master` moves. The records of such a family said it ran at the tip, because every scheduled
/// family was given that stage, so train 33 ran a benchmark it should have left to the sweep.
#[test]
fn a_trains_records_say_which_families_run_after_master_moves() {
    let nightly = MANIFEST.to_owned()
        + "\n[family.bench]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
           stage = \"nightly\"\nlegacy_stage = \"after-master\"\ncpu_minutes = 1.0\n\
           list = \"lister\"\nrun = \"runner {checks}\"\ninputs = [\"src\"]\n";
    let mut world = world(&nightly, &["src/a.py"], FakeHistory::default());
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.train.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.family_shares = true;
    let checks = [
        (name("bench:startup"), "bench".into(), None),
        (name("unit:a"), "unit".into(), None),
    ];
    let scoring = world
        .checks
        .scoring(
            &world.ctx,
            &TreeId::new("tree-01").unwrap(),
            &["src/a.py".into()],
            &checks,
        )
        .unwrap();
    let held: Vec<_> = scoring
        .checks
        .iter()
        .map(|record| (record.check.as_str(), record.held))
        .collect();
    assert_eq!(held, [("bench:startup", true), ("unit:a", false)]);
    assert!(world.checks.after_master_families().contains("bench"));
}

#[test]
fn a_train_stops_after_two_identical_listing_failures_and_reports_the_tail() {
    let mut world = world(
        MANIFEST.split("[family.sweep]").next().unwrap(),
        &["src/a.py"],
        FakeHistory::default(),
    );
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.train.enabled = true;
    world.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    world.hub.set_open_regressions(Vec::new());
    *world.launcher.list_exit.lock().unwrap() = 1;
    *world.launcher.listing.lock().unwrap() =
        format!("start\n{}panic in inventory\n", "line\n".repeat(50));
    let tree = TreeId::new("tree-01").unwrap();
    let failed = world.checks.regression_checks(&world.ctx, &tree).unwrap();
    assert_eq!(world.launcher.commands("lister").len(), 2);
    assert!(failed.repeated_listings.contains("unit"));
    assert!(failed.unlisted[0].message.ends_with("panic in inventory"));
    assert!(!failed.unlisted[0].message.contains("start"));
    let skipped = world
        .checks
        .regression_with_witnesses_in(
            &world.ctx,
            &tree,
            ListingPhase::All,
            &std::collections::BTreeSet::new(),
            &std::collections::BTreeSet::new(),
            crate::tip::FamilyFilter::Except(
                &crate::tip::FamilyFilter::All,
                &["unit".into()].into(),
            ),
        )
        .unwrap();
    assert!(skipped.unlisted.is_empty());
    assert_eq!(world.launcher.commands("lister").len(), 2);
}
