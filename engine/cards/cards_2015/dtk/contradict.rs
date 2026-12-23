// Generated from the card store by `just card header`: notes go below the end marker.
//! Contradict {3}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Draw a card.
// End of the generated card header.
// Phase draft ba838cb51842: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Contradict
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[counter(target()), draw(you(), 1)]))])
    .card();
