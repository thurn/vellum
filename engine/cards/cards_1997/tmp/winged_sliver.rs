// Generated from the card store by `just card header`: notes go below the end marker.
//! Winged Sliver {1}{U}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have flying.
// End of the generated card header.
// Provisional (unread 24ca5919d60c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingedSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
