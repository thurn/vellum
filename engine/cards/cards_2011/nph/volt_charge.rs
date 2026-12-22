// Generated from the card store by `just card header`: notes go below the end marker.
//! Volt Charge {2}{R}
//! Instant
//!
//! Volt Charge deals 3 damage to any target. Proliferate. (Choose any number of permanents and/or
//! players, then give each another counter of each kind already there.)
// End of the generated card header.
// Phase draft 8a5e2757fe37: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoltCharge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            Effect::Proliferate,
        ]))])
    .card();
