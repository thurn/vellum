// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero in Training {2}{W}
//! Creature — Human Hero, 2/2
//!
//! When this creature enters, draw a card. If you control another Hero, you gain 2 life.
// End of the generated card header.
// Phase draft 204c58a8a3c7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeroInTraining
    .abilities(&[when_enters(&sequence(&[
        draw(you(), 1),
        if_then(
            Condition::Compare(
                Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Hero),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ])))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &gain_life(you(), 2),
        ),
    ]))])
    .card();
