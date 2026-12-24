// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonloft Idol {4}
//! Artifact Creature — Gargoyle, 3/3
//!
//! As long as you control a Dragon, this creature gets +1/+1 and has flying and trample.
// End of the generated card header.
// Provisional (unread 2cc0bd624084, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonloftIdol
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
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::TRAMPLE)),
        ],
    })])
    .card();
