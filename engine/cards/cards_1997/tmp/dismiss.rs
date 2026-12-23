// Generated from the card store by `just card header`: notes go below the end marker.
//! Dismiss {2}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Draw a card.
// End of the generated card header.
// Phase draft b14222f65fce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dismiss
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[counter(target()), draw(you(), 1)]))])
    .card();
