//! Targets chosen for copies that a resolving spell casts, where an earlier copy targets one of
//! several identical tokens.

use vellum_cards::{CARDS, names, written_scenarios_for};
use vellum_scenario::paired_games;

/// A token taken off its stack for the first copy's target is an object only in the position the
/// second copy's target is asked in. With this seed the games reach that question.
#[test]
fn a_second_copys_targets_are_objects_of_the_asked_position() {
    let scenario = written_scenarios_for(names::MIZZIXS_MASTERY)
        .iter()
        .find(|scenario| scenario.name.contains("overloaded"))
        .expect("the overload scenario");
    let board = paired_games(&CARDS, scenario, 16_717_560_780_545_924_392);
    assert_eq!(board.failed, 0, "{:?}", board.why);
    assert!(!board.pairs.is_empty());
    for pair in &board.pairs {
        let what = pair.difference.as_ref().map(|d| &d.what);
        assert_eq!(what, None, "{} as three tokens", pair.permanent);
    }
}
