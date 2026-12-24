// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Sliver {2}{U}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have shadow. (They can block or be blocked by only creatures with shadow.)
// End of the generated card header.
// Provisional (unread f140920e741a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::SHADOW)],
    })])
    .card();
