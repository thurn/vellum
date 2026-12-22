// Generated from the card store by `just card header`: notes go below the end marker.
//! Defeat {1}{B}
//! Sorcery
//!
//! Destroy target creature with power 2 or less.
// End of the generated card header.
// Phase draft 408182701512: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Defeat
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
        ))
        .effect(&destroy(target()))])
    .card();
