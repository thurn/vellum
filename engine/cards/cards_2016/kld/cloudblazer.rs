// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudblazer {3}{W}{U}
//! Creature — Human Scout, 2/2
//!
//! Flying
//! When this creature enters, you gain 2 life and draw two cards.
// End of the generated card header.
// Phase draft fe71fbff6776: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cloudblazer
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        gain_life(you(), 2),
        draw(you(), 2),
    ]))])
    .card();
