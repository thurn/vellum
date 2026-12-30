// Generated from the card store by `just card header`: notes go below the end marker.
//! Retromancer {2}{R}{R}
//! Creature — Lizard Shaman, 3/3
//!
//! Whenever this creature becomes the target of a spell or ability, this creature deals 3 damage to
//! that spell or ability's controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Retromancer
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(
            &Effect::DealDamage {
                to: Recipients::Players(controller_of(Objects::TriggeredOn)),
                amount: Amount::Fixed(3),
            },
        ),
    ])
    .card();
