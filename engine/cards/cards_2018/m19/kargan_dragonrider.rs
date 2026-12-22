// Generated from the card store by `just card header`: notes go below the end marker.
//! Kargan Dragonrider {1}{R}
//! Creature — Human Warrior, 2/2
//!
//! As long as you control a Dragon, this creature has flying.
// End of the generated card header.
// Phase draft 2d624970d4de: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarganDragonrider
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
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
