// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudreach Cavalry {1}{W}
//! Creature — Human Soldier, 1/1
//!
//! As long as you control a Bird, this creature gets +2/+2 and has flying.
// End of the generated card header.
// Provisional (unread a73946a57a5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudreachCavalry
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Bird),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::FLYING),
        ],
    })])
    .card();
