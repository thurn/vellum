// Generated from the card store by `just card header`: notes go below the end marker.
//! Burst of Strength {G}
//! Instant
//!
//! Put a +1/+1 counter on target creature and untap it.
// End of the generated card header.
// Phase draft 9404d7a8b155: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurstOfStrength
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            Effect::Untap(target()),
        ]))])
    .card();
