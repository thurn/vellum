// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Overseer {3}{W}{W}
//! Creature — Angel, 5/3
//!
//! Flying
//! As long as you control a Human, this creature has hexproof and indestructible.
// End of the generated card header.
// Provisional (unread 79ce66f539eb, rulings, ui): `just set debt` says what is left to settle.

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
