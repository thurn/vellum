// Generated from the card store by `just card header`: notes go below the end marker.
//! Donatello, Turtle Techie {3}{U}
//! Legendary Creature — Mutant Ninja Turtle, 3/4
//!
//! When Donatello enters, if you control an artifact, draw a card.
// End of the generated card header.
// Provisional (unread e326c846a831, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DonatelloTurtleTechie
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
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
        ))
        .effect(&draw(you(), 1))])
    .card();
