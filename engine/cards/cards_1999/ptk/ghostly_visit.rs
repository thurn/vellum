// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostly Visit {2}{B}
//! Sorcery
//!
//! Destroy target nonblack creature.
// End of the generated card header.
// Phase draft 3544f6f7e057: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostlyVisit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
