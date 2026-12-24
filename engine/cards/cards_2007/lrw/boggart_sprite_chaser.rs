// Generated from the card store by `just card header`: notes go below the end marker.
//! Boggart Sprite-Chaser {1}{R}
//! Creature — Goblin Warrior, 1/2
//!
//! As long as you control a Faerie, this creature gets +1/+1 and has flying.
// End of the generated card header.
// Provisional (unread ac63084ec01a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoggartSpriteChaser
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Faerie),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::FLYING),
        ],
    })])
    .card();
