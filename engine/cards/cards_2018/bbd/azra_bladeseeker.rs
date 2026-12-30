// Generated from the card store by `just card header`: notes go below the end marker.
//! Azra Bladeseeker {2}{R}
//! Creature — Azra Warrior, 3/2
//!
//! When this creature enters, each player on your team may discard a card, then each player who
//! discarded a card this way draws a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzraBladeseeker
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(if_you_do(), &draw(you(), 1)),
    ]))])
    .card();
