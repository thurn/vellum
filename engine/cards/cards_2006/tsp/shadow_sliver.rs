// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Sliver {2}{U}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have shadow. (They can block or be blocked by only creatures with shadow.)
// End of the generated card header.
// Phase draft f140920e741a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
