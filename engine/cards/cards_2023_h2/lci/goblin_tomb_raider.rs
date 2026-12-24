// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Tomb Raider {R}
//! Creature — Goblin Pirate, 1/2
//!
//! As long as you control an artifact, this creature gets +1/+0 and has haste.
// End of the generated card header.
// Provisional (unread b9bf353dbaa1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinTombRaider
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::HASTE),
        ],
    })])
    .card();
