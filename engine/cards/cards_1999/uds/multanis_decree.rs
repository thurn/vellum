// Generated from the card store by `just card header`: notes go below the end marker.
//! Multani's Decree {3}{G}
//! Sorcery
//!
//! Destroy all enchantments. You gain 2 life for each enchantment destroyed this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MultanisDecree
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::ENCHANTMENT))),
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(2, &Amount::DestroyedThisWay),
        },
    ]))])
    .card();
