// Generated from the card store by `just card header`: notes go below the end marker.
//! Reflex Sliver {3}{G}
//! Creature — Sliver, 2/2
//!
//! All Sliver creatures have haste.
// End of the generated card header.
// Provisional (unread 8d466636d836, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReflexSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
