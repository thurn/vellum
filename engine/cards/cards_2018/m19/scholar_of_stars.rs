// Generated from the card store by `just card header`: notes go below the end marker.
//! Scholar of Stars {3}{U}
//! Creature — Human Artificer, 3/2
//!
//! When this creature enters, if you control an artifact, draw a card.
// End of the generated card header.
// Phase draft 5d557c258173: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScholarOfStars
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
