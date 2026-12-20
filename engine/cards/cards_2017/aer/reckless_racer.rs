// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Racer {2}{R}
//! Creature — Human Pilot, 2/3
//!
//! First strike
//! Whenever this creature becomes tapped, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Phase draft 7f287764280a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessRacer
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&may(
        you(),
        &sequence(&[discard(you(), 1), if_then(Condition::Did, &draw(you(), 1))]),
    ))])
    .card();
