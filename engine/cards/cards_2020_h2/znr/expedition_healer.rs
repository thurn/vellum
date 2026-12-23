// Generated from the card store by `just card header`: notes go below the end marker.
//! Expedition Healer {1}{W}
//! Creature — Kor Cleric, 2/2
//!
//! Vigilance
//! This creature has lifelink as long as you control another Cleric.
// End of the generated card header.
// Phase draft 49265612cc20: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExpeditionHealer
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Cleric),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
    })])
    .card();
