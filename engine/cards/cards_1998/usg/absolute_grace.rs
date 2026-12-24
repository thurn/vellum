// Generated from the card store by `just card header`: notes go below the end marker.
//! Absolute Grace {1}{W}
//! Enchantment
//!
//! All creatures have protection from black.
// End of the generated card header.
// Provisional (unread 70ae96222252, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbsoluteGrace
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
