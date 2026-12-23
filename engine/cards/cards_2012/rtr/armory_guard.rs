// Generated from the card store by `just card header`: notes go below the end marker.
//! Armory Guard {3}{W}
//! Creature — Giant Soldier, 2/5
//!
//! This creature has vigilance as long as you control a Gate.
// End of the generated card header.
// Phase draft c4b2ce9050c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmoryGuard
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Gate),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
