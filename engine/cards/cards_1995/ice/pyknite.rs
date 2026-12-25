// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyknite {2}{G}
//! Creature — Ouphe, 1/1
//!
//! When this creature enters, draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread af7715f5d599, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pyknite
    .abilities(&[
        when_enters(&delay(1)),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
