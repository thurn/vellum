// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanderguard Sentry {4}{U}
//! Creature — Drone, 3/3
//!
//! When this creature enters, look at target opponent's hand.
// End of the generated card header.
// Provisional (unread e3a7178b4dc3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderguardSentry
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&look_at(you(), hand_of(&target_player())))])
    .card();
