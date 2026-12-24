// Generated from the card store by `just card header`: notes go below the end marker.
//! Kobold Drill Sergeant {1}{R}
//! Creature — Kobold Soldier, 1/2
//!
//! Other Kobold creatures you control get +0/+1 and have trample.
// End of the generated card header.
// Provisional (unread 2f32095779ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KoboldDrillSergeant
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Kobold),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(0, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
