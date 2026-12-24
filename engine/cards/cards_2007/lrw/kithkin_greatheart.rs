// Generated from the card store by `just card header`: notes go below the end marker.
//! Kithkin Greatheart {1}{W}
//! Creature — Kithkin Soldier, 2/1
//!
//! As long as you control a Giant, this creature gets +1/+1 and has first strike.
// End of the generated card header.
// Provisional (unread b99ac94ffcd5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KithkinGreatheart
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Giant),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
    })])
    .card();
