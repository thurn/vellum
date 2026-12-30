//! A results table covers each result of its die once, its rows in order
//! ([`Malformed::DieTable`]).

use crate::ability::Ability;
use crate::check::Malformed;
use crate::cost::Cost;
use crate::definition::{CardDef, Face, Shape};
use crate::effect::build::{draw, may, sequence, you};
use crate::effect::{Amount, ChoiceEffect, DieResult, Effect, Players, each_odd, row, row_up};

fn check(sides: u8, results: &[DieResult]) -> Result<(), Malformed> {
    let results: &'static [DieResult] = Box::leak(results.to_vec().into_boxed_slice());
    check_effect(Effect::roll_d(sides, results))
}

fn check_effect(effect: Effect) -> Result<(), Malformed> {
    let effect: &'static Effect = Box::leak(Box::new(effect));
    let abilities: &'static [Ability] =
        Box::leak(Box::new([Ability::activated(Cost::NONE).effect(effect)]));
    let face: &'static Face = Box::leak(Box::new(Face::EMPTY.abilities(abilities)));
    CardDef {
        name: "Test",
        shape: Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    }
    .check()
}

const DRAW: &[Effect] = &[draw(you(), 1)];

#[test]
fn a_table_covers_each_result_once() {
    assert_eq!(check(20, &[row(1, 9, DRAW), row(10, 20, DRAW)]), Ok(()));
    assert_eq!(check(20, &[row(1, 9, DRAW), row_up(10, DRAW)]), Ok(()));
    assert_eq!(check(20, &[row(1, 20, DRAW)]), Ok(()));
    // A roll whose result a later instruction reads has no table.
    assert_eq!(check(20, &[]), Ok(()));
}

#[test]
fn a_table_with_a_gap_an_overlap_or_a_result_off_the_die_is_refused() {
    for (sides, results) in [
        (20, &[row(1, 9, DRAW), row(11, 20, DRAW)][..]),
        (20, &[row(1, 10, DRAW), row(10, 20, DRAW)]),
        (20, &[row(2, 20, DRAW)]),
        (20, &[row(1, 9, DRAW)]),
        (20, &[row(1, 21, DRAW)]),
        (20, &[row(10, 20, DRAW), row(1, 9, DRAW)]),
        (20, &[row_up(1, DRAW), row(10, 20, DRAW)]),
        (20, &[row(1, 25, DRAW), row_up(26, DRAW)]),
        (0, &[]),
    ] {
        assert_eq!(
            check(sides, results),
            Err(Malformed::DieTable),
            "{results:?}"
        );
    }
}

/// "Roll again" repeats the roll whose row it is in, so it is refused anywhere else.
#[test]
fn roll_again_is_in_a_row_of_the_roll_it_repeats() {
    const AGAIN: &[Effect] = &[draw(you(), 1), may(you(), &Effect::RollAgain)];
    assert_eq!(check(20, &[row(1, 14, DRAW), row(15, 20, AGAIN)]), Ok(()));
    assert_eq!(check_effect(Effect::RollAgain), Err(Malformed::RollAgain));
    assert_eq!(check_effect(sequence(AGAIN)), Err(Malformed::RollAgain));
}

/// Several players each keep one die, and one player keeps several of a die the kernel counts.
#[test]
fn a_group_of_dice_that_cannot_be_kept_is_refused() {
    let group = |players, count, sides, highest_only| {
        check_effect(Effect::Choice(ChoiceEffect::RollGroup(
            crate::effect::GroupRoll {
                players,
                count: Amount::Fixed(count),
                sides,
                bonus: Amount::Fixed(0),
                highest_only,
                then: DRAW,
            },
        )))
    };
    for (players, count, sides, highest_only) in [
        (Players::EachPlayer, 1, 100, false),
        (Players::EachPlayer, 3, 20, true),
        (Players::You, 3, 20, false),
    ] {
        assert_eq!(group(players, count, sides, highest_only), Ok(()));
    }
    for (count, sides) in [(1, 0), (2, 100)] {
        let refused = group(Players::You, count, sides, false);
        assert_eq!(refused, Err(Malformed::DieTable), "{count} d{sides}");
    }
    let refused = group(Players::EachPlayer, 2, 6, false);
    assert!(matches!(refused, Err(Malformed::NotYet(_))), "{refused:?}");
    // "Roll again" is for a results table alone.
    let again = Effect::each_rolls_d(Players::EachPlayer, 20, &[Effect::RollAgain]);
    assert_eq!(check_effect(again), Err(Malformed::RollAgain));
}

/// [`Amount::DieResult`] reads the die an earlier instruction rolled, whether or not the roll
/// has a results table, and nothing before the roll.
#[test]
fn a_die_result_is_read_after_the_roll() {
    const GAIN: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::DieResult,
    };
    const PLAIN: Effect = sequence(&[Effect::roll_d(6, &[]), draw(you(), 1), GAIN]);
    const TABLE: Effect = sequence(&[Effect::roll_d(6, &[row_up(1, DRAW)]), GAIN]);
    const BEFORE: Effect = sequence(&[GAIN, Effect::roll_d(6, &[])]);
    assert_eq!(check_effect(PLAIN), Ok(()));
    assert_eq!(check_effect(TABLE), Ok(()));
    assert!(matches!(check_effect(BEFORE), Err(Malformed::NotYet(_))));
}

/// A group's table covers every total the group can come to, which a bonus or the sum of several
/// dice carries past the die, and has no "roll again".
#[test]
fn a_groups_table_covers_each_total() {
    const ROWS: &[DieResult] = &[row_up(1, DRAW)];
    const ALONE: Effect = sequence(&[Effect::roll_d(20, &[]), Effect::result_table(ROWS)]);
    const INSIDE: Effect = Effect::roll_d_plus(
        20,
        Amount::Fixed(3),
        &[may(you(), &Effect::result_table(ROWS))],
    );
    let table = |bonus, results: &[DieResult]| {
        let results: &'static [DieResult] = Box::leak(results.to_vec().into_boxed_slice());
        let then: &'static [Effect] = Box::leak(Box::new([Effect::result_table(results)]));
        check_effect(Effect::roll_d_plus(20, Amount::Fixed(bonus), then))
    };
    assert_eq!(table(0, &[row(1, 9, DRAW), row(10, 20, DRAW)]), Ok(()));
    assert_eq!(table(3, &[row(1, 14, DRAW), row_up(15, DRAW)]), Ok(()));
    for (bonus, results) in [
        (3, &[row(1, 14, DRAW), row(15, 20, DRAW)][..]),
        (0, &[row(1, 9, DRAW)]),
        (3, &[row(1, 9, DRAW), row_up(11, DRAW)]),
        (3, &[each_odd(DRAW)]),
        (3, &[]),
    ] {
        assert_eq!(
            table(bonus, results),
            Err(Malformed::DieTable),
            "{results:?}"
        );
    }
    let again = table(3, &[row_up(1, &[Effect::RollAgain])]);
    assert_eq!(again, Err(Malformed::RollAgain));
    // A table elsewhere would have no roll to read, or a total that is in none of its rows.
    assert_eq!(check_effect(ALONE), Err(Malformed::DieTable));
    assert_eq!(check_effect(INSIDE), Err(Malformed::DieTable));
}

/// "Choose one result" is about two dice that one player just rolled, and once.
#[test]
fn a_pair_is_assigned_only_after_two_dice() {
    static PAIR: Effect = Effect::assign_pair(&draw(you(), 1), &draw(you(), 2));
    static THEN: [Effect; 1] = [PAIR];
    static ROWS: [DieResult; 1] = [row(1, 20, &THEN)];
    static ROLLED_BETWEEN: [Effect; 2] = [Effect::roll_d(6, &[]), PAIR];
    let group = |players, count, bonus, highest_only| {
        check_effect(Effect::Choice(ChoiceEffect::RollGroup(
            crate::effect::GroupRoll {
                players,
                count: Amount::Fixed(count),
                sides: 12,
                bonus: Amount::Fixed(bonus),
                highest_only,
                then: &THEN,
            },
        )))
    };
    assert_eq!(group(Players::You, 2, 0, false), Ok(()));
    for refused in [
        group(Players::You, 3, 0, false),
        group(Players::You, 2, 1, false),
        group(Players::You, 2, 0, true),
        group(Players::EachPlayer, 1, 0, false),
        check_effect(PAIR),
        check_effect(Effect::roll_d(20, &ROWS)),
        // Another roll came between.
        check_effect(Effect::Choice(ChoiceEffect::RollGroup(
            crate::effect::GroupRoll {
                players: Players::You,
                count: Amount::Fixed(2),
                sides: 12,
                bonus: Amount::Fixed(0),
                highest_only: false,
                then: &ROLLED_BETWEEN,
            },
        ))),
    ] {
        assert!(matches!(refused, Err(Malformed::NotYet(_))), "{refused:?}");
    }
}
