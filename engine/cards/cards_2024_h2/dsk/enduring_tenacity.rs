// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Tenacity {2}{B}{B}
//! Enchantment Creature — Snake Glimmer, 4/3
//!
//! Whenever you gain life, target opponent loses that much life.
//! When Enduring Tenacity dies, if it was a creature, return it to the battlefield under its
//! owner's control. It's an enchantment. (It's not a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnduringTenacity
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .target(&TargetSpec::opponent())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Carried,
            }),
        returns_as_an_enchantment(),
    ])
    .card();
