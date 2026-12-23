// Generated from the card store by `just card header`: notes go below the end marker.
//! Frazzle {3}{U}
//! Instant
//!
//! Counter target nonblue spell.
// End of the generated card header.
// Phase draft f5998cc1e39c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Frazzle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Colors(Colors::BLUE)),
        ))
        .effect(&counter(target()))])
    .card();
