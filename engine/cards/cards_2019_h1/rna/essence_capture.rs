// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Capture {U}{U}
//! Instant
//!
//! Counter target creature spell. Put a +1/+1 counter on up to one target creature you control.
// End of the generated card header.
// Phase draft 2a6ff2e81e5e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceCapture
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Spell, Filter::Types(Types::CREATURE)),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&sequence(&[
            counter(target()),
            add_counters(nth_target(1), CounterKind::PlusOne, 1),
        ]))])
    .card();
