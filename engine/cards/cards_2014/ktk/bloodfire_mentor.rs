// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodfire Mentor {2}{R}
//! Creature — Efreet Shaman, 0/5
//!
//! {2}{U}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft d3c5c659a84b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodfireMentor
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
