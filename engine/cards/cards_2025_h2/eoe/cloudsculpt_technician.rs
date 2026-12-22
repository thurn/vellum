// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudsculpt Technician {2}{U}
//! Creature — Jellyfish Artificer, 1/4
//!
//! Flying
//! As long as you control an artifact, this creature gets +1/+0.
// End of the generated card header.
// Phase draft d50a10c7af6a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudsculptTechnician
    .keywords(Keywords::FLYING)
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
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
