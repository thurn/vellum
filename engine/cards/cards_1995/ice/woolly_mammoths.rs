// Generated from the card store by `just card header`: notes go below the end marker.
//! Woolly Mammoths {1}{G}{G}
//! Creature — Elephant, 3/2
//!
//! This creature has trample as long as you control a snow land.
// End of the generated card header.
// Phase draft d159b0fbe4e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoollyMammoths
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Supertypes(Supertypes::SNOW),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
