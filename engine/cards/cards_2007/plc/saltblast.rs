// Generated from the card store by `just card header`: notes go below the end marker.
//! Saltblast {3}{W}{W}
//! Sorcery
//!
//! Destroy target nonwhite permanent.
// End of the generated card header.
// Phase draft cc10f4d64a2c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Saltblast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Colors(Colors::WHITE)),
        ))
        .effect(&destroy(target()))])
    .card();
