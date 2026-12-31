//! Results stored on a permanent that has several kinds of dice, and rolled again: those of one kind
//! are rolled at one time ([CR 706.8b]), and one number is one value whatever die shows it
//! ([CR 706.8a]).
//!
//! [CR 706.8a]: https://yawgatog.com/resources/magic-rules/#R7068a
//! [CR 706.8b]: https://yawgatog.com/resources/magic-rules/#R7068b

use vellum_card::prelude::*;

use super::{game, rolled, settle_triggers};
use crate::facade::card::ObjectAbility;
use crate::facade::{DecisionKind, Opt};

static MATCHING: Amount = Amount::LargestStoredResultGroup(Objects::This);

/// "{0}: Roll two d6 and store those results on this creature. {0}: Roll two d20 and store those
/// results on it. {0}: You may reroll any number of its stored results. It gets +X/+X, where X is
/// the greatest number of stored results on it of the same value."
/// "Whenever you roll one or more dice, you gain 1 life."
pub(super) static STORER: CardDef = card(
    "Test Dice Storer",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::store_roll_results(Objects::This, 2, 6)),
            Ability::activated(Cost::NONE).effect(&Effect::store_roll_results(
                Objects::This,
                2,
                20,
            )),
            Ability::activated(Cost::NONE).effect(&Effect::reroll_stored_results(Objects::This)),
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::plus_pt_by(&MATCHING, &MATCHING)],
            }),
            Ability::triggered(&Trigger::rolled_dice(Players::You)).effect(&gain_life(you(), 1)),
        ])],
);

#[test]
fn stored_dice_of_two_kinds_are_rerolled_in_a_roll_for_each_kind() {
    let (mut game, storer) = game(STORER.name, &[5, 3, 18, 5, 2, 6, 6]);
    let before = super::life(&game);
    for ability in [0, 1] {
        game.pick(Opt::Activate {
            slot: storer,
            ability: ObjectAbility::own(ability),
        });
        game.pass_both();
        settle_triggers(&mut game);
    }
    assert_eq!(super::life(&game) - before, 2);
    assert_eq!(
        game.s.stored_dice(storer),
        [(6, 5), (6, 3), (20, 18), (20, 5)]
    );
    // The 5 of a d6 and the 5 of a d20 are one value.
    assert_eq!(game.s.largest_stored_group(storer), 2);
    assert_eq!(game.s.derived(storer).power, 3);
    rolled(&mut game);

    game.pick(Opt::Activate {
        slot: storer,
        ability: ObjectAbility::own(2),
    });
    game.pass_both();
    assert_eq!(game.current().prompt.purpose, Purpose::RerollStoredDice);
    // The d6 that shows 3 and both d20, each named by its place.
    for (place, left) in [(1, 5), (2, 3), (3, 2)] {
        assert_eq!(game.current().kind, DecisionKind::Mode);
        assert_eq!(game.current().len(), left);
        game.pick(Opt::Number(place));
    }
    settle_triggers(&mut game);
    assert_eq!(rolled(&mut game), [(6, 2), (20, 6), (20, 6)]);
    assert_eq!(
        game.s.stored_dice(storer),
        [(6, 5), (6, 2), (20, 6), (20, 6)]
    );
    // One roll of a d6 and one of two d20.
    assert_eq!(super::life(&game) - before, 4);
    assert_eq!(game.s.derived(storer).power, 3);
}
