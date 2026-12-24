// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudblazer {3}{W}{U}
//! Creature — Human Scout, 2/2
//!
//! Flying
//! When this creature enters, you gain 2 life and draw two cards.
// End of the generated card header.
// Provisional (unread fe71fbff6776, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cloudblazer
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        gain_life(you(), 2),
        draw(you(), 2),
    ]))])
    .card();
