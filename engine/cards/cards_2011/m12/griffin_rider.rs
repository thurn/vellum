// Generated from the card store by `just card header`: notes go below the end marker.
//! Griffin Rider {1}{W}
//! Creature — Human Knight, 1/1
//!
//! As long as you control a Griffin creature, this creature gets +3/+3 and has flying.
// End of the generated card header.
// Phase draft 2255512f5aca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GriffinRider
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Griffin),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(3, 3),
            Modification::AddKeywords(Keywords::FLYING),
        ],
    })])
    .card();
