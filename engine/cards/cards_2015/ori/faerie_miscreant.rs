// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Miscreant {U}
//! Creature — Faerie Rogue, 1/1
//!
//! Flying
//! When this creature enters, if you control another creature named Faerie Miscreant, draw a card.
// End of the generated card header.
// Provisional (unread 3257a6e71b55, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieMiscreant
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Named("Faerie Miscreant"),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&draw(you(), 1))])
    .card();
