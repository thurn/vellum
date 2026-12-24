// Generated from the card store by `just card header`: notes go below the end marker.
//! Garrison Sergeant {3}{R}{W}
//! Creature — Lizard Soldier, 3/3
//!
//! This creature has double strike as long as you control a Gate.
// End of the generated card header.
// Provisional (unread 02677772b328, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GarrisonSergeant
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
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
