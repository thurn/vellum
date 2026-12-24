// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun-Crested Pterodon {4}{W}
//! Creature — Dinosaur, 2/5
//!
//! Flying
//! This creature has vigilance as long as you control another Dinosaur.
// End of the generated card header.
// Provisional (unread 276a4720a418, rulings, ui): `just set debt` says what is left to settle.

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
