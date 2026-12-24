// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirk Outrider {3}{R}
//! Creature — Goblin, 2/2
//!
//! As long as you control a Beast, this creature gets +2/+2 and has trample.
// End of the generated card header.
// Provisional (unread 6d873e047dba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkirkOutrider
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Beast),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
