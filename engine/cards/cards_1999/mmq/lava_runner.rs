// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Runner {1}{R}{R}
//! Creature — Lizard, 2/2
//!
//! Haste
//! Whenever this creature becomes the target of a spell or ability, that spell or ability's
//! controller sacrifices a land of their choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;


pub static CARD: CardDef = Printed::LavaRunner
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(
            &sacrifice_chosen(
                controller_of(Objects::TriggeredOn),
                Filter::Types(Types::LAND),
                1,
            ),
        ),
    ])
    .card();
