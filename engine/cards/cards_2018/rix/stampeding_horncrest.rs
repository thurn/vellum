// Generated from the card store by `just card header`: notes go below the end marker.
//! Stampeding Horncrest {4}{R}
//! Creature — Dinosaur, 4/4
//!
//! This creature has haste as long as you control another Dinosaur.
// End of the generated card header.
// Phase draft 82cfceb8388d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StampedingHorncrest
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
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
