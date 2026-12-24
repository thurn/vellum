// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaper Apprentice {1}{U}
//! Creature — Merfolk Wizard, 2/1
//!
//! This creature has flying as long as you control another Merfolk.
// End of the generated card header.
// Provisional (unread bd2d4574bee2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShaperApprentice
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
