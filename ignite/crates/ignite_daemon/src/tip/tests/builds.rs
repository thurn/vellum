//! The build step: a round runs its build checks first, ends when one fails, and pushes no ref
//! but `master`.

use std::sync::{Condvar, Mutex, mpsc};
use std::time::Duration;

use super::rounds::{connect_machine, running_hub, select};
use super::*;

/// `unit:<text>`, an ordinary check, and `vet:<text>`, a build check. `vet` sorts after `unit`,
/// so without a build step its family would run second.
fn vet(text: &str, hash: char) -> TipCheck {
    let mut check = check(text, hash);
    check.check = name(&format!("vet:{text}"));
    check.key.check = check.check.clone();
    check.family = "vet".to_owned();
    check.kind = TipCheckKind::Build;
    check
}

/// A world whose `vet` family is declared `builds = true`, with `staging` at `bbbb000` listing
/// `vet:a` and `unit:b`.
fn world() -> (World, Commit) {
    let world = World::new();
    let tip = commit("bbbb000");
    world.land(&tip);
    world
        .work
        .set_checks(&tip, vec![vet("a", 'a'), check("b", 'b')]);
    (world, tip)
}

/// The checks of each run, in the order they ran.
fn run_order(world: &World) -> Vec<Vec<String>> {
    world
        .work
        .runs()
        .into_iter()
        .map(|run| run.2.iter().map(ToString::to_string).collect())
        .collect()
}

fn branches_pushed(world: &World) -> Vec<(String, Commit)> {
    world
        .git
        .pushes()
        .into_iter()
        .map(|(_, at, branch)| (branch, at))
        .collect()
}

#[test]
fn the_build_checks_run_first_and_only_master_moves() {
    let (world, tip) = world();

    let outcome = world.verifier().verify(&world.ctx("m-1"), &tip).unwrap();

    assert_eq!(outcome, TipOutcome::Verified);
    assert_eq!(run_order(&world), [vec!["vet:a"], vec!["unit:b"]]);
    assert_eq!(
        branches_pushed(&world),
        [("master".to_owned(), tip.clone())]
    );
}

#[test]
fn tip_and_idle_checks_share_programs_when_their_build_inputs_match() {
    use ignite_core::protocol::Class;
    use ignite_core::traits::{BuildResult, Builds};

    use crate::build::tests::programs_tests::{
        paired_program_trees, tool_contents_for_check, write_tool,
    };
    use crate::steps::{Kind, Steps, Work};

    let steps = Steps::new(Arc::new(ignite_core::time::SystemClock));
    let tip = steps.begin(
        Kind::Loop("tip".to_owned()),
        Work {
            class: Some(Class::Tip),
            ..Work::default()
        },
    );
    let idle = steps.begin(
        Kind::Loop("idle".to_owned()),
        Work {
            class: Some(Class::Idle),
            ..Work::default()
        },
    );

    for (sharing, paired_builds) in [(false, 2), (true, 1)] {
        let (f, first, first_path, second, second_path) = paired_program_trees(sharing);
        {
            let _tip = tip.enter();
            write_tool(&first_path, "first build");
            assert!(matches!(
                f.manager.ensure(&first, "programs", &[]),
                BuildResult::Built { .. }
            ));
            assert_eq!(tool_contents_for_check(&first_path), "first build");
        }
        {
            let _idle = idle.enter();
            write_tool(&second_path, "second build");
            let result = f.manager.ensure(&second, "programs", &[]);
            assert_eq!(matches!(result, BuildResult::Current), sharing);
            assert!(f.manager.current(&second, "programs", &[]));
            assert_eq!(
                tool_contents_for_check(&second_path),
                if sharing {
                    "first build"
                } else {
                    "second build"
                },
            );
            assert_eq!(f.launched_builds(), paired_builds);
        }
        {
            let _tip = tip.enter();
            f.edit_program_input();
            write_tool(&second_path, "edited build");
            assert!(matches!(
                f.manager.ensure(&second, "programs", &[]),
                BuildResult::Built { .. }
            ));
            assert_eq!(tool_contents_for_check(&second_path), "edited build");
            assert_eq!(f.launched_builds(), paired_builds + 1);
        }
    }
}

/// A timed train lists required and optional families separately in the same
/// leased tree. Stage each list before its first build so the test controls
/// their overlap without depending on which listing thread runs first.
#[test]
fn overlapping_train_listings_build_both_programs_once() {
    use ignite_core::protocol::Class;
    use ignite_core::traits::{BuildFor, BuildResult, Builds, Reserve};

    use crate::build::tests::programs_tests::{
        tool_contents_for_check, train_programs, write_tool,
    };
    use crate::steps::{Kind, Steps, Work};

    let steps = Steps::new(Arc::new(ignite_core::time::SystemClock));
    let tip = steps.begin(
        Kind::Loop("tip".to_owned()),
        Work {
            class: Some(Class::Tip),
            ..Work::default()
        },
    );
    let _tip = tip.enter();
    let request = |name: &str| BuildFor {
        class: Class::Tip,
        ticket: None,
        session: None,
        retry_failure: false,
        reserve: Some(Reserve::TipRound),
        sweep_cores: None,
        family: Some(name.to_owned()),
    };
    for (case, commands) in [
        ("overlap", 1),
        ("withdrawn", 2),
        ("edited", 2),
        ("recut", 2),
    ] {
        let (f, tree, path) = train_programs(case);
        let stage = |name: &str| {
            f.manager
                .stage_pending(&tree, &[(name.to_owned(), Vec::new(), request(name))])
        };
        let _required = stage("other");
        let mut optional = Some(stage("programs"));
        if case == "withdrawn" {
            drop(optional.take());
        }
        if case == "edited" {
            f.edit_program_input();
        }
        let build = |name: &str| f.manager.ensure_for(&tree, name, &[], &request(name));
        assert!(matches!(build("other"), BuildResult::Built { .. }));
        if case == "recut" {
            assert!(f.manager.current(&tree, "programs", &[]));
            f.edit_program_input();
        }
        let ready = f.manager.current(&tree, "programs", &[]);
        write_tool(&path, "later");
        let result = build("programs");
        assert_eq!(f.launched_builds(), commands, "{case}");
        assert_eq!(ready, commands == 1, "{case}");
        assert_eq!(matches!(result, BuildResult::Current), ready, "{case}");
        assert_eq!(
            tool_contents_for_check(&path),
            if commands == 1 { "tool" } else { "later" }
        );
        drop(optional);
    }
}

/// Passing build checks say the tip compiles, and a failing test does not take that back: the
/// verifier remembers the tip as built, which its next poll tells the hub.
#[test]
fn a_passing_build_is_remembered_although_another_check_fails() {
    let (world, tip) = world();
    world.work.set_outcome(&tip, &name("unit:b"), Outcome::Fail);
    let mut verifier = world.verifier();

    let outcome = verifier.verify(&world.ctx("m-1"), &tip).unwrap();

    assert_eq!(
        outcome,
        TipOutcome::Failed {
            promoted: None,
            checks: vec![name("unit:b")]
        }
    );
    assert_eq!(verifier.built, Some(tip));
    assert!(branches_pushed(&world).is_empty());
    assert_eq!(world.master(), commit("aaaa000"));
}

/// A tip that does not compile moves no ref, is blamed, and runs nothing past its build checks.
#[test]
fn a_failing_build_check_ends_the_round_and_pushes_no_ref() {
    let (world, tip) = world();
    world.work.add_landing("tk.40", &["bbbb000"], &["src/a"]);
    world.work.set_outcome(&tip, &name("vet:a"), Outcome::Fail);

    let outcome = world.verifier().verify(&world.ctx("m-1"), &tip).unwrap();

    assert_eq!(
        outcome,
        TipOutcome::Failed {
            promoted: None,
            checks: vec![name("vet:a")]
        }
    );
    assert_eq!(run_order(&world), [vec!["vet:a"]]);
    assert!(branches_pushed(&world).is_empty());
    assert_eq!(world.hub.regressions().len(), 1);
}

#[test]
fn an_incomplete_build_check_pushes_no_ref() {
    let (world, tip) = world();
    world
        .work
        .set_outcome(&tip, &name("vet:a"), Outcome::Incomplete);

    let outcome = world.verifier().verify(&world.ctx("m-1"), &tip).unwrap();

    assert_eq!(
        outcome,
        TipOutcome::Waiting {
            checks: vec![name("vet:a")],
            unrunnable: Vec::new(),
        }
    );
    assert!(branches_pushed(&world).is_empty());
}

/// A landing that arrives during the round leaves the built tip at the one the round checked, and
/// a newer tip that does not compile does not move it.
#[test]
fn a_newer_tip_that_does_not_compile_keeps_the_last_built_tip() {
    let (world, tip) = world();
    let newer = commit("cccc000");
    let git = world.git.clone();
    let landed = newer.clone();
    world.work.before_batches.lock().unwrap().insert(
        "unit".to_owned(),
        Arc::new(move || git.set_tip("staging", landed.clone())),
    );
    let ctx = world.ctx("m-1");
    let mut verifier = world.verifier();

    assert_eq!(verifier.verify(&ctx, &tip).unwrap(), TipOutcome::Verified);
    assert_eq!(verifier.built, Some(tip.clone()));

    world.work.before_batches.lock().unwrap().clear();
    world
        .work
        .set_checks(&newer, vec![vet("a", 'c'), check("b", 'b')]);
    world.work.add_landing("tk.41", &["cccc000"], &["src/a"]);
    world
        .work
        .set_outcome(&newer, &name("vet:a"), Outcome::Fail);
    let outcome = verifier.verify(&ctx, &newer).unwrap();

    assert_eq!(
        outcome,
        TipOutcome::Failed {
            promoted: None,
            checks: vec![name("vet:a")]
        }
    );
    assert_eq!(verifier.built, Some(tip.clone()));
    assert_eq!(world.master(), tip);
}

fn hold_ordinary_listing(work: &FakeWork) -> (mpsc::Receiver<ListingPhase>, mpsc::Sender<()>) {
    let (started, phases) = mpsc::channel();
    let (release, resume) = mpsc::channel();
    let resume = Mutex::new(resume);
    *work.before_listing.lock().unwrap() = Some(Arc::new(move |phase| {
        started.send(phase).unwrap();
        if matches!(phase, ListingPhase::All | ListingPhase::Other) {
            resume.lock().unwrap().recv().unwrap();
        }
    }));
    (phases, release)
}

fn wait_for_ordinary_listing(phases: &mpsc::Receiver<ListingPhase>) {
    for expected in [
        ListingPhase::Build,
        ListingPhase::PeerBuild,
        ListingPhase::Other,
    ] {
        assert_eq!(
            phases.recv_timeout(Duration::from_secs(10)).unwrap(),
            expected
        );
    }
}

/// Both verifiers share the result cache. Once both native builds pass, the second verifier
/// sees the build pass while the first is still listing ordinary checks. Master still needs
/// the ordinary listing and its results from both platforms.
#[test]
#[allow(clippy::too_many_lines)]
fn native_builds_pass_while_another_listing_is_held() {
    let (world, tip) = world();
    let (server, _, mac) = running_hub(&world, "builds-before-listing");
    let windows = connect_machine(world.ctx("m-2"), &server, "windows", Os::Windows);
    select(&mac, &tip);
    let windows_work = Arc::new(FakeWork::default());
    let previous = world.master();
    let for_platform = |mut check: TipCheck, os| {
        check.key.platform = Some(os);
        check
    };
    let mac_build = for_platform(vet("a", 'a'), Os::Macos);
    let windows_build = for_platform(vet("a", 'b'), Os::Windows);
    let mac_test = for_platform(check("b", 'c'), Os::Macos);
    let windows_test = for_platform(check("b", 'd'), Os::Windows);
    let checks = |os| {
        [
            mac_build.clone(),
            windows_build.clone(),
            mac_test.clone(),
            windows_test.clone(),
        ]
        .into_iter()
        .map(|mut check| {
            check.runnable = check.key.platform == Some(os);
            check
        })
        .collect()
    };
    world.work.set_checks(&tip, checks(Os::Macos));
    windows_work.set_checks(&tip, checks(Os::Windows));
    let outdated = for_platform(vet("a", 'e'), Os::Windows);
    windows
        .hub
        .store(&[NewResult {
            key: outdated.key,
            outcome: Outcome::Pass,
            machine: windows.machine.clone(),
            record: RecordId(1),
            output: None,
            tail: None,
            cost: ignite_core::protocol::hub::ResultCost::default(),
            areas: Vec::new(),
            stage: None,
        }])
        .unwrap();

    std::thread::scope(|scope| {
        let (mac_phases, release_mac) = hold_ordinary_listing(&world.work);
        let mac_round = scope.spawn(|| world.verifier().verify(&mac, &tip).unwrap());
        wait_for_ordinary_listing(&mac_phases);
        assert_eq!(run_order(&world), [vec!["vet:a"]]);
        assert!(
            branches_pushed(&world).is_empty(),
            "the Windows build has no exact pass"
        );

        let (windows_phases, release_windows) = hold_ordinary_listing(&windows_work);
        let windows_round = scope.spawn(|| {
            TipVerifier::new(windows_work.clone(), "test")
                .verify(&windows, &tip)
                .unwrap()
        });
        wait_for_ordinary_listing(&windows_phases);
        assert_eq!(world.master(), previous);
        assert_eq!(windows_work.runs()[0].2, [name("vet:a")]);

        release_mac.send(()).unwrap();
        assert_eq!(
            mac_round.join().unwrap(),
            TipOutcome::Waiting {
                checks: vec![name("unit:b")],
                unrunnable: Vec::new()
            }
        );
        assert_eq!(world.master(), previous);

        release_windows.send(()).unwrap();
        assert_eq!(windows_round.join().unwrap(), TipOutcome::Verified);
        assert_eq!(world.master(), tip);
        assert!(mac_phases.try_recv().is_err());
        assert!(windows_phases.try_recv().is_err());
    });

    let keys = [
        mac_build.key,
        windows_build.key,
        mac_test.key,
        windows_test.key,
    ];
    assert!(
        mac.hub
            .lookup(&keys)
            .unwrap()
            .iter()
            .all(|hit| { hit.as_ref().is_some_and(|hit| hit.outcome == Outcome::Pass) })
    );
    assert_eq!(run_order(&world), [vec!["vet:a"], vec!["unit:b"]]);
    assert_eq!(windows_work.runs().len(), 2);
    server.stop();
}

#[test]
fn master_still_honors_coverage_between_build_and_other_families() {
    let (world, tip) = world();
    let (server, database, ctx) = running_hub(&world, "builds-covered");
    select(&ctx, &tip);
    world
        .work
        .set_checks(&tip, vec![vet("a", 'a'), check("a", 'b')]);
    world.work.set_outcome(&tip, &name("vet:a"), Outcome::Fail);
    world
        .work
        .covered_by
        .lock()
        .unwrap()
        .insert("vet".to_owned(), "unit".to_owned());

    assert_eq!(
        world.verifier().verify(&ctx, &tip).unwrap(),
        TipOutcome::Verified
    );
    assert_eq!(branches_pushed(&world), [("master".to_owned(), tip)]);
    assert_eq!(run_order(&world), [vec!["vet:a"], vec!["unit:a"]]);
    assert!(ctx.hub.open_regressions().unwrap().is_empty());
    server.stop();
    let db = ignite_store::hub::open(&database).unwrap();
    assert_eq!(
        ignite_store::hub::tips::latest_failure(&db, Timestamp::EPOCH).unwrap(),
        None
    );
}

#[test]
fn a_build_run_must_pass_for_the_inputs_the_round_listed() {
    let build = vet("a", 'a');
    let mut pass = verdict(&build, Outcome::Pass, None);
    pass.input_hash = Some(vet("a", 'b').key.hash);
    let mut outcomes = HashMap::new();

    settle_runs(&[build], vec![pass], &mut outcomes, &mut HashSet::new());

    assert!(outcomes.is_empty());
}

fn family_check(family: &str, text: &str, hash: char) -> TipCheck {
    let mut c = check(text, hash);
    c.check = name(&format!("{family}:{text}"));
    c.key.check = c.check.clone();
    c.family = family.to_owned();
    c
}

fn timed_train(minutes: u32) -> super::trains::Fleet {
    use super::trains::CUT;
    use super::trains::selection::{fleet as selecting, scored};
    use crate::checks::Scoring;
    use ignite_core::tipround::shared::Policy;
    use ignite_store::hub::candidate_round;

    let (mut fleet, _) = selecting(minutes);
    fleet.linux.config.train.deadline_minutes = 30;
    fleet.linux.config.rules.protected = vec!["prot:named".into(), "bare".into()];
    let mut policy = Policy::from_config(&fleet.linux.config);
    policy.train_platforms = [Os::Linux].into();
    candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();

    let build = vet("a", 'a');
    let prot = family_check("prot", "named", 'b');
    let bare = family_check("bare", "x", 'c');
    let edit = family_check("edit", "one", 'd');
    let slow = family_check("slow", "heavy", 'e');

    let mut edited_record = scored(&edit, 0.0, 200.0);
    edited_record.edited = true;
    *fleet.world.work.scoring.lock().unwrap() = Some(Scoring {
        areas: vec!["src".to_owned()],
        checks: vec![
            scored(&build, 0.0, 1.0),
            scored(&prot, 0.0, 1.0),
            scored(&bare, 5.0, 1.0),
            edited_record,
            scored(&slow, 5.0, 1.0),
        ],
    });
    let cut = commit(CUT);
    fleet
        .world
        .work
        .set_checks(&cut, vec![build, prot, bare, edit, slow]);

    let _ = fleet.local().next_candidate(&fleet.linux).unwrap();
    // Leave one second to cross the deadline without expiring the verifier lease.
    fleet.world.clock.advance(30.0 * 60.0 - 1.0);
    fleet.world.work.listed_families.lock().unwrap().clear();
    fleet
}

/// The families of each listing that found any, in order.
fn listed(fleet: &super::trains::Fleet) -> Vec<BTreeSet<String>> {
    let mut listed = fleet.world.work.listed_families.lock().unwrap().clone();
    listed.retain(|families| !families.is_empty());
    listed
}

fn cross_during_listing(fleet: &super::trains::Fleet) {
    let clock = fleet.world.clock.clone();
    *fleet.world.work.before_listing.lock().unwrap() = Some(Arc::new(move |phase| {
        if phase == ListingPhase::Other {
            clock.advance(1.0);
        }
    }));
}

fn verify_timed(fleet: &super::trains::Fleet) -> ignite_core::tipround::shared::train::Evidence {
    use ignite_core::protocol::client::Exit;
    use ignite_store::hub::train as journal;

    assert_eq!(super::trains::selection::verify(fleet), Exit::Success);
    let pin = fleet.active().pin;
    journal::evidence(&fleet.db.lock().unwrap(), &pin)
        .unwrap()
        .pop()
        .unwrap()
}

/// A bare family in the protection policy doesn't force its checks. Only
/// builds, named protection and edits in this train survive the deadline.
#[test]
fn crossing_the_deadline_during_required_discovery_matches_a_late_start() {
    use ignite_core::tipround::shared::train::Phase;

    let late = timed_train(60);
    late.world.clock.advance(2.0);
    let expected = verify_timed(&late);
    let crossing = timed_train(60);
    cross_during_listing(&crossing);
    let actual = verify_timed(&crossing);
    assert_eq!(actual, expected);
    for fleet in [&late, &crossing] {
        assert_eq!(fleet.active().phase, Phase::Promoting);
        assert_eq!(
            listed(fleet),
            [
                BTreeSet::from(["vet".into()]),
                BTreeSet::from(["prot".into(), "edit".into()])
            ]
        );
    }
    assert_eq!(actual.passed.len(), 3);
}

#[test]
fn discovery_rechecks_which_families_contain_edits_at_the_deadline() {
    let fleet = timed_train(60);
    let clock = fleet.world.clock.clone();
    let work = Arc::downgrade(&fleet.world.work);
    *fleet.world.work.before_listing.lock().unwrap() = Some(Arc::new(move |phase| {
        if phase == ListingPhase::Other {
            let work = work.upgrade().unwrap();
            let mut scoring = work.scoring.lock().unwrap();
            let records = &mut scoring.as_mut().unwrap().checks;
            records
                .iter_mut()
                .find(|r| r.check == name("slow:heavy"))
                .unwrap()
                .edited = true;
            clock.advance(1.0);
        }
    }));
    let evidence = verify_timed(&fleet);
    assert!(
        evidence
            .passed
            .iter()
            .any(|key| key.check == name("slow:heavy"))
    );
    let listed = listed(&fleet);
    assert_eq!(listed.len(), 3);
    assert_eq!(listed[2], ["slow".to_owned()].into());
}

#[test]
fn optional_families_still_list_before_the_deadline_and_without_a_budget() {
    for minutes in [60, 0] {
        let fleet = timed_train(minutes);
        if minutes == 0 {
            cross_during_listing(&fleet);
        }
        let evidence = verify_timed(&fleet);
        let listed = listed(&fleet);
        let all = listed
            .iter()
            .flatten()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        assert_eq!(all, ["vet", "prot", "edit", "bare", "slow"].into());
        assert_eq!(evidence.passed.len(), 5);
    }
}

#[test]
fn a_missing_protected_listing_still_blocks_promotion_at_the_deadline() {
    use ignite_core::tipround::shared::train::Phase;

    let fleet = timed_train(60);
    cross_during_listing(&fleet);
    fleet.world.work.unlisted.lock().unwrap().insert(
        fleet.active().pin.head,
        vec![Unlisted {
            name: name("prot:listing"),
            family: "prot".into(),
            platforms: vec![Os::Linux],
            reportable: true,
            message: "unavailable".into(),
        }],
    );
    assert!(!verify_timed(&fleet).listing_complete);
    assert_ne!(fleet.active().phase, Phase::Promoting);
}

/// Before the deadline, all families still list so value-based selection can pick from them.
/// Once the deadline passes, families with existing passes or failures still list while
/// unanswered value-selected families are skipped.
#[test]
fn deadline_train_mode_lists_failing_and_settled_families_only() {
    use super::trains::CUT;
    use super::trains::selection::{fleet as selecting, scored, verify};
    use crate::checks::Scoring;
    use ignite_core::protocol::client::Exit;
    use ignite_core::tipround::shared::Policy;
    use ignite_store::hub::candidate_round;

    let (mut fleet, _) = selecting(60);
    fleet.linux.config.train.deadline_minutes = 30;
    let mut policy = Policy::from_config(&fleet.linux.config);
    policy.train_platforms = [Os::Linux].into();
    candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();

    let build = vet("a", 'a');
    let passed = family_check("unit", "ok", 'b');
    let failing = family_check("fail", "bad", 'c');
    let slow = family_check("slow", "heavy", 'd');

    *fleet.world.work.scoring.lock().unwrap() = Some(Scoring {
        areas: vec!["src".to_owned()],
        checks: vec![
            scored(&build, 0.0, 1.0),
            scored(&passed, 5.0, 1.0),
            scored(&failing, 5.0, 1.0),
            scored(&slow, 5.0, 1.0),
        ],
    });
    let cut = commit(CUT);
    fleet.world.work.set_checks(
        &cut,
        vec![build.clone(), passed.clone(), failing.clone(), slow.clone()],
    );
    fleet
        .world
        .work
        .set_outcome(&cut, &failing.check, Outcome::Fail);
    fleet
        .world
        .work
        .set_outcome(&cut, &slow.check, Outcome::Incomplete);

    // Round 1 (before deadline): every family lists.
    assert_eq!(verify(&fleet), Exit::Success);
    assert_eq!(
        listed(&fleet),
        [
            BTreeSet::from(["vet".into()]),
            BTreeSet::from(["unit".into(), "fail".into(), "slow".into()])
        ]
    );

    // Round 2 (past deadline): `vet` (build), `unit` (passed), and `fail` (failed) list;
    // `slow` (unanswered, not forced) is skipped.
    fleet.world.clock.advance(31.0 * 60.0);
    fleet.world.work.listed_families.lock().unwrap().clear();
    assert_eq!(verify(&fleet), Exit::Success);
    assert_eq!(
        listed(&fleet),
        [
            BTreeSet::from(["vet".into()]),
            BTreeSet::from(["unit".into(), "fail".into()])
        ]
    );
}

/// A train round runs its build checks while the other families are still being listed, and
/// lists the optional families beside the ones it must list. Release train 32 ran its first
/// check 45 minutes after its cut, because its round listed every family first. Neither of
/// the listings here ends before both have begun and the build check has started, so a round
/// that did one after another would fail at the time limit.
#[test]
fn a_train_runs_its_build_checks_while_slower_families_are_being_listed() {
    let mut fleet = timed_train(60);
    // Two hours are left before the deadline, more than the round's 60 minutes of checks.
    fleet.linux.config.train.deadline_minutes = 150;
    let seen = Arc::new((Mutex::new((0, false)), Condvar::new()));
    let listing = seen.clone();
    *fleet.world.work.before_listing.lock().unwrap() = Some(Arc::new(move |phase| {
        if phase != ListingPhase::Other {
            return;
        }
        let (state, changed) = &*listing;
        let mut state = state.lock().unwrap();
        state.0 += 1;
        changed.notify_all();
        let (_state, waited) = changed
            .wait_timeout_while(state, Duration::from_secs(10), |(listings, built)| {
                *listings < 2 || !*built
            })
            .unwrap();
        assert!(!waited.timed_out(), "the round did one thing at a time");
    }));
    fleet.world.work.on_run.lock().unwrap().insert(
        commit(super::trains::CUT),
        Arc::new(move || {
            seen.0.lock().unwrap().1 = true;
            seen.1.notify_all();
        }),
    );

    let evidence = verify_timed(&fleet);

    assert_eq!(evidence.passed.len(), 5);
    let runs = fleet.world.work.runs();
    let builds = runs.iter().filter(|run| run.2.contains(&name("vet:a")));
    assert_eq!(builds.count(), 1, "the pass counts for the round");
}

/// A build check that fails while the round lists is run again after the listing, as any
/// stored failure is, before the round reports the build as broken.
#[test]
fn a_build_check_that_fails_during_the_listing_still_breaks_the_build() {
    let fleet = timed_train(60);
    let cut = commit(super::trains::CUT);
    fleet
        .world
        .work
        .set_outcome(&cut, &name("vet:a"), Outcome::Fail);
    let _ = super::trains::selection::verify(&fleet);
    let runs = fleet.world.work.runs();
    let reruns: Vec<bool> = runs
        .iter()
        .filter(|run| run.2.contains(&name("vet:a")))
        .map(|run| run.3)
        .collect();
    assert_eq!(reruns, [false, true]);
    assert_ne!(
        fleet.active().phase,
        ignite_core::tipround::shared::train::Phase::Promoting
    );
}
