// Generated from the card store by `just card header`: notes go below the end marker.
//! Cradle to Grave {1}{B}
//! Instant
//!
//! Destroy target nonblack creature that entered this turn.
// End of the generated card header.
// Phase draft 507398090b79: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CradleToGrave
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
                Filter::EnteredThisTurn,
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
