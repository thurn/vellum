//! The results table of a group of dice ([`ChoiceEffect::ResultTable`](vellum_card::ChoiceEffect::ResultTable)),
//! read with what was added to the roll ([CR 706.2], [CR 706.3a]), and the trigger that reads the
//! whole result of a roll ([`TriggerEvent::DiceKept`]).
//!
//! [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062
//! [CR 706.3a]: https://yawgatog.com/resources/magic-rules/#R7063a

use vellum_card::prelude::*;

use super::groups::{EVERYONE, HIGHEST, NO_DICE, SUMMED};
use super::{ADVANTAGE, MINUS, TABLE, game, hand_size, life, roll, settle_triggers};

/// "You gain life equal to the result."
const GAIN_RESULT: Effect = Effect::GainLife {
    player: you(),
    amount: Amount::ThatMany,
};

const ROWS: &[DieResult] = &[
    row(1, 14, &[gain_life(you(), 1)]),
    row_up(15, &[GAIN_RESULT]),
];

macro_rules! table_roller {
    ($name:literal, $effect:expr) => {
        card(
            $name,
            &[Face::EMPTY
                .cost(ManaCost::NONE)
                .types(Types::CREATURE)
                .power_toughness(1, 1)
                .abilities(&[Ability::activated(Cost::NONE).effect(&$effect)])],
        )
    };
}

/// "{0}: Roll a d20 and add 5. 1—14 | You gain 1 life. 15+ | You gain life equal to the result."
pub(super) static ADDED: CardDef = table_roller!(
    "Test Added Roller",
    Effect::roll_d_plus(20, Amount::Fixed(5), &[Effect::result_table(ROWS)])
);

/// "{0}: Roll a d20 and add 5. Draw two cards. 1—14 | ...": something is done between the roll and
/// its table.
pub(super) static ROLLS_THEN_DRAWS: CardDef = table_roller!(
    "Test Drawing Roller",
    Effect::roll_d_plus(
        20,
        Amount::Fixed(5),
        &[draw(you(), 2), Effect::result_table(ROWS)]
    )
);

/// "{0}: Roll a d20 for each of no players and ignore all but the highest roll. 1+ | You gain 1
/// life."
pub(super) static EMPTY_POOL: CardDef = table_roller!(
    "Test Empty Table Roller",
    Effect::roll_highest(
        Amount::Fixed(0),
        20,
        &[Effect::result_table(&[row_up(1, &[gain_life(you(), 1)])])]
    )
);

/// "Whenever you roll one or more dice, you gain life equal to the result."
pub(super) static KEEPER: CardDef = card(
    "Test Result Keeper",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::triggered(&Trigger::dice_kept(Players::You)).effect(&Effect::GainLife {
                player: you(),
                amount: Amount::Carried,
            }),
        ])],
);

/// CR 706.2: the result is the natural result with what was added, so 9 on the die is 14 and 10 is
/// 15, and a result past the die's highest face is in the row with no upper end.
#[test]
fn a_table_reads_the_result_with_its_bonus() {
    for (roller_name, drawn) in [(ADDED.name, 0), (ROLLS_THEN_DRAWS.name, 2)] {
        for (natural, gained) in [(1, 1), (9, 1), (10, 15), (20, 25)] {
            let (mut game, roller) = game(roller_name, &[natural]);
            let (before, hand) = (life(&game), hand_size(&game));
            roll(&mut game, roller);
            assert_eq!(life(&game) - before, gained, "{roller_name} {natural}");
            assert_eq!(hand_size(&game) - hand, drawn, "{roller_name} {natural}");
        }
    }
}

#[test]
fn no_dice_are_in_no_row() {
    let (mut game, roller) = game(EMPTY_POOL.name, &[20]);
    let before = life(&game);
    roll(&mut game, roller);
    assert_eq!(life(&game), before);
}

/// One roll triggers once, with the total of the dice the player kept and what was added to it. A
/// die ignored is no part of it (see CR 706.6), nor is what another player rolled.
#[test]
fn a_trigger_reads_the_whole_result_of_one_roll() {
    for (roller_name, advantage, rolls, gained, kept) in [
        (TABLE.name, false, &[9][..], 1, 9),
        (TABLE.name, true, &[3, 12], 2, 12),
        (MINUS.name, false, &[14], 2, 9),
        (ADDED.name, false, &[20], 25, 25),
        (SUMMED.name, false, &[2, 5], 10, 10),
        (SUMMED.name, true, &[2, 5, 1], 10, 10),
        (HIGHEST.name, false, &[2, 5, 4], 8, 8),
        (EVERYONE.name, false, &[2, 6], 9, 5),
        (NO_DICE.name, false, &[], 0, 0),
    ] {
        let (mut game, roller) = game(roller_name, rolls);
        game.give(game.me, KEEPER.name, Zone::Battlefield);
        if advantage {
            game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
        }
        let before = life(&game);
        roll(&mut game, roller);
        assert_eq!(life(&game) - before, gained, "{roller_name} {rolls:?}");
        assert_eq!(game.s.stack().len(), usize::from(kept > 0), "{roller_name}");
        settle_triggers(&mut game);
        assert_eq!(
            life(&game) - before,
            gained + kept,
            "{roller_name} {rolls:?}"
        );
    }
}
