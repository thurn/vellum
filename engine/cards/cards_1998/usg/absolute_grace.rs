// Generated from the card store by `just card header`: notes go below the end marker.
//! Absolute Grace {1}{W}
//! Enchantment
//!
//! All creatures have protection from black.
// End of the generated card header.
// Phase draft 70ae96222252: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
