// Generated from the card store by `just card header`: notes go below the end marker.
//! Filth {3}{B}
//! Creature — Incarnation, 2/2
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! As long as this card is in your graveyard and you control a Swamp, creatures you control have
//! swampwalk.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Filth
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: creature_you_control(),
        },
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::SWAMPWALK)],
    })
    .in_graveyard()])
    .card();
