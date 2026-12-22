// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Tomb Raider {R}
//! Creature — Goblin Pirate, 1/2
//!
//! As long as you control an artifact, this creature gets +1/+0 and has haste.
// End of the generated card header.
// Phase draft b9bf353dbaa1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinTombRaider
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::HASTE),
        ],
    })])
    .card();
