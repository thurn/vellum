// Generated from the card store by `just card header`: notes go below the end marker.
//! Triskaidekaphile {1}{U}
//! Creature — Human Wizard, 1/3
//!
//! You have no maximum hand size.
//! At the beginning of your upkeep, if you have exactly thirteen cards in your hand, you win the
//! game.
//! {3}{U}: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Triskaidekaphile
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(13),
            ))
            .effect(&win_game(you())),
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&draw(you(), 1)),
    ])
    .card();
