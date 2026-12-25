// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodcrusher of Khorne {3}{R}
//! Creature — Demon Knight, 3/3
//!
//! Trample
//! Devastating Charge — Other creatures you control have trample.
// End of the generated card header.
// Provisional (unread d3dbfffdb5e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodcrusherOfKhorne
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Devastating Charge")])
    .card();
