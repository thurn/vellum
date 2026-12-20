// Generated from the card store by `just card header`: notes go below the end marker.
//! Reach Through Mists {U}
//! Instant — Arcane
//!
//! Draw a card.
// End of the generated card header.
// Phase draft 65aec7a94807: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReachThroughMists
    .abilities(&[Ability::spell().effect(&draw(you(), 1))])
    .card();
