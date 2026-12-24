// Generated from the card store by `just card header`: notes go below the end marker.
//! Galerider Sliver {U}
//! Creature — Sliver, 1/1
//!
//! Sliver creatures you control have flying.
// End of the generated card header.
// Provisional (unread 7cbd5445900f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaleriderSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
