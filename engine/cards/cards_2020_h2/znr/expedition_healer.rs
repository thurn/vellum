// Generated from the card store by `just card header`: notes go below the end marker.
//! Expedition Healer {1}{W}
//! Creature — Kor Cleric, 2/2
//!
//! Vigilance
//! This creature has lifelink as long as you control another Cleric.
// End of the generated card header.
// Provisional (unread 49265612cc20, rulings, ui): `just set debt` says what is left to settle.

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
