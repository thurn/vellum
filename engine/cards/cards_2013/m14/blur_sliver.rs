// Generated from the card store by `just card header`: notes go below the end marker.
//! Blur Sliver {2}{R}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control have haste. (They can attack and {T} as soon as they come under
//! your control.)
// End of the generated card header.
// Provisional (unread abb25d2aaf7d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlurSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
