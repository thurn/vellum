// Generated from the card store by `just card header`: notes go below the end marker.
//! Casey Jones, Vigilante {1}{R}{R}
//! Legendary Creature — Human Berserker, 4/3
//!
//! When Casey Jones enters, draw three cards. At the beginning of your next upkeep, discard three
//! cards at random.
// End of the generated card header.
// Phase draft 79a460fac0b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaseyJonesVigilante
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 3), delay(1)])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&discard_at_random(you(), Amount::Fixed(3))),
    ])
    .card();
