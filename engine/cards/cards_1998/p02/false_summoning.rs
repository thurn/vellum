// Generated from the card store by `just card header`: notes go below the end marker.
//! False Summoning {1}{U}
//! Instant
//!
//! Counter target creature spell.
// End of the generated card header.
// Phase draft 211d85e2b7f8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalseSummoning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&counter(target()))])
    .card();
