// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrier Pigeons {3}{W}
//! Creature — Bird, 1/1
//!
//! Flying
//! When this creature enters, draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread bc103aa20fcc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrierPigeons
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&delay(1)),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
