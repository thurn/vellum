// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Overseer {3}{W}{W}
//! Creature — Angel, 5/3
//!
//! Flying
//! As long as you control a Human, this creature has hexproof and indestructible.
// End of the generated card header.
// Phase draft 79ce66f539eb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicOverseer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Human),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(
            Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
        )],
    })])
    .card();
