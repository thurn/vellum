// Generated from the card store by `just card header`: notes go below the end marker.
//! Forsaken Wastes {2}{B}
//! World Enchantment
//!
//! Players can't gain life.
//! At the beginning of each player's upkeep, that player loses 1 life.
//! Whenever this enchantment becomes the target of a spell, that spell's controller loses 5 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForsakenWastes
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&lose_life(that_player(), 1)),
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL)
            .effect(&lose_life(Players::ControllerOf(that_card()), 5)),
    ])
    .card();
