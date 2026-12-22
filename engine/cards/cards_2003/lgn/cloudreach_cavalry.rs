// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudreach Cavalry {1}{W}
//! Creature — Human Soldier, 1/1
//!
//! As long as you control a Bird, this creature gets +2/+2 and has flying.
// End of the generated card header.
// Phase draft a73946a57a5c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
