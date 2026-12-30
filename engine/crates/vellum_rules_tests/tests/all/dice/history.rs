//! What asks about one die and about the dice of a turn: a result keeps its sign ([CR 706.2]), a
//! result is counted as it is after its modifiers ([`Tally::RolledValue`]), and "your fifth die each
//! turn" is one die, even within a roll of several ([`Trigger::rolled_nth_die`]).
//!
//! [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062

use vellum_card::prelude::*;

use super::{ADVANTAGE, AMOUNT, MINUS, game, life, roll, settle_triggers};

/// "Whenever you roll a result from -4 to -1, you gain 100 life plus the result."
pub(super) static BELOW_ZERO: CardDef = card(
    "Test Negative Watcher",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::triggered(&Trigger::rolled_in_range(Players::You, -4, -1)).effect(
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::Plus(100, &Amount::DieResult),
                },
            ),
        ])],
);

/// "{0}: You gain 100 life for each 6 you've rolled this turn."
pub(super) static SIXES: CardDef = card(
    "Test Six Counter",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(
                100,
                &Amount::Tally(Players::You, Tally::RolledValue(6), Span::ThisTurn),
            ),
        })])],
);

/// "Whenever you roll your fifth die each turn, you gain 100 life."
pub(super) static FIFTH: CardDef = card(
    "Test Fifth Die Watcher",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::triggered(&Trigger::rolled_nth_die(Players::You, 5))
                .effect(&gain_life(you(), 100)),
        ])],
);

/// "{0}: Roll four six-sided dice."
pub(super) static REPEAT: CardDef = card(
    "Test Four Dice Roller",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::roll_dice(
            &Amount::Fixed(4),
            6,
            &[],
        ))])],
);

/// CR 706.2: "the final number is the result of the die roll". A natural 1 less 5 is -4, which the
/// ability that triggers on it adds to 100. The roller's own row for 0 or less gains 1 life.
#[test]
fn a_result_below_zero_keeps_its_sign_in_the_trigger_it_makes() {
    for (natural, gained) in [(1, 96 + 1), (4, 99 + 1), (5, 1)] {
        let (mut game, roller) = game(MINUS.name, &[natural]);
        game.give(game.me, BELOW_ZERO.name, Zone::Battlefield);
        let before = life(&game);
        roll(&mut game, roller);
        settle_triggers(&mut game);
        assert_eq!(life(&game) - before, gained, "a natural {natural}");
    }
}

/// The life that the counter of 6s gives after `roller` rolls `rolls`, in hundreds.
fn sixes(roller: &str, rolls: &[u8], advantage: bool) -> i64 {
    let (mut game, roller) = game(roller, rolls);
    let counter = game.give(game.me, SIXES.name, Zone::Battlefield);
    if advantage {
        game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
    }
    roll(&mut game, roller);
    let before = life(&game);
    roll(&mut game, counter);
    (life(&game) - before) / 100
}

/// The result counts, not the face of the die, and a die ignored was never rolled (see CR 706.6).
#[test]
fn a_six_is_counted_after_its_modifiers() {
    // 6 on a d20 as it fell, and 11 less 5.
    assert_eq!(sixes(AMOUNT.name, &[6], false), 1);
    assert_eq!(sixes(MINUS.name, &[11], false), 1);
    // A natural 6 less 5 is 1.
    assert_eq!(sixes(MINUS.name, &[6], false), 0);
    assert_eq!(sixes(AMOUNT.name, &[6, 15], true), 0);
    // Each die of a roll counts.
    assert_eq!(sixes(REPEAT.name, &[6, 2, 6, 5], false), 2);
}

/// The fifth die is in the middle of the second roll of four, and the ninth is not the fifth again.
#[test]
fn the_nth_die_of_a_turn_is_one_die_of_a_roll() {
    let (mut game, roller) = game(REPEAT.name, &[1; 12]);
    game.give(game.me, FIFTH.name, Zone::Battlefield);
    let mut before = life(&game);
    for gained in [0, 100, 0] {
        roll(&mut game, roller);
        settle_triggers(&mut game);
        assert_eq!(life(&game) - before, gained);
        before = life(&game);
    }
}
