//! The runner lists, builds and runs a family as the manifests of the tree it runs in declare
//! it, whatever manifests the runner was made with. Verb processes made their runner from the
//! main checkout's manifests, which can be older or newer than the tree: a landing whose commit
//! moved a family to another `cargo nextest` profile ran the old profile, and nextest ran none
//! of the tests.

use super::*;
use crate::testhub::SpyHub;
use ignite_core::protocol::hub::{OpenRegression, RunStage};
use ignite_core::traits::Error;

fn tree() -> TreeId {
    TreeId::new("tree-01").unwrap()
}

/// The family `unit` as the runner's own manifests declare it: listed by `lister`, needing the
/// product `deps`.
fn held_world() -> World {
    let held = "[product.deps]\nbuild = \"make deps\"\ninputs = [\"src\"]\noutputs = [\"out\"]\n\n\
                [family.unit]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
                needs = [\"deps\"]\nlist = \"lister\"\nrun = \"runner {checks}\"\n\
                inputs = [\"src\"]\n";
    let world = world(held, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"unit:a\"}\n{\"check\": \"unit:b\"}\n".to_owned();
    world
}

/// Writes the manifest the runner reads when it opens the test tree.
pub(super) fn tree_declares(world: &World, text: &str) {
    let dir = world.dir.join("checks");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("test.toml"), text).unwrap();
}

const TREE_MANIFEST: &str = "[family.unit]\nkind = \"regression\"\nadapter = \"jsonl\"\n\
                             platforms = \"any\"\nalways = true\nlist = \"lister --tree\"\n\
                             run = \"runner {checks}\"\ninputs = [\"src\"]\n";

/// Every listing ran the tree's `list` command, and no product the runner's own manifests name
/// was built.
fn ran_the_trees_family(world: &World) {
    let listings = world.launcher.commands("lister");
    assert!(!listings.is_empty());
    for listing in listings {
        assert_eq!(listing, ["lister", "--tree"]);
    }
    assert!(world.builds.requests().is_empty(), "deps was built");
}

#[test]
fn a_compiler_update_in_main_preserves_the_train_keys() {
    let world = held_world();
    tree_declares(&world, TREE_MANIFEST);
    let keys = |checks: &Checks| {
        let set = checks.regression_checks(&world.ctx, &tree()).unwrap();
        assert_eq!(set.checks.len(), 2);
        set.checks.into_iter().map(|c| c.key).collect::<Vec<_>>()
    };
    let mut newer = world.checks.settings.clone();
    newer.toolchain = "2.0".to_owned();
    assert_eq!(
        keys(&world.checks),
        keys(&world.checks.with_settings(newer))
    );
}

/// The keys of the tree's checks, after its toolchain file selects `version`.
fn keys_with(
    world: &World,
    version: &str,
) -> ignite_core::traits::Result<Vec<ignite_core::ids::InputHash>> {
    fs::write(world.dir.join("toolchain"), version).unwrap();
    let set = world.checks.regression_checks(&world.ctx, &tree())?;
    assert_eq!(set.checks.len(), 2);
    Ok(set.checks.into_iter().map(|c| c.key.hash).collect())
}

/// A train cut with the old compiler, the staging tip with the new one and a rollback, all
/// checked by one daemon.
#[test]
fn trees_with_different_compilers_keep_their_own_keys_and_a_rollback_restores_the_old_ones() {
    let (train, tip) = (held_world(), held_world());
    tree_declares(&train, TREE_MANIFEST);
    tree_declares(&tip, TREE_MANIFEST);

    let old = keys_with(&train, "1.98.1").unwrap();
    let before = keys_with(&tip, "1.98.1").unwrap();
    let new = keys_with(&tip, "1.101.0").unwrap();
    let during = keys_with(&train, "1.98.1").unwrap();
    let rolled_back = keys_with(&tip, "1.98.1").unwrap();

    assert_eq!(old, before);
    assert_eq!(old, during);
    assert!(old.iter().zip(&new).all(|(old, new)| old != new));
    assert_eq!(old, rolled_back);
}

/// A compiler that did not run used to be hashed as an empty version, so trees with different
/// uninstalled compilers shared their results.
#[test]
fn a_tree_whose_compiler_is_missing_has_no_keys_and_runs_nothing() {
    let world = held_world();
    tree_declares(&world, TREE_MANIFEST);

    let error = keys_with(&world, "missing").unwrap_err();
    assert!(error.to_string().contains("not installed"), "{error}");
    let missing = run(&world, &["unit:a"]);
    assert_eq!(outcome(&missing, "unit:a"), Outcome::Incomplete);
    assert!(keys_with(&world, "").is_err());
    assert!(world.launcher.commands("lister").is_empty());

    // Installing it is enough: nothing was kept from the failed attempts.
    keys_with(&world, "1.98.1").unwrap();
    assert_eq!(outcome(&run(&world, &["unit:a"]), "unit:a"), Outcome::Pass);
}

#[test]
fn running_named_checks_uses_the_trees_manifests() {
    let world = held_world();
    tree_declares(&world, TREE_MANIFEST);

    let run = run(&world, &["unit:a"]);

    assert_eq!(outcome(&run, "unit:a"), Outcome::Pass);
    ran_the_trees_family(&world);
}

#[test]
fn ignite_test_uses_the_trees_manifests() {
    let world = held_world();
    tree_declares(&world, TREE_MANIFEST);
    let verb = verbs::TestVerb {
        checks: world.checks.clone(),
        express: None,
    };
    let request = Request {
        verb: "test".to_owned(),
        args: vec!["unit:a".to_owned()],
        cwd: world.dir.join("sub"),
        session: None,
        wait_s: 1,
        pid: None,
    };

    let reply = verb.run(&world.ctx, &request);

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    ran_the_trees_family(&world);
}

#[test]
fn the_landing_gate_uses_the_trees_manifests() {
    let world = held_world();
    tree_declares(&world, TREE_MANIFEST);
    let landing = RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: None,
        session: None,
        reserve: None,
    };

    let gated = world.checks.gate(&world.ctx, &tree(), &landing);

    // The tree puts `unit` in the always set, which the runner's own manifests do not.
    assert!(gated.run.passed(), "{:?}", gated.run.failures);
    assert_eq!(outcome(&gated.run, "unit:a"), Outcome::Pass);
    assert_eq!(outcome(&gated.run, "unit:b"), Outcome::Pass);
    ran_the_trees_family(&world);
}

/// Manifests the tree has but that do not parse leave its checks incomplete; running the
/// runner's own manifests on the tree's sources instead is what reading the tree's prevents.
#[test]
fn manifests_the_tree_cannot_parse_run_nothing() {
    let world = held_world();
    tree_declares(&world, "[family.unit\n");

    let run = run(&world, &["unit:a"]);

    assert_eq!(outcome(&run, "unit:a"), Outcome::Incomplete);
    let message = run.failures[0].message.clone().unwrap_or_default();
    assert!(message.contains("the manifests of tree"), "{message}");
    assert!(world.launcher.commands("lister").is_empty());
}

/// The `ignite.toml` of a tree that declares this machine (`local`) with `families`, which is
/// the text of a TOML `families = ...` line or empty for none.
fn tree_config(world: &World, families: &str) {
    let text = format!(
        "[repository]\nremote = \"origin\"\nstaging = \"staging\"\nmaster = \"master\"\n\
         trees = \"trees\"\nchecks = \"checks\"\n[hub]\nurl = \"http://localhost:1\"\n\
         project = \"test\"\n[gate]\nthreshold = 0.004\nseconds = 60\n\
         [machine.local]\nticket_trees = 1\nlanding_trees = 1\n{families}\n"
    );
    fs::write(world.dir.join("ignite.toml"), text).unwrap();
}

/// A runner made as a daemon makes it when its main checkout's `ignite.toml` lists no family
/// for this machine: the family `unit` is declared, but this machine does not run it.
fn runs_no_family(world: &World) -> Arc<Checks> {
    let mut settings = world.checks.settings.clone();
    settings.families = Some(Vec::new());
    Arc::new(Checks::new(
        settings,
        ResultCache::new(
            ignite_store::local::open_in_memory().unwrap(),
            world.hub.clone(),
            world.ctx.machine.clone(),
            world.ctx.clock.clone(),
        ),
        Box::new(FakeTrees::new(&world.dir, &["src/a.py"])),
        Box::new(FakeHistory::default()),
    ))
}

/// The checks a tip round lists at the tree that this machine runs itself.
fn runnable_here(checks: &Checks, world: &World) -> Vec<String> {
    let set = checks.regression_checks(&world.ctx, &tree()).unwrap();
    let mut names: Vec<String> = set
        .checks
        .iter()
        .filter(|check| check.runnable)
        .map(|check| check.check.to_string())
        .collect();
    names.sort();
    names
}

/// Tip verification once waited about 15 hours on a family that no machine ran, because the
/// change that added it to a machine's `families` could not reach `master`, and each daemon
/// read its list only from its main checkout (which follows `master`) when it started. A round
/// now takes the list from the `ignite.toml` of the commit it verifies, so the change that adds
/// the family has the machine run it in the same round, with no restart.
#[test]
fn a_tip_whose_ignite_toml_adds_a_family_to_this_machine_runs_it() {
    let world = held_world();
    let checks = runs_no_family(&world);
    assert!(
        runnable_here(&checks, &world).is_empty(),
        "with no ignite.toml in the tree, the daemon's own list applies"
    );

    tree_config(&world, "families = [\"unit\"]");

    assert_eq!(runnable_here(&checks, &world), ["unit:a", "unit:b"]);
    let batches = [(0, vec![name("unit:a"), name("unit:b")])];
    let (run, ran) = checks.run_batches(
        &world.ctx,
        &tree(),
        "unit",
        &batches,
        &options(false),
        &super::super::BatchCallbacks {
            pair: None,
            claim: &|_| true,
            failed: &|_| {},
            stop: None,
            passed: &|_| {},
        },
    );
    assert_eq!(ran, 1, "{:?}", run.failures);
    assert_eq!(outcome(&run, "unit:a"), Outcome::Pass);
    assert_eq!(outcome(&run, "unit:b"), Outcome::Pass);
}

/// A tree that declares this machine with no `families` list has it run every family; one whose
/// `ignite.toml` does not parse keeps the list the daemon read, as the express lane keeps its
/// commands.
#[test]
fn a_tree_without_a_list_runs_every_family_and_one_that_does_not_parse_keeps_the_daemons() {
    let world = held_world();
    let checks = runs_no_family(&world);

    tree_config(&world, "");
    assert_eq!(runnable_here(&checks, &world), ["unit:a", "unit:b"]);

    fs::write(world.dir.join("ignite.toml"), "this is = not [valid").unwrap();
    assert!(runnable_here(&checks, &world).is_empty());
}

/// The build phase uses the candidate's classification for both listing and running.
#[test]
fn a_tip_uses_the_candidates_build_families_and_reserves_their_cores() {
    use ignite_core::traits::Reserve;

    use crate::tip::ListingPhase;

    let world = held_world();
    let manifest = format!(
        "{}\n[family.other]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n         list = \"lister --other\"\nrun = \"runner {{checks}}\"\ninputs = [\"src\"]\n",
        TREE_MANIFEST.replace("always = true", "builds = true")
    );
    tree_declares(&world, &manifest);
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"unit:a\"}\n{\"check\":\"other:b\"}\n".to_owned();

    let builds = world
        .checks
        .regression_checks_for(
            &world.ctx,
            &tree(),
            ListingPhase::Build,
            ignite_core::protocol::Class::Tip,
        )
        .unwrap();
    assert_eq!(builds.checks.len(), 1);
    assert_eq!(builds.checks[0].check, name("unit:a"));
    assert!(builds.checks[0].is_build());
    assert_eq!(
        world.launcher.commands("lister"),
        [vec!["lister", "--tree"]]
    );

    let tip = RunOptions {
        verb: "tip".to_owned(),
        class: Class::Tip,
        stage: RunStage::TipBefore,
        ..options(false)
    };
    let (run, ran) = world.checks.run_batches(
        &world.ctx,
        &tree(),
        "unit",
        &[(0, vec![name("unit:a")])],
        &tip,
        &super::super::BatchCallbacks {
            pair: None,
            claim: &|_| true,
            failed: &|_| {},
            stop: None,
            passed: &|_| {},
        },
    );
    assert_eq!(ran, 1);
    assert_eq!(outcome(&run, "unit:a"), Outcome::Pass);

    let other = world
        .checks
        .regression_checks_for(
            &world.ctx,
            &tree(),
            ListingPhase::Other,
            ignite_core::protocol::Class::Tip,
        )
        .unwrap();
    assert_eq!(other.checks.len(), 1);
    assert_eq!(other.checks[0].check, name("other:b"));
    let specs = world.launcher.runs.lock().unwrap();
    let commands: Vec<_> = specs
        .iter()
        .map(|spec| (spec.args[1].as_str(), spec.reserve))
        .collect();
    assert_eq!(
        commands,
        [
            ("--tree", Some(Reserve::TipBuild)),
            ("unit:a", Some(Reserve::TipBuild)),
            ("--other", Some(Reserve::TipRound))
        ]
    );
}

/// A cloud session takes `[pool.cloud] skips` from `repository.staging`, because its landing
/// rebases onto staging, even when the tree's own `ignite.toml` (for example from an older saved
/// commit) lacks that skip.
#[test]
fn a_cloud_tree_uses_stagings_skips_instead_of_its_own_ignite_toml() {
    let world = held_world();
    let staging_toml = "[repository]\nremote = \"origin\"\nstaging = \"staging\"\nmaster = \"master\"\n\
         trees = \".trees\"\nchecks = \"checks\"\n\
         [hub]\nurl = \"http://hub\"\nproject = \"test\"\n\
         [gate]\nthreshold = 0.004\nseconds = 60\n\
         [pool.cloud]\nlauncher = \"alpha\"\nenvironment = \"env_test\"\n\
         repository = \"https://example.invalid/repo\"\nlaunch_tier = \"light\"\n\
         skips = { unit = \"deferred on cloud\" }\n";
    ignite_core::config::Config::parse("ignite.toml", staging_toml).unwrap();
    let staging = Commit::new("2222222222222222222222222222222222222222").unwrap();
    world.git.set_tip("staging", staging.clone());
    world.git.set_file(&staging, "ignite.toml", staging_toml);
    // The tree's own `ignite.toml` does not skip `unit`.
    let tree_toml = "[repository]\nremote = \"origin\"\nstaging = \"staging\"\nmaster = \"master\"\n\
         trees = \".trees\"\nchecks = \"checks\"\n\
         [hub]\nurl = \"http://hub\"\nproject = \"test\"\n\
         [gate]\nthreshold = 0.004\nseconds = 60\n\
         [pool.cloud]\nlauncher = \"alpha\"\nenvironment = \"env_test\"\n\
         repository = \"https://example.invalid/repo\"\nlaunch_tier = \"light\"\n\
         skips = {}\n";
    ignite_core::config::Config::parse("ignite.toml", tree_toml).unwrap();
    fs::write(world.dir.join("ignite.toml"), tree_toml).unwrap();
    let mut settings = world.checks.settings.clone();
    settings.hostname = "cloud-cse_1".to_owned();
    settings.os = Os::Linux;
    settings.families = Some(vec!["unit".to_owned()]);
    let checks = Checks::new(
        settings,
        ResultCache::new(
            ignite_store::local::open_in_memory().unwrap(),
            world.hub.clone(),
            world.ctx.machine.clone(),
            world.ctx.clock.clone(),
        ),
        Box::new(FakeTrees::new(&world.dir, &["src/a.py"])),
        Box::new(FakeHistory::default()),
    );

    assert!(
        runnable_here(&checks, &world).is_empty(),
        "staging skips `unit`, so the cloud tree must not run it"
    );
}

#[test]
fn stage_dependent_commands_are_keyed_separately_and_rollback_reuses_legacy_results() {
    let mut world = held_world();
    tree_declares(
        &world,
        &TREE_MANIFEST
            .replace("--tree", "--{stage}")
            .replace("runner {checks}", "runner --{stage} {checks}"),
    );
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.candidate.enabled = true;
    for on in [false, true, false, true] {
        world.ctx.config.gate.family_shares = on;
        let run = run(&world, &["unit:a"]);
        assert_eq!(outcome(&run, "unit:a"), Outcome::Pass);
    }
    let commands = world.launcher.commands("lister");
    assert_eq!(commands.len(), 2, "{commands:?}");
    assert_eq!(commands[0], ["lister", "--legacy"]);
    assert_eq!(commands[1], ["lister", "--author"]);
    assert_eq!(world.launcher.commands("runner").len(), 2);
}

#[test]
fn a_nightly_failure_invalidates_the_candidate_discovery_without_a_source_edit() {
    let history = FakeHistory::default();
    let signals = history.signals.clone();
    *signals.lock().unwrap() = Some(ignite_core::score::shares::StageHistory::default());
    let mut world = world(
        &TREE_MANIFEST.replace("--tree", "--{stage}"),
        &["src/a.py"],
        history,
    );
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.family_shares = true;
    world.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    world.hub.set_open_regressions(vec![]);
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:desktop"}"#.into();
    for _ in 0..2 {
        assert_eq!(runnable_here(&world.checks, &world), ["unit:desktop"]);
    }
    assert_eq!(world.launcher.commands("lister").len(), 1);
    signals
        .lock()
        .unwrap()
        .as_mut()
        .unwrap()
        .failed_30d
        .insert("unit-nightly:small".into());
    assert_eq!(
        runnable_here(&world.checks, &world),
        ["unit:small", "unit:small-other-seat"]
    );
    let witnesses = || {
        world
            .checks
            .regression_checks(&world.ctx, &tree())
            .unwrap()
            .checks
            .into_iter()
            .all(|check| check.witness())
    };
    assert!(witnesses());
    assert_eq!(world.launcher.commands("lister").len(), 2);
    *signals.lock().unwrap() = None;
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:full"}"#.into();
    assert_eq!(runnable_here(&world.checks, &world), ["unit:full"]);
    assert!(witnesses());
    assert_eq!(world.launcher.commands("lister").len(), 3);
}

/// A candidate's oracle checks failed every round on scenarios the exporter explained as
/// unsupported, because the adapter's run never saw the failure history that turns a repeated
/// explanation into a harness advisory: only the `list` command was given it.
#[test]
fn a_candidate_run_reads_the_history_its_listing_read() {
    let history = FakeHistory::default();
    let mut signals = ignite_core::score::shares::StageHistory::default();
    signals.failed_30d.insert("unit:desktop".into());
    *history.signals.lock().unwrap() = Some(signals);
    let mut world = world(
        &TREE_MANIFEST.replace("--tree", "--{stage}"),
        &["src/a.py"],
        history,
    );
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.family_shares = true;
    world.hub.set_open_regressions(vec![]);
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:desktop"}"#.into();
    let mut options = options(false);
    options.class = Class::Tip;
    options.stage = RunStage::TipBefore;
    world
        .checks
        .run(&world.ctx, &tree(), &[name("unit:desktop")], &options);
    let runs = world.launcher.runs.lock().unwrap();
    let run = runs.iter().find(|s| s.args[0] == "runner").expect("ran");
    let listing = runs.iter().find(|s| s.args[0] == "lister").expect("listed");
    let history = |spec: &CommandSpec| {
        spec.env
            .iter()
            .find(|(k, _)| k == "IGNITE_STAGE_HISTORY")
            .map(|(_, v)| v.clone())
    };
    assert!(history(run).is_some(), "{:?}", run.env);
    assert_eq!(history(run), history(listing));
}

/// A cloud machine's hub client cannot list every open regression, only those its ticket's gate
/// needs. The listing must still hold a switched-off check the ticket holds, or the gate never
/// runs it and the landing is refused because it has not passed.
#[test]
fn the_gates_listing_requires_the_switched_off_checks_its_ticket_holds() {
    let mut world = world(
        &TREE_MANIFEST.replace("--tree", "--{stage}"),
        &["src/a.py"],
        FakeHistory::default(),
    );
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.family_shares = true;
    let ticket = TicketId::new("tk.7").unwrap();
    world.hub.set_open_regressions(vec![OpenRegression {
        check: name("unit:b"),
        ticket: ticket.clone(),
        off: true,
        retiring: false,
    }]);
    world.ctx.hub = Arc::new(SpyHub::new(world.hub.clone()).refusing(|method| {
        (method == "open_regressions").then(|| Error::Conflict("local only".into()))
    }));
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:a"}"#.into();
    let mut landing = options(false);
    landing.verb = "land".to_owned();
    landing.class = Class::Land;
    landing.stage = RunStage::Gate;
    landing.ticket = Some(ticket);

    world.checks.gate(&world.ctx, &tree(), &landing);

    let histories = world.launcher.histories.lock().unwrap();
    assert!(!histories.is_empty(), "no listing read a history file");
    for history in histories.iter() {
        assert_eq!(history["required"], serde_json::json!(["unit:b"]));
    }
}

#[test]
fn only_two_explicit_harness_failures_can_be_advisory_and_neither_is_cached() {
    for (active, first, second, expected) in [
        (true, "harness", "harness", true),
        (true, "harness", "fail", false),
        (true, "fail", "harness", false),
        (true, "harness", "hang", false),
        (true, "harness", "cannot-run", false),
        (true, "harness", "missing", false),
        (true, "hung-harness", "harness", false),
        (true, "harness", "hung-harness", false),
        (false, "harness", "harness", false),
    ] {
        let mut world = held_world();
        tree_declares(&world, &format!("{TREE_MANIFEST}\nharness_advisories=true"));
        world.ctx.config.gate.zero_extra_builds = true;
        world.ctx.config.candidate.enabled = true;
        world.ctx.config.gate.family_shares = active;
        let mut options = options(false);
        options.class = Class::Tip;
        options.stage = RunStage::TipBefore;
        if second == "missing" {
            world
                .launcher
                .script("unit:a", &[Some(first), None, None, None, None]);
        } else {
            world
                .launcher
                .script("unit:a", &[Some(first), Some(second)]);
        }
        let invoke = || {
            world
                .checks
                .run(&world.ctx, &tree(), &[name("unit:a")], &options)
        };
        let first = invoke();
        assert_eq!(
            first.advisories.contains_key(&name("unit:a")),
            expected,
            "{first:?}"
        );
        if expected {
            assert!(first.failed_keys.is_empty() && first.passed_keys.is_empty());
            assert_eq!(outcome(&first, "unit:a"), Outcome::Incomplete);
            let retried = invoke();
            assert_eq!(retried.from_cache, 0);
            assert_eq!(outcome(&retried, "unit:a"), Outcome::Pass);
        } else {
            assert_eq!(outcome(&first, "unit:a"), Outcome::Fail);
        }
    }
}

/// Protected checks cannot be deferred as harness advisories, so two explicit harness failures
/// remain `Outcome::Fail` instead of becoming `Outcome::Incomplete` (`Unreported`).
#[test]
fn protected_checks_never_become_harness_advisories() {
    let mut world = held_world();
    tree_declares(&world, &format!("{TREE_MANIFEST}\nharness_advisories=true"));
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.family_shares = true;
    world.ctx.config.rules.protected = vec!["unit".to_owned()];
    let mut options = options(false);
    options.class = Class::Tip;
    options.stage = RunStage::TipBefore;
    world
        .launcher
        .script("unit:a", &[Some("harness"), Some("harness")]);
    let run = world
        .checks
        .run(&world.ctx, &tree(), &[name("unit:a")], &options);
    assert!(!run.advisories.contains_key(&name("unit:a")));
    assert_eq!(outcome(&run, "unit:a"), Outcome::Fail);
}

/// The candidate list itself can require a variant that has no failure history.
pub(crate) fn candidate_recordings() -> Vec<crate::tip::TipCheck> {
    let history = FakeHistory::default();
    *history.signals.lock().unwrap() = Some(ignite_core::score::shares::StageHistory::default());
    let mut world = world(
        &TREE_MANIFEST.replace("--tree", "--{stage}"),
        &["src/a.py"],
        history,
    );
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.family_shares = true;
    world.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    world.hub.set_open_regressions(vec![]);
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:popular"}
{"check":"unit:small-other-seat","candidate_required":true}"#
        .into();
    let read = || {
        world
            .checks
            .regression_checks(&world.ctx, &tree())
            .unwrap()
            .checks
    };
    let first = read();
    let cached = read();
    assert_eq!(world.launcher.commands("lister").len(), 1);
    assert_eq!(first.len(), 2);
    assert_eq!(cached.len(), 2);
    for newly_listed in first {
        let item = cached.iter().find(|c| c.key == newly_listed.key).unwrap();
        assert_eq!(item.witness(), newly_listed.witness());
        assert_eq!(item.witness(), item.check == name("unit:small-other-seat"));
    }
    cached
}

pub(super) fn overdue_audits(world: &World) -> (Commit, String) {
    use ignite_core::explore::AuditReply;

    tree_config(
        world,
        "os = \"macos\"\n[candidate]\nenabled = true\n[audits]\npersistent_percent = 2.0",
    );
    let committed = fs::read_to_string(world.dir.join("ignite.toml"))
        .unwrap()
        .replace(
            "[gate]",
            "[gate]\nzero_extra_builds = true\nfamily_shares = true",
        );
    let staging = Commit::new("ba5e123").unwrap();
    world.git.set_file(&staging, "ignite.toml", &committed);
    world.hub.script_audit_work(AuditReply {
        enabled: true,
        overdue: true,
        ..AuditReply::default()
    });
    (staging, committed)
}

#[test]
fn scheduled_reports_reuse_full_results_and_still_run_the_nightly_matrix_during_audit_debt() {
    use crate::manifests::{refresh_schedule_policy, refresh_tip_policy, schedule_policy_changed};
    use ignite_core::tipround::native::{Coverage, Request as Sweep, schedules};

    let mut world = held_world();
    let (staging, committed) = overdue_audits(&world);
    refresh_tip_policy(&mut world.ctx);
    assert!(world.ctx.config.gate.zero_extra_builds);
    let smoke = format!(
        "{TREE_MANIFEST}native_tier = \"scheduled\"\nstage = \"nightly\"\ncpu_minutes = 1\n"
    );
    let matrix = smoke
        .replace("family.unit", "family.matrix")
        .replace("--tree", "--{stage}");
    tree_declares(
        &world,
        &format!(
            "{smoke}{matrix}family_shares_only = true\nschedule_hours = 24\nschedule_cloud = true\n"
        ),
    );
    let strict = world.checks.run(
        &world.ctx,
        &tree(),
        &[name("unit:a"), name("unit:b")],
        &RunOptions {
            stage: RunStage::TipBefore,
            class: Class::Tip,
            ..options(false)
        },
    );
    assert!(strict.passed());
    let executions = world.launcher.commands("runner").len();
    assert!(executions > 0);

    let listing = &world.launcher.listing;
    listing
        .lock()
        .unwrap()
        .push_str("{\"check\":\"matrix:full\"}\n");
    let mut worker = world.ctx.clone();
    refresh_schedule_policy(&mut worker);
    let (checks, _) = world
        .checks
        .open_for(&worker, &tree(), RunStage::TipAfter)
        .unwrap();
    let jobs = schedules(&worker.config, &checks.settings.manifest);
    assert_eq!(jobs.len(), 2);
    for schedule in jobs {
        let cloud = schedule.cloud;
        let mut job = Coverage::new(schedule, Timestamp::EPOCH);
        job.target = Some(Commit::new("abc1234").unwrap());
        let report = world
            .checks
            .native_report(&worker, &tree(), &job, false)
            .unwrap();
        let expected = if cloud { 1 } else { 2 };
        assert!(
            matches!(report, Sweep::Report { passed, total, incomplete: None, .. }
            if passed == expected && total == expected),
            "{report:?}"
        );
    }
    let runs = world.launcher.commands("runner");
    assert_eq!(runs.len(), executions + 1, "{runs:?}");
    assert_eq!(runs.last().unwrap(), &["runner", "matrix:full"]);
    let lists = world.launcher.commands("lister");
    assert!(lists.iter().any(|args| args[1] == "--nightly"));
    assert_eq!(world.hub.audit_work_requests().len(), 1);

    world.git.set_file(
        &staging,
        "ignite.toml",
        &committed.replace("zero_extra_builds = true", "zero_extra_builds = false"),
    );
    assert!(schedule_policy_changed(&worker));
    refresh_schedule_policy(&mut worker);
    assert!(
        world
            .checks
            .run_native(&worker, &tree(), "unit", false)
            .is_err()
    );
}
