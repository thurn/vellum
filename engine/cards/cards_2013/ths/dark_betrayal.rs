// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Betrayal {B}
//! Instant
//!
//! Destroy target black creature.
// End of the generated card header.
// Phase draft 3523bdffa256: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkBetrayal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
