// Generated from the card store by `just card header`: notes go below the end marker.
//! Armory Guard {3}{W}
//! Creature — Giant Soldier, 2/5
//!
//! This creature has vigilance as long as you control a Gate.
// End of the generated card header.
// Provisional (unread c4b2ce9050c8, rulings, ui): `just set debt` says what is left to settle.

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
