// Generated from the card store by `just card header`: notes go below the end marker.
//! Transcendence {3}{W}{W}{W}
//! Enchantment
//!
//! You don't lose the game for having 0 or less life.
//! When you have 20 or more life, you lose the game.
//! Whenever you lose life, you gain 2 life for each 1 life you lost. (Damage dealt to you causes
//! you to lose life.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Transcendence
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::DONT_LOSE_AT_ZERO_LIFE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtLeast,
            Amount::Fixed(20),
        )))
        .effect(&lose_game(you())),
        Ability::triggered(&const { Trigger::loses_life(Players::You) }).effect(
            &Effect::GainLife {
                player: you(),
                amount: Amount::Times(2, &Amount::Carried),
            },
        ),
    ])
    .card();
