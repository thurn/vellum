// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrosive Mentor {2}{B}
//! Creature — Elemental Rogue, 1/3
//!
//! Black creatures you control have wither. (They deal damage to creatures in the form of -1/-1
//! counters.)
// End of the generated card header.
// Provisional (unread ee7b6ba93c5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorrosiveMentor
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::BLACK),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::WITHER)],
    })])
    .card();
