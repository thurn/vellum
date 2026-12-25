// Generated from the card store by `just card header`: notes go below the end marker.
//! Basilica Bell-Haunt {W}{W}{B}{B}
//! Creature — Spirit, 3/4
//!
//! When this creature enters, each opponent discards a card and you gain 3 life.
// End of the generated card header.
// Provisional (unread 74102d15d214, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasilicaBellHaunt
    .abilities(&[when_enters(&sequence(&[
        discard(each_opponent(), 1),
        gain_life(you(), 3),
    ]))
    .joined(&[vellum_card::Join::And])])
    .card();
