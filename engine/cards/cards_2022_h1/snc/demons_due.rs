// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon's Due {3}{B}
//! Instant
//!
//! Scry 2, then draw two cards. You lose 2 life.
// End of the generated card header.
// Phase draft a5e2e9470b8b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonsDue
    .abilities(&[Ability::spell().effect(&sequence(&[
        scry(you(), 2),
        draw(you(), 2),
        lose_life(you(), 2),
    ]))])
    .card();
