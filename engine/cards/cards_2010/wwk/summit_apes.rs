// Generated from the card store by `just card header`: notes go below the end marker.
//! Summit Apes {3}{G}
//! Creature — Ape, 5/2
//!
//! As long as you control a Mountain, this creature has menace. (It can't be blocked except by two
//! or more creatures.)
// End of the generated card header.
// Phase draft c5ead7757a7b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummitApes
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::MENACE)],
    })])
    .card();
