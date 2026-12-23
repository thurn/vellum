// Generated from the card store by `just card header`: notes go below the end marker.
//! Maximum Overdrive {1}{B}
//! Instant
//!
//! Put a +1/+1 counter on target creature. It gains deathtouch and indestructible until end of
//! turn.
// End of the generated card header.
// Phase draft 81d941fc958d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaximumOverdrive
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
