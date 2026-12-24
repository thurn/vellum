// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalakos Seer {U}{U}
//! Creature — Thalakos Wizard, 1/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! When this creature leaves the battlefield, draw a card.
// End of the generated card header.
// Provisional (unread 3e8d8accd16a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThalakosSeer
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::triggered(&Trigger::LEAVES).effect(&draw(you(), 1))])
    .card();
