// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhox Meditant {3}{W}
//! Creature — Rhino Monk, 2/4
//!
//! When this creature enters, if you control a green permanent, draw a card.
// End of the generated card header.
// Phase draft 22cb3a38da7d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhoxMeditant
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::GREEN),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&draw(you(), 1))])
    .card();
