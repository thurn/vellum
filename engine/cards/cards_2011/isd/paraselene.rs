// Generated from the card store by `just card header`: notes go below the end marker.
//! Paraselene {2}{W}
//! Sorcery
//!
//! Destroy all enchantments. You gain 1 life for each enchantment destroyed this way.
// End of the generated card header.
// Provisional (unread b808a3ea4e60, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Paraselene
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::ENCHANTMENT))),
        Effect::GainLife {
            player: you(),
            amount: Amount::ThatMany,
        },
    ]))])
    .card();
