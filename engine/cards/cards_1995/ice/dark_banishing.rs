// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Banishing {2}{B}
//! Instant
//!
//! Destroy target nonblack creature. It can't be regenerated.
// End of the generated card header.
// Phase draft af05194d6cff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkBanishing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
