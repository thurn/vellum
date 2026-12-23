// Generated from the card store by `just card header`: notes go below the end marker.
//! Refute {1}{U}{U}
//! Instant
//!
//! Counter target spell. Draw a card, then discard a card.
// End of the generated card header.
// Phase draft ec5e552d6bb3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Refute
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            draw(you(), 1),
            discard(you(), 1),
        ]))])
    .card();
