// Generated from the card store by `just card header`: notes go below the end marker.
//! Immersturm Raider {1}{R}
//! Creature — Demon Berserker, 2/1
//!
//! When this creature enters, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread f105a96b96fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImmersturmRaider
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
