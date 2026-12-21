// Generated from the card store by `just card header`: notes go below the end marker.
//! Weave Fate {3}{U}
//! Instant
//!
//! Draw two cards.
// End of the generated card header.
// Phase draft 4ad5bfd36529: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeaveFate
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
