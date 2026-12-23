// Generated from the card store by `just card header`: notes go below the end marker.
//! Take Up the Shield {1}{W}
//! Instant
//!
//! Put a +1/+1 counter on target creature. It gains lifelink and indestructible until end of turn.
//! (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 6d2253e6f377: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TakeUpTheShield
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
