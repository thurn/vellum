// Generated from the card store by `just card header`: notes go below the end marker.
//! Brawn {3}{G}
//! Creature — Incarnation, 3/3
//!
//! Trample
//! As long as this card is in your graveyard and you control a Forest, creatures you control have
//! trample.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Brawn
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: creature_you_control(),
        },
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })
    .in_graveyard()])
    .card();
