//! A cloud container never starts a listing that its hang limit would end, and no landing or
//! `ignite check` starts one that costs more than a whole gate may spend.
//!
//! `unit` stands for a family whose listing plays every check, at the cost measured for the
//! game's recordings on 2026-12-23: 5,400 CPU seconds, on containers of 4 cores.

use super::*;
use crate::checks::TestVerb;
use crate::tip::{FamilyFilter, ListingPhase, TipSet};
use ignite_core::protocol::hub::OpenRegression;
use ignite_core::tipround::shared::train::{Evidence, Pin, TrainId, sealed};

const HEAVY: u32 = 5400;

fn container(list_cpu_seconds: u32, changed: &[&str]) -> World {
    let manifest = format!(
        r#"
[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
inputs = ["src"]
digest_inputs = ["src"]
list = "lister"
run = "runner {{checks}}"
list_cpu_seconds = {list_cpu_seconds}
gate_list_paths = ["src/cards/*.py"]
list_groups = ["groups", '{{"groups":["red","blue"],"reserved":["fixtures"]}}']
"#
    );
    let mut w = world(&manifest, changed, FakeHistory::default());
    fs::create_dir_all(w.dir.join("src/cards")).unwrap();
    fs::write(w.dir.join("src/cards/red.py"), "red").unwrap();
    w.ctx.config.gate.zero_extra_builds = true;
    w.ctx.machine = MachineId::new("cloud-cse_1").unwrap();
    w.ctx.config.pool.cloud = Some(
        serde_json::from_value(serde_json::json!({
            "launcher": "local", "environment": "env_1", "launch_tier": "light",
            "repository": "https://example.invalid/repo", "cores": 4,
        }))
        .unwrap(),
    );
    *w.launcher.listing.lock().unwrap() = r#"{"check":"unit:red/play/a","digest":"1"}"#.into();
    w
}

fn tree() -> TreeId {
    TreeId::new("tree-01").unwrap()
}

fn landing() -> RunOptions {
    RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        ..options(false)
    }
}

/// The gate that restores full coverage asks for every family whole.
#[test]
fn a_gate_in_a_container_leaves_a_listing_it_cannot_finish_to_the_tip() {
    let mut w = container(HEAVY, &["src/words.txt"]);
    w.ctx.config.gate.zero_extra_builds = false;
    let gated = w.checks.gate(&w.ctx, &tree(), &landing());
    assert!(gated.run.passed(), "{:?}", gated.run);
    assert!(w.launcher.commands("lister").is_empty());
    // The landing reads `cold_families` for what it leaves to tip verification.
    assert_eq!(gated.run.cold_families, ["unit"]);
    let lines = crate::checks::verbs::render(&crate::checks::gate::gate_lines(&gated));
    assert!(lines.contains("unit not listed"), "{lines}");
    assert!(lines.contains("tip verification runs them all"), "{lines}");
}

#[test]
fn a_gate_in_a_container_still_lists_the_files_the_change_edits() {
    let w = container(HEAVY, &["src/cards/red.py"]);
    let gated = w.checks.gate(&w.ctx, &tree(), &landing());
    assert!(gated.run.passed(), "{:?}", gated.run);
    assert_eq!(w.launcher.commands("lister").len(), 1);
    assert!(gated.run.left_whole.is_empty());
}

#[test]
fn a_listing_that_fits_a_container_or_runs_on_a_fleet_machine_is_made() {
    // 1,400 CPU seconds on 4 cores are well inside half of the 30-minute limit.
    let fits = container(1400, &[]);
    let mut fleet = container(HEAVY, &[]);
    fleet.ctx.machine = MachineId::new("m-1").unwrap();
    for w in [fits, fleet] {
        let mut run = CheckRun::default();
        let listed = w
            .checks
            .prepare(&w.ctx, &with_tree(&w), &["unit"], &options(false), &mut run);
        assert_eq!(listed.len(), 1, "{run:?}");
        assert_eq!(w.launcher.commands("lister"), [["lister"]]);
        assert!(run.left_whole.is_empty());
    }
}

/// A release train lists in the `tip` class on the fleet's machines, whole.
#[test]
fn the_tip_still_lists_the_whole_family() {
    let mut w = container(HEAVY, &[]);
    w.ctx.machine = MachineId::new("m-1").unwrap();
    let set = w.checks.regression_checks(&w.ctx, &tree()).unwrap();
    assert!(set.unlisted.is_empty(), "{:?}", set.unlisted);
    assert_eq!(set.checks.len(), 1);
    assert_eq!(w.launcher.commands("lister"), [["lister"]]);
}

#[test]
fn a_test_in_a_container_runs_a_named_group_and_refuses_the_whole_family() {
    let w = container(HEAVY, &[]);
    let verb = TestVerb {
        checks: w.checks.clone(),
        express: None,
    };
    let whole = verb.run(&w.ctx, &super::named::test_request(&w, &["unit:*play*"]));
    assert_eq!(whole.exit, Exit::Usage, "{}", whole.text);
    assert!(whole.text.contains("unit not listed"), "{}", whole.text);
    assert!(w.launcher.commands("lister").is_empty());

    let named = verb.run(
        &w.ctx,
        &super::named::test_request(&w, &["unit:red/play/a"]),
    );
    assert_eq!(named.exit, Exit::Success, "{}", named.text);
    assert_eq!(w.launcher.commands("lister"), [["lister", "red"]]);
}

/// The index of the groups can fail, and the whole listing was then the fallback.
#[test]
fn a_failed_group_listing_does_not_fall_back_to_the_whole_family() {
    let w = container(HEAVY, &[]);
    *w.launcher.list_exit.lock().unwrap() = 1;
    let result = run(&w, &["unit:red/play/a"]);
    assert_eq!(result.left_whole, ["unit"]);
    assert_eq!(w.launcher.commands("lister"), [["lister", "red"]]);
}

/// A landing compares a failed check with its base by the check's name.
#[test]
fn a_landing_in_a_container_runs_a_named_check_through_its_group() {
    let w = container(HEAVY, &[]);
    let result = w
        .checks
        .run(&w.ctx, &tree(), &[name("unit:red/play/a")], &landing());
    assert!(result.passed(), "{result:?}");
    assert_eq!(w.launcher.commands("lister"), [["lister", "red"]]);
}

fn with_tree(w: &World) -> crate::checks::OpenTree {
    w.checks.open(&w.ctx, &tree()).unwrap().1
}

/// [`container`] on a fleet machine, whose gates may spend 12 CPU minutes in all.
fn fleet(changed: &[&str]) -> World {
    let mut w = container(HEAVY, changed);
    w.ctx.machine = MachineId::new("m-1").unwrap();
    w.ctx.config.gate.total_cpu_minutes = 12;
    w
}

fn checking() -> RunOptions {
    RunOptions {
        verb: "check".to_owned(),
        ..options(false)
    }
}

/// The `IGNITE_GATE_PATHS` of each listing command.
fn listed_paths(w: &World) -> Vec<Option<String>> {
    let runs = w.launcher.runs.lock().unwrap();
    runs.iter()
        .filter(|spec| spec.args[0] == "lister")
        .map(|spec| {
            let paths = spec.env.iter().find(|(k, _)| k == "IGNITE_GATE_PATHS");
            paths.map(|(_, v)| v.clone())
        })
        .collect()
}

/// `src/rules.rs` stands for a crate that every check of the family plays through.
#[test]
fn a_fleet_gate_of_a_change_that_edits_no_card_lists_nothing() {
    for options in [landing(), checking()] {
        for full_coverage in [false, true] {
            let mut w = fleet(&["src/rules.rs"]);
            w.ctx.config.gate.zero_extra_builds = !full_coverage;
            let gated = w.checks.gate(&w.ctx, &tree(), &options);
            assert!(gated.run.passed(), "{:?}", gated.run);
            assert!(w.launcher.commands("lister").is_empty());
            if full_coverage {
                assert_eq!(gated.run.left_whole, ["unit"]);
            }
        }
    }
}

/// A deletion, a repaired regression and full coverage each asked for the whole listing.
#[test]
fn a_fleet_gate_lists_the_edited_cards_and_the_card_of_the_check_it_repairs() {
    for options in [landing(), checking()] {
        for full_coverage in [false, true] {
            let mut w = fleet(&["src/cards/red.py"]);
            w.ctx.config.gate.zero_extra_builds = !full_coverage;
            let ticket: TicketId = "ABCD".parse().unwrap();
            w.hub.set_open_regressions(vec![OpenRegression {
                check: name("unit:blue/play/b"),
                ticket: ticket.clone(),
                off: false,
                retiring: false,
            }]);
            *w.launcher.listing.lock().unwrap() = concat!(
                r#"{"check":"unit:red/play/a","digest":"1"}"#,
                "\n",
                r#"{"check":"unit:blue/play/b","digest":"2"}"#
            )
            .into();
            let options = RunOptions {
                ticket: Some(ticket),
                ..options.clone()
            };
            let gated = w.checks.gate(&w.ctx, &tree(), &options);
            assert!(gated.run.passed(), "{:?}", gated.run);
            assert_eq!(w.launcher.commands("lister"), [["lister", "blue"]]);
            let red = r#"["src/cards/red.py"]"#.to_owned();
            assert_eq!(listed_paths(&w), [Some(red)]);
            assert_eq!(outcome(&gated.run, "unit:blue/play/b"), Outcome::Pass);
        }
    }
}

#[test]
fn a_fleet_gate_that_deletes_a_card_lists_the_other_cards_it_edits() {
    let w = fleet(&["src/cards/red.py", "src/cards/gone.py"]);
    let mut trees = FakeTrees::new(&w.dir, &["src/cards/red.py", "src/cards/gone.py"]);
    trees.deleted.push("src/cards/gone.py".to_owned());
    let checks = daemon(&w, ignite_store::local::open_in_memory().unwrap(), trees);
    let gated = checks.gate(&w.ctx, &tree(), &landing());
    assert!(gated.run.passed(), "{:?}", gated.run);
    assert_eq!(
        listed_paths(&w),
        [Some(r#"["src/cards/red.py"]"#.to_owned())]
    );
}

/// A listing of the edited cards says nothing of the others: their last results stand, and no
/// one takes them for passed now or for deleted.
#[test]
fn a_check_a_partial_listing_leaves_out_keeps_its_verdict() {
    let w = fleet(&["src/cards/red.py"]);
    let red = r#"{"check":"unit:red/play/a","digest":"1"}"#;
    let blue = r#"{"check":"unit:blue/play/b","digest":"2"}"#;
    *w.launcher.listing.lock().unwrap() = format!("{red}\n{blue}");
    // The round of a train lists the family whole and keeps the listing.
    let set = w.checks.regression_checks(&w.ctx, &tree()).unwrap();
    assert_eq!(set.checks.len(), 2);
    let whole = tipping();
    let both = [name("unit:red/play/a"), name("unit:blue/play/b")];
    assert_eq!(w.checks.run(&w.ctx, &tree(), &both, &whole).ran, 2);

    // An engine edit gives the family a new listing key.
    w.git.set_object("src", Oid::new("b".repeat(40)).unwrap());
    *w.launcher.listing.lock().unwrap() = red.replace('1', "3");
    let gated = w.checks.gate(&w.ctx, &tree(), &landing());
    assert!(gated.run.passed(), "{:?}", gated.run);
    assert_eq!(w.launcher.commands("lister").len(), 2);
    let judged = |check: &CheckName| check.as_str() == "unit:blue/play/b";
    assert!(!gated.run.outcomes.iter().any(|(check, _)| judged(check)));
    assert!(!gated.run.authoritative_listings.contains_key("unit"));
    assert_eq!(w.checks.latest_listing("unit").unwrap().checks.len(), 2);
    assert_eq!(w.hub.listing_keys().len(), 1);

    // `src` is an input of the checks here, so their results are found again at its old content.
    w.git.set_object("src", Oid::new("a".repeat(40)).unwrap());
    let after = w.checks.run(&w.ctx, &tree(), &both[1..], &whole);
    assert_eq!((after.ran, after.from_cache), (0, 1), "{after:?}");
}

#[test]
fn a_fleet_machine_lists_the_whole_family_for_a_test_and_to_confirm_a_deletion() {
    let w = fleet(&[]);
    let verb = TestVerb {
        checks: w.checks.clone(),
        express: None,
    };
    let reply = verb.run(&w.ctx, &super::named::test_request(&w, &["unit:*"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(w.launcher.commands("lister"), [["lister"]]);

    let w = fleet(&[]);
    let families = ["unit".to_owned()];
    let run = w
        .checks
        .verify_held(&w.ctx, &tree(), &[], &families, &landing(), &|_| false);
    assert!(run.authoritative_listings.contains_key("unit"), "{run:?}");
    assert_eq!(w.launcher.commands("lister"), [["lister"]]);
}

fn tipping() -> RunOptions {
    RunOptions {
        verb: "tip".to_owned(),
        class: Class::Tip,
        stage: RunStage::TipBefore,
        ..options(false)
    }
}

const RED: &str = r#"{"check":"unit:red/play/a","digest":"1"}"#;
const BLUE: &str = r#"{"check":"unit:blue/play/b","digest":"2"}"#;

fn list(w: &World, lines: &[&str]) {
    *w.launcher.listing.lock().unwrap() = lines.join("\n");
}

/// A culprit search and a revert's probes run one check at commits no listing is kept for.
#[test]
fn a_tip_run_of_a_named_check_lists_its_group_unless_a_listing_is_kept() {
    let red = [name("unit:red/play/a")];
    let w = fleet(&[]);
    let run = w.checks.run(&w.ctx, &tree(), &red, &tipping());
    assert!(run.passed(), "{run:?}");
    assert!(!run.authoritative_listings.contains_key("unit"));
    assert_eq!(w.launcher.commands("lister"), [["lister", "red"]]);

    let w = fleet(&[]);
    w.checks.regression_checks(&w.ctx, &tree()).unwrap();
    let run = w.checks.run(&w.ctx, &tree(), &red, &tipping());
    assert!(run.passed(), "{run:?}");
    assert_eq!(w.launcher.commands("lister"), [["lister"]]);
}

#[test]
fn the_batches_of_a_family_list_only_their_groups() {
    let w = fleet(&[]);
    let batches = [(0, vec![name("unit:red/play/a")])];
    let (run, ran) = w.checks.run_batches(
        &w.ctx,
        &tree(),
        "unit",
        &batches,
        &tipping(),
        &crate::checks::BatchCallbacks {
            claim: &|_| true,
            pair: None,
            failed: &|_| {},
            passed: &|_| {},
            stop: None,
        },
    );
    assert!(run.passed() && ran == 1, "{run:?}");
    assert_eq!(w.launcher.commands("lister"), [["lister", "red"]]);
}

/// A search asks for a new card's check at commits from before the card.
#[test]
fn a_tip_run_of_a_card_the_tree_lacks_lists_nothing() {
    let w = fleet(&[]);
    let gone = name("unit:green/play/a");
    let run = w.checks.run(&w.ctx, &tree(), &[gone], &tipping());
    assert_eq!(outcome(&run, "unit:green/play/a"), Outcome::Incomplete);
    assert!(w.launcher.commands("lister").is_empty());
}

/// Lists as a sweep of `master` does when `edited` changed since the last whole listing, with
/// `unit:blue/play/b` an open regression and `unit:red/play/z` a witness of the train.
fn sweep(w: &mut World, edited: Option<&[&str]>) -> TipSet {
    narrowed(w, edited, false)
}

/// [`sweep`], or with `required` the round of a train that edited those files.
fn narrowed(w: &mut World, edited: Option<&[&str]>, required: bool) -> TipSet {
    w.ctx.config.candidate.enabled = true;
    w.ctx.config.train.enabled = true;
    w.ctx.config.machine.get_mut("local").unwrap().os = Some(ignite_core::config::Os::Macos);
    w.hub.set_open_regressions(vec![OpenRegression {
        check: name("unit:blue/play/b"),
        ticket: "ABCD".parse().unwrap(),
        off: false,
        retiring: false,
    }]);
    let edited = edited
        .map(|paths| {
            (
                "unit".to_owned(),
                paths.iter().map(|p| (*p).to_owned()).collect(),
            )
        })
        .into_iter()
        .collect();
    w.checks
        .regression_with_witnesses_in(
            &w.ctx,
            &tree(),
            ListingPhase::All,
            &[name("unit:red/play/z")].into(),
            &BTreeSet::new(),
            FamilyFilter::Edited(crate::tip::Narrowed {
                edited: &edited,
                required,
            }),
        )
        .unwrap()
}

/// What a sweep does not list is not reported: not as passed, not as missing, not as deleted.
fn says_nothing_of_the_rest(set: &TipSet) {
    assert_eq!(set.partial, ["unit".to_owned()].into());
    assert!(!set.authoritative_listings.contains_key("unit"));
    assert!(set.dropped_witnesses.is_empty());
    assert!(set.unlisted.is_empty(), "{:?}", set.unlisted);
}

#[test]
fn a_sweep_lists_only_the_cards_edited_since_the_whole_listing() {
    let mut w = fleet(&[]);
    list(&w, &[RED]);
    let edited = ["src/cards/gone.py", "src/cards/red.py", "src/rules.rs"];
    let set = sweep(&mut w, Some(&edited));
    let red = r#"["src/cards/red.py"]"#.to_owned();
    assert_eq!(listed_paths(&w), [Some(red)]);
    assert_eq!(set.checks.len(), 1);
    says_nothing_of_the_rest(&set);
    // Neither this machine nor the hub keeps it as the family's listing.
    assert!(w.checks.latest_listing("unit").is_none());
    assert_eq!(w.checks.listed_whole_at("unit"), None);

    let mut w = fleet(&[]);
    let set = sweep(&mut w, Some(&["src/rules.rs"]));
    assert!(w.launcher.commands("lister").is_empty());
    assert!(set.checks.is_empty());
    says_nothing_of_the_rest(&set);
}

/// A witness that its whole group no longer names was deleted, so the train does not wait for it.
#[test]
fn a_trains_round_lists_the_edited_cards_and_the_groups_of_the_checks_it_must_name() {
    for (edited, paths) in [
        (
            "src/cards/red.py",
            Some(r#"["src/cards/red.py"]"#.to_owned()),
        ),
        ("src/rules.rs", None),
    ] {
        let mut w = fleet(&[]);
        list(&w, &[RED, BLUE]);
        let set = narrowed(&mut w, Some(&[edited]), true);
        assert_eq!(w.launcher.commands("lister"), [["lister", "red", "blue"]]);
        assert_eq!(listed_paths(&w), [paths]);
        assert_eq!(set.checks.len(), 2);
        assert_eq!(set.partial, ["unit".to_owned()].into());
        assert!(!set.authoritative_listings.contains_key("unit"));
        assert_eq!(set.dropped_witnesses, [name("unit:red/play/z")]);
        assert!(set.unlisted.is_empty(), "{:?}", set.unlisted);
        assert!(w.checks.latest_listing("unit").is_none());
    }
}

/// Without its groups, the listing would take every witness for deleted.
#[test]
fn a_trains_round_that_cannot_list_the_groups_waits_for_the_family() {
    // The second train edits no card, and its round once listed the whole family instead.
    for edited in ["src/cards/red.py", "src/rules.rs"] {
        let mut w = fleet(&[]);
        list(&w, &[RED]);
        *w.launcher.list_exit.lock().unwrap() = 1;
        let set = narrowed(&mut w, Some(&[edited]), true);
        assert!(set.dropped_witnesses.is_empty());
        assert_eq!(set.unlisted.len(), 1, "{:?}", set.unlisted);
        let listers = w.launcher.commands("lister");
        assert!(listers.iter().all(|args| args.len() > 1), "{listers:?}");
    }
}

/// A train's first generation lists a family whole when that is due. The sweep of the `master` that a train
/// shipped then finds the listing the train kept.
#[test]
fn a_whole_listing_a_train_kept_answers_the_sweep_after_it() {
    let mut w = fleet(&[]);
    list(&w, &[RED, BLUE]);
    let whole = sweep(&mut w, None);
    assert_eq!(listed_paths(&w), [None]);
    assert_eq!(w.checks.listed_whole_at("unit"), Some(w.ctx.clock.now()));
    for set in [whole, sweep(&mut w, Some(&["src/cards/red.py"]))] {
        assert!(set.partial.is_empty());
        assert_eq!(set.checks.len(), 2);
        assert_eq!(set.authoritative_listings["unit"].len(), 2);
        assert_eq!(set.dropped_witnesses, [name("unit:red/play/z")]);
    }
    assert_eq!(w.launcher.commands("lister").len(), 1);

    let mut w = fleet(&[]);
    w.ctx.config.train.enabled = true;
    w.ctx.config.candidate.enabled = true;
    w.ctx.config.machine.get_mut("local").unwrap().os = Some(ignite_core::config::Os::Macos);
    w.hub.set_open_regressions(Vec::new());
    let none = BTreeSet::new();
    let round = w.checks.regression_with_witnesses_in(
        &w.ctx,
        &tree(),
        ListingPhase::Other,
        &none,
        &BTreeSet::new(),
        FamilyFilter::All,
    );
    assert!(round.unwrap().authoritative_listings.contains_key("unit"));
    assert_eq!(listed_paths(&w), [None]);
}

/// What a round of a release train did, as its own process.
struct Round {
    evidence: Evidence,
    /// The commands that listed the family before the round knew what to run.
    listed: Vec<Vec<String>>,
    ran: Vec<CheckName>,
}

/// Lists the edited card and the group of an open regression with nothing in memory from earlier
/// rounds, looks up the passes the hub holds, and runs the other checks. `edited` are the files
/// the train edits.
fn generation(w: &mut World, number: u64, edited: &[&str]) -> Round {
    let local = listings::open_local(&listings::local_file(w));
    let mut trees = FakeTrees::new(&w.dir, &[]);
    trees.tracked = ["src/a.py", "src/cards/red.py", "lib/blue.py"]
        .map(str::to_owned)
        .to_vec();
    w.checks = daemon(w, local, trees);
    let before = w.launcher.commands("lister").len();
    let set = narrowed(w, Some(edited), true);
    let listed = w.launcher.commands("lister").split_off(before);
    let mut required: Vec<_> = set.checks.iter().map(|check| check.key.clone()).collect();
    required.sort_by(|a, b| a.check.cmp(&b.check));
    let passes = |hits: Vec<Option<CachedResult>>| -> Vec<ResultKey> {
        let passed = |hit: &CachedResult| hit.outcome == Outcome::Pass;
        let hits = hits.into_iter().flatten().filter(passed);
        hits.map(|hit| hit.key).collect()
    };
    let stored = passes(w.ctx.hub.lookup(&required).unwrap());
    let missing = required.iter().filter(|key| !stored.contains(key));
    let ran: Vec<_> = missing.map(|key| key.check.clone()).collect();
    if !ran.is_empty() {
        let run = w.checks.run(&w.ctx, &tree(), &ran, &tipping());
        assert!(run.passed(), "{run:?}");
    }
    let evidence = Evidence {
        pin: Pin {
            train: TrainId(1),
            generation: number,
            head: "a".repeat(40).parse().unwrap(),
        },
        platform: ignite_core::config::Os::Macos,
        policy_hash: "c".repeat(64).parse().unwrap(),
        listing_complete: set.unlisted.is_empty(),
        passed: passes(w.ctx.hub.lookup(&required).unwrap()),
        required,
        failed: vec![],
        dropped_witnesses: set.dropped_witnesses,
        deferred: vec![],
        incomplete: vec![],
        failed_listings: vec![],
        listing_failures: BTreeMap::new(),
    };
    Round {
        evidence,
        listed,
        ran,
    }
}

/// Whether the hub's rule for promotion accepts `evidence` from the train's only verifier.
fn seals(evidence: &Evidence) -> bool {
    let hosts = [evidence.platform].into_iter();
    let reports = std::slice::from_ref(evidence);
    sealed(&evidence.pin, &evidence.policy_hash, hosts, reports)
}

/// Each generation listed the edited cards again, though a repair often changes nothing that
/// the listing reads. Three generations made three listings here, and now make two: the second
/// repairs a file outside the family, and the third repairs the edited card.
#[test]
fn a_generation_lists_the_edited_cards_again_only_when_its_repair_changed_what_they_read() {
    let mut w = fleet(&[]);
    let card = ["src/cards/red.py"];
    let both = [name("unit:blue/play/b"), name("unit:red/play/a")];
    let groups = [["lister", "red", "blue"]];
    list(&w, &[RED, BLUE]);
    let first = generation(&mut w, 1, &card);
    assert_eq!(first.listed, groups);
    assert_eq!(first.ran, both);
    assert!(seals(&first.evidence));

    w.git.set_object("docs", Oid::new("d".repeat(40)).unwrap());
    let second = generation(&mut w, 2, &["docs/notes.md", card[0]]);
    assert!(second.listed.is_empty(), "{:?}", second.listed);
    assert!(second.ran.is_empty(), "{:?}", second.ran);
    let (first, second) = (first.evidence, second.evidence);
    assert_eq!(second.required, first.required);
    assert_eq!(second.dropped_witnesses, first.dropped_witnesses);
    assert!(seals(&second));
    // Neither round's listing is taken for the family's inventory, here or on another machine.
    assert!(w.checks.latest_listing("unit").is_none());
    assert_eq!(w.checks.listed_whole_at("unit"), None);
    assert!(w.hub.listing_keys().is_empty());

    fs::write(w.dir.join(card[0]), "repaired").unwrap();
    w.git.set_object("src", Oid::new("b".repeat(40)).unwrap());
    list(&w, &[&RED.replace('1', "3"), BLUE]);
    let third = generation(&mut w, 3, &card);
    assert_eq!(third.listed, groups);
    assert_eq!(third.ran, both);
    let mut third = third.evidence;
    assert!(seals(&third));
    // A pass at the inputs from before the repair is no evidence for the repaired card.
    third.passed.pop();
    assert!(!seals(&third));
    third.passed.push(first.passed[1].clone());
    assert!(!seals(&third));
}

/// The files that a listed check names can change under the same listing key. The round then
/// lists the edited cards again, with the groups of the checks it must name: without them it
/// would take every witness for deleted, and the train could ship without its pass.
#[test]
fn a_stale_narrowed_listing_is_made_again_with_the_groups_it_must_name() {
    let mut w = fleet(&[]);
    let card = ["src/cards/red.py"];
    let blue = r#"{"check":"unit:blue/play/b","digest":"2","inputs":["lib/blue.py"]}"#;
    list(&w, &[RED, blue]);
    let edit = |w: &World, digit: &str| {
        let oid = Oid::new(digit.repeat(40)).unwrap();
        w.git.set_object("lib/blue.py", oid.clone());
        w.git.set_object("lib", oid);
    };
    edit(&w, "a");
    let first = generation(&mut w, 1, &card);
    edit(&w, "b");
    let second = generation(&mut w, 2, &card);
    assert_eq!(second.listed, [["lister", "red", "blue"]]);
    assert_eq!(second.listed, first.listed);
    assert_eq!(second.ran, [name("unit:blue/play/b")]);
    assert_eq!(second.evidence.required.len(), 2);
    assert!(seals(&second.evidence));
}

/// A fleet machine whose newest listing of `unit` is not kept for the tree's inputs, as after
/// an edit, with the verb that tests it and the whole listing's one command already made.
fn edited_since_listed(changed: &[&str]) -> (World, TestVerb) {
    let w = fleet(changed);
    *w.launcher.listing.lock().unwrap() = r#"{"check":"unit:red/play/a","digest":"1"}
{"check":"unit:blue/play/b","digest":"2"}"#
        .into();
    let verb = TestVerb {
        checks: w.checks.clone(),
        express: None,
    };
    let reply = verb.run(&w.ctx, &super::named::test_request(&w, &["unit:*"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    w.git.set_object("src", Oid::new("e".repeat(40)).unwrap());
    *w.launcher.listing.lock().unwrap() = r#"{"check":"unit:red/play/a","digest":"3"}"#.into();
    (w, verb)
}

#[test]
fn a_test_of_unqualified_names_lists_only_their_groups() {
    for words in [vec!["red/play"], vec!["red/play", "unit:red/play/a"]] {
        let (w, verb) = edited_since_listed(&[]);
        let reply = verb.run(&w.ctx, &super::named::test_request(&w, &words));
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        let listed = w.launcher.commands("lister");
        assert_eq!(listed[1..], [["lister", "red"]], "{words:?}");
        assert!(!reply.text.contains("CPU-minutes"), "{}", reply.text);
    }
}

#[test]
fn a_test_of_a_name_no_listing_holds_does_not_list_a_costly_family() {
    let (w, verb) = edited_since_listed(&[]);
    let reply = verb.run(&w.ctx, &super::named::test_request(&w, &["a_new_name"]));
    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert!(reply.text.contains("unit not listed"), "{}", reply.text);
    assert_eq!(w.launcher.commands("lister").len(), 1);
}

#[test]
fn a_test_of_a_misspelled_group_does_not_list_a_costly_family() {
    let (w, verb) = edited_since_listed(&[]);
    let reply = verb.run(&w.ctx, &super::named::test_request(&w, &["unit:rde/"]));
    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert_eq!(w.launcher.commands("lister").len(), 1);
}

#[test]
fn a_test_that_lists_a_costly_family_whole_says_the_cost_and_the_edited_groups() {
    let (w, verb) = edited_since_listed(&["src/cards/red.py"]);
    let reply = verb.run(&w.ctx, &super::named::test_request(&w, &["unit:*"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(w.launcher.commands("lister")[1], ["lister"]);
    let cost = format!("about {} CPU-minutes", HEAVY.div_ceil(60));
    assert!(reply.text.contains(&cost), "{}", reply.text);
    assert!(
        reply.text.contains("`ignite test unit:red/`"),
        "{}",
        reply.text
    );
}
