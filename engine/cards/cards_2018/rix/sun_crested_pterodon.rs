// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun-Crested Pterodon {4}{W}
//! Creature — Dinosaur, 2/5
//!
//! Flying
//! This creature has vigilance as long as you control another Dinosaur.
// End of the generated card header.
// Phase draft 276a4720a418: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunCrestedPterodon
    .keywords(Keywords::FLYING)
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
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
