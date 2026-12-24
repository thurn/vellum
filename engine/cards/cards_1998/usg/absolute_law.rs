// Generated from the card store by `just card header`: notes go below the end marker.
//! Absolute Law {1}{W}
//! Enchantment
//!
//! All creatures have protection from red.
// End of the generated card header.
// Provisional (unread 8d5b62667ef4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbsoluteLaw
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
