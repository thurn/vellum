// Generated from the card store by `just card header`: notes go below the end marker.
//! Kobold Overlord {1}{R}
//! Creature — Kobold, 1/2
//!
//! First strike
//! Other Kobold creatures you control have first strike.
// End of the generated card header.
// Provisional (unread 8abfd93197f0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KoboldOverlord
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Kobold),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
