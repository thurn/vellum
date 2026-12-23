// Generated from the card store by `just card header`: notes go below the end marker.
//! Preemptive Strike {1}{U}
//! Instant
//!
//! Counter target creature spell.
// End of the generated card header.
// Phase draft 244829cc1f26: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PreemptiveStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&counter(target()))])
    .card();
