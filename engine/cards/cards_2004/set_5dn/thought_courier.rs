// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Courier {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft 503a23e93b50: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtCourier
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))
    ])
    .card();
