// Generated from the card store by `just card header`: notes go below the end marker.
//! Casey Jones, Vigilante {1}{R}{R}
//! Legendary Creature — Human Berserker, 4/3
//!
//! When Casey Jones enters, draw three cards. At the beginning of your next upkeep, discard three
//! cards at random.
// End of the generated card header.
// Provisional (unread 79a460fac0b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaseyJonesVigilante
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 3), delay(1)])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&discard_at_random(you(), Amount::Fixed(3))),
    ])
    .card();
