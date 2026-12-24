// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Wine {1}{W}
//! Instant
//!
//! You gain 1 life.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread 9744a9fdb798, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessedWine
    .abilities(&[
        Ability::spell().effect(&sequence(&[gain_life(you(), 1), delay(1)])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
