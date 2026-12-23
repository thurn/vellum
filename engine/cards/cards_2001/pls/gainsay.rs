// Generated from the card store by `just card header`: notes go below the end marker.
//! Gainsay {1}{U}
//! Instant
//!
//! Counter target blue spell.
// End of the generated card header.
// Phase draft 63584a3fdca6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gainsay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Colors(Colors::BLUE),
        ))
        .effect(&counter(target()))])
    .card();
