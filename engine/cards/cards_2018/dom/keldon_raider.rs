// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Raider {2}{R}{R}
//! Creature — Human Warrior, 4/3
//!
//! When this creature enters, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread a46264a617b1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonRaider
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
