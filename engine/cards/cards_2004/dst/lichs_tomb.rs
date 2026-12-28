// Generated from the card store by `just card header`: notes go below the end marker.
//! Lich's Tomb {4}
//! Artifact
//!
//! You don't lose the game for having 0 or less life.
//! Whenever you lose life, sacrifice a permanent for each 1 life you lost. (Damage causes loss of
//! life.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LichsTomb
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::DONT_LOSE_AT_ZERO_LIFE),
            when: When::AsUsual,
        }),
        Ability::triggered(&const { Trigger::loses_life(Players::You) }).effect(
            &Effect::SacrificeChosen {
                player: you(),
                filter: Filter::Any,
                count: Amount::Carried,
                distinct_types: Types::NONE,
                other: false,
            },
        ),
    ])
    .card();
