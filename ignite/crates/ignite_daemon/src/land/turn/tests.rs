//! How a landing decides whether its next pass is a turn.

use super::*;

fn after(seconds: f64, same: bool) -> Turns {
    Turns {
        measured: Some(Measured { seconds, same }),
        ..Turns::default()
    }
}

#[test]
fn an_exact_tip_landing_takes_no_turn_after_a_pass_of_over_four_minutes() {
    assert_eq!(Turns::default().limit(), Limit::Turn);
    assert_eq!(after(240.0, true).limit(), Limit::Turn);
    assert_eq!(after(241.0, true).limit(), Limit::TooLong(241.0));
    // The whole gate takes longer than the families that a turn judges.
    assert_eq!(after(2000.0, false).limit(), Limit::Turn);
}

#[test]
fn a_recheck_of_four_minutes_needs_one_lost_pass_and_a_longer_one_two() {
    let mut turns = Turns::default();
    assert_eq!(turns.lost_passes(), 2);
    turns.note_recheck(240.0);
    assert_eq!(turns.lost_passes(), 1);
    turns.note_recheck(241.0);
    assert_eq!(turns.lost_passes(), 2);
}

#[test]
fn a_recheck_needs_the_time_of_its_runs_on_staging_and_on_the_replay() {
    let mut turns = Turns::default();
    assert_eq!(turns.recheck_limit(), Limit::Turn);
    turns.note_recheck(140.0);
    turns.note_on_staging(100.0);
    turns.fails_on_staging.push(ResultKey {
        check: "unit:both".parse().unwrap(),
        hash: "0".repeat(64).parse().unwrap(),
        platform: None,
    });
    assert_eq!(turns.recheck_limit(), Limit::Turn);
    // A pass that is lost during the run on `staging` measures only that run.
    turns.note_on_staging(101.0);
    assert_eq!(turns.recheck_limit(), Limit::TooLong(241.0));
    // A check that no longer fails on `staging` runs only on the replay.
    turns.fails_on_staging.clear();
    assert_eq!(turns.recheck_limit(), Limit::Turn);
}

#[test]
fn a_landing_whose_turn_was_cut_off_takes_none_until_a_short_recheck_is_timed() {
    let mut turns = Turns::default();
    turns.note_recheck(60.0);
    assert!(turns.over_limit("recheck").contains("after 4 minutes"));
    assert_eq!(turns.recheck_limit(), Limit::CutOff);
    assert_eq!(turns.lost_passes(), 2);
    // This one repeats only what the turn did not finish.
    turns.note_recheck(5.0);
    assert_eq!(turns.recheck_limit(), Limit::CutOff);
    turns.note_recheck(500.0);
    assert_eq!(turns.recheck_limit(), Limit::TooLong(500.0));
    turns.note_recheck(240.0);
    assert_eq!(turns.recheck_limit(), Limit::Turn);
    assert_eq!(turns.lost_passes(), 1);
}

#[test]
fn an_exact_tip_landing_whose_turn_was_cut_off_takes_none_until_a_short_pass_is_timed() {
    let mut turns = after(200.0, true);
    turns.over_limit("checks");
    assert_eq!(turns.limit(), Limit::CutOff);
    // The whole gate says nothing about a turn's checks when it takes longer than a turn.
    turns.note_pass(900.0, false);
    assert_eq!(turns.limit(), Limit::CutOff);
    turns.note_pass(300.0, true);
    assert_eq!(turns.limit(), Limit::TooLong(300.0));
    turns.note_pass(240.0, true);
    assert_eq!(turns.limit(), Limit::Turn);
}

#[test]
fn a_second_recheck_ended_for_a_moved_tip_rules_a_turn_out_and_the_next_one_is_timed() {
    let commit = |digit: &str| digit.repeat(40).parse::<Commit>().unwrap();
    let (old, new) = (commit("a"), commit("b"));
    let mut turns = Turns::default();
    let stale = |ran_s| Stale {
        tip: new.clone(),
        conflicts: None,
        ran_s,
        only_listed: false,
        verdicts: Vec::new(),
        held: Default::default(),
    };
    assert_eq!(turns.heeds(), Heeds::Always);
    // What the first recheck had built is there for the next one, so its time rules nothing out.
    turns.went_stale("staging", &old, &stale(Some(300.0)));
    assert_eq!(turns.heeds(), Heeds::BeforeItBegins);
    assert_eq!(turns.recheck_limit(), Limit::Turn);
    assert_eq!(turns.lost_passes(), 2);
    turns.went_stale("staging", &old, &stale(Some(300.0)));
    assert_eq!(turns.recheck_limit(), Limit::TooLong(300.0));
    turns.note_recheck(200.0);
    assert_eq!(turns.heeds(), Heeds::Always);
    assert_eq!(turns.recheck_limit(), Limit::Turn);
    // A pass that gave up before it ran anything says nothing and is not a lost one.
    turns.since_turn = 2;
    turns.went_stale("staging", &old, &stale(None));
    assert_eq!((turns.since_turn, turns.recheck_s), (1, Some(200.0)));
    assert_eq!(turns.heeds(), Heeds::Always);
}

#[test]
fn a_recheck_ended_after_its_listing_is_a_lost_pass_without_a_measure_twice_in_a_row() {
    let commit = |digit: &str| digit.repeat(40).parse::<Commit>().unwrap();
    let (old, new) = (commit("a"), commit("b"));
    let mut turns = Turns {
        since_turn: 1,
        ..Turns::default()
    };
    let listed = Stale {
        tip: new,
        conflicts: None,
        ran_s: Some(60.0),
        only_listed: true,
        verdicts: Vec::new(),
        held: Default::default(),
    };
    for skipped in [true, false] {
        turns.went_stale("staging", &old, &listed);
        assert_eq!((turns.since_turn, turns.recheck_s), (1, None));
        assert_eq!(turns.heeds(), Heeds::Always);
        assert_eq!(turns.may_skip(), skipped);
    }
    turns.note_recheck(200.0);
    assert!(turns.may_skip());
}

/// An ended recheck ran for a few seconds of what may be minutes, so it is no estimate.
#[test]
fn a_landing_sends_no_estimate_until_a_recheck_has_run_to_its_end() {
    let commit = |digit: &str| digit.repeat(40).parse::<Commit>().unwrap();
    let mut turns = Turns::default();
    let ended = Stale {
        tip: commit("b"),
        conflicts: None,
        ran_s: Some(8.0),
        only_listed: false,
        verdicts: Vec::new(),
        held: Default::default(),
    };
    turns.went_stale("staging", &commit("a"), &ended);
    assert_eq!(turns.estimate(), None);
    turns.note_recheck(20.0);
    assert_eq!(turns.estimate(), Some(20.0));
}

/// A check that a later pass does not run again rules no turn out, but one that is still owed does.
#[test]
fn settled_checks_say_nothing_about_the_next_recheck() {
    let check = |name: &str| name.parse::<CheckName>().unwrap();
    let mut turns = Turns::default();
    // The time of a first recheck alone rules nothing out.
    turns.note_recheck(500.0);
    turns.note_recheck(500.0);
    turns.over_limit("recheck");
    turns.owes.took.insert(check("unit:left"), 500.0);
    turns.owes.took.insert(check("unit:owed"), 300.0);
    turns.settled(&mut vec![check("unit:left")], &[check("unit:left")], true);
    assert_eq!(turns.recheck_limit(), Limit::TooLong(300.0));
    turns.settled(&mut vec![check("unit:owed")], &[check("unit:owed")], true);
    assert_eq!(turns.recheck_limit(), Limit::Turn);
    assert_eq!(turns.lost_passes(), 1);
}

#[test]
fn only_checks_that_have_to_run_on_the_pushed_commit_are_ended_for_a_moved_tip() {
    let turns = Turns::default();
    let stops = (Heeds::Always, true, AtLimit::Stops);
    assert_eq!(turns.rules(true, false, false), stops);
    let goes_on = (Heeds::Nothing, false, AtLimit::FreesLease);
    assert_eq!(turns.rules(true, true, false), goes_on);
    assert_eq!(turns.rules(false, false, false).0, Heeds::Nothing);
    let finishes = (Heeds::BeforeItBegins, false, AtLimit::Stops);
    assert_eq!(turns.rules(true, false, true), finishes);
}

/// Excusing checks that took longer than a turn recomputes the remaining recheck time so the next
/// pass can take a turn without raising the 4-minute cap.
#[test]
fn excused_checks_say_nothing_about_the_next_recheck() {
    let check = |name: &str| name.parse::<CheckName>().unwrap();
    let mut turns = Turns::default();
    turns.note_recheck(500.0);
    turns.note_recheck(500.0);
    turns.over_limit("recheck");
    turns.owes.took.insert(check("unit:excused"), 500.0);
    turns.owes.took.insert(check("unit:owed"), 120.0);
    turns.forget_times([check("unit:excused")].iter());
    assert_eq!(turns.recheck_limit(), Limit::CutOff);
    assert_eq!(turns.recheck_s, Some(120.0));
    turns.forget_times([check("unit:owed")].iter());
    assert_eq!(turns.recheck_limit(), Limit::Turn);
    assert_eq!(turns.lost_passes(), 1);
}

/// The held checks run before the others, so a turn needs the time of both. What only one of them
/// takes decides once the other is answered.
#[test]
fn a_recheck_needs_the_time_of_its_held_checks_and_of_the_others_after_them() {
    let check = |name: &str| name.parse::<CheckName>().unwrap();
    let mut turns = Turns::default();
    turns.owes.held.insert(check("unit:held"), 200.0);
    turns.owes.took.insert(check("unit:a"), 60.0);
    turns.owes.took.insert(check("unit:b"), 50.0);
    turns.owes.took.insert(check("unit:known"), 1.0);

    turns.forget_times([&check("unit:known")].into_iter());
    assert_eq!(turns.recheck_limit(), Limit::TooLong(260.0));

    let cleared = [check("unit:a"), check("unit:b")];
    turns.settled(&mut cleared.to_vec(), &cleared, true);
    assert_eq!(turns.recheck_s, Some(200.0));
    assert_eq!(turns.recheck_limit(), Limit::Turn);
}
