// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentinel Sliver {1}{W}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control have vigilance. (Attacking doesn't cause them to tap.)
// End of the generated card header.
// Provisional (unread 66178631c20f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SentinelSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
