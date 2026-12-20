// Generated from the card store by `just card header`: notes go below the end marker.
//! Refocus {1}{U}
//! Instant
//!
//! Untap target creature.
//! Draw a card.
// End of the generated card header.
// Phase draft bcc9d0182809: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Refocus
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[Effect::Untap(target()), draw(you(), 1)]))])
    .card();
