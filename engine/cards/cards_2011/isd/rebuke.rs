// Generated from the card store by `just card header`: notes go below the end marker.
//! Rebuke {2}{W}
//! Instant
//!
//! Destroy target attacking creature.
// End of the generated card header.
// Phase draft 90cb0ca15cab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rebuke
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&destroy(target()))])
    .card();
