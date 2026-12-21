// Generated from the card store by `just card header`: notes go below the end marker.
//! Absolute Law {1}{W}
//! Enchantment
//!
//! All creatures have protection from red.
// End of the generated card header.
// Phase draft 8d5b62667ef4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbsoluteLaw
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
