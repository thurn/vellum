// Generated from the card store by `just card header`: notes go below the end marker.
//! Riverwise Augur {3}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! When this creature enters, draw three cards, then put two cards from your hand on top of your
//! library in any order.
// End of the generated card header.
// Provisional (unread 7aedd57d346a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverwiseAugur
    .abilities(&[when_enters(&sequence(&[
        draw(you(), 3),
        put_back(you(), 2),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
