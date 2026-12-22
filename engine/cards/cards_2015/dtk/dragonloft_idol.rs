// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonloft Idol {4}
//! Artifact Creature — Gargoyle, 3/3
//!
//! As long as you control a Dragon, this creature gets +1/+1 and has flying and trample.
// End of the generated card header.
// Phase draft 2cc0bd624084: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonloftIdol
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Dragon),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::TRAMPLE)),
        ],
    })])
    .card();
