// Generated from the card store by `just card header`: notes go below the end marker.
//! Donatello, Turtle Techie {3}{U}
//! Legendary Creature — Mutant Ninja Turtle, 3/4
//!
//! When Donatello enters, if you control an artifact, draw a card.
// End of the generated card header.
// Phase draft f552e0a31343: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DonatelloTurtleTechie
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&draw(you(), 1))])
    .card();
