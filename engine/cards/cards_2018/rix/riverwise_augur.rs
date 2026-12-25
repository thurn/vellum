// Generated from the card store by `just card header`: notes go below the end marker.
//! Riverwise Augur {3}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! When this creature enters, draw three cards, then put two cards from your hand on top of your
//! library in any order.
// End of the generated card header.
// Provisional (unread a7bf66402fed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverwiseAugur
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 3), put_back(you(), 2)]))
            .joined(&[vellum_card::Join::Then]),
    ])
    .card();
