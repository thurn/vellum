// Generated from the card store by `just card header`: notes go below the end marker.
//! Elminster's Simulacrum {4}{U}{U}
//! Instant
//!
//! For each opponent, you create a token that's a copy of up to one target creature that player
//! controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElminstersSimulacrum
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()).for_each_opponent())
        .effect(&create_copy(you(), target()))])
    .card();
