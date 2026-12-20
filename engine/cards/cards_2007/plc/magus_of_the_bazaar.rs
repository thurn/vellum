// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Bazaar {1}{U}
//! Creature — Human Wizard, 0/1
//!
//! {T}: Draw two cards, then discard three cards.
// End of the generated card header.
// Phase draft 3383ce2aa034: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheBazaar
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 2), discard(you(), 3)]))
    ])
    .card();
