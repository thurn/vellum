// Generated from the card store by `just card header`: notes go below the end marker.
//! Pheres-Band Warchief {3}{G}
//! Creature — Centaur Warrior, 3/3
//!
//! Vigilance, trample
//! Other Centaur creatures you control get +1/+1 and have vigilance and trample.
// End of the generated card header.
// Provisional (unread 9148815e0f5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PheresBandWarchief
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Centaur),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::TRAMPLE)),
        ],
    })])
    .card();
