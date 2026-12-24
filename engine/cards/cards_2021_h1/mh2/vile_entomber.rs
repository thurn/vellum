// Generated from the card store by `just card header`: notes go below the end marker.
//! Vile Entomber {2}{B}{B}
//! Creature — Zombie Warlock, 2/2
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! When this creature enters, search your library for a card, put that card into your graveyard,
//! then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VileEntomber
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&search(
        you(),
        Filter::Any,
        Found::IntoGraveyard,
    ))])
    .card();
