// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonescythe Sliver {3}{W}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control have double strike. (They deal both first-strike and regular combat
//! damage.)
// End of the generated card header.
// Phase draft 305c6b58e26c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BonescytheSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
