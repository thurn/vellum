// Generated from the card store by `just card header`: notes go below the end marker.
//! Anger {3}{R}
//! Creature — Incarnation, 2/2
//!
//! Haste
//! As long as this card is in your graveyard and you control a Mountain, creatures you control have
//! haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Anger
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: creature_you_control(),
        },
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })
    .in_graveyard()])
    .card();
