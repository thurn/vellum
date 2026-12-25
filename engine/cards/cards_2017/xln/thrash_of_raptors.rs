// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrash of Raptors {3}{R}
//! Creature — Dinosaur, 3/3
//!
//! As long as you control another Dinosaur, this creature gets +2/+0 and has trample.
// End of the generated card header.
// Provisional (unread eb1fcdf67622, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrashOfRaptors
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Dinosaur),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
