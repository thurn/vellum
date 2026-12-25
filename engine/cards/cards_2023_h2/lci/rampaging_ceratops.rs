// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Ceratops {4}{R}
//! Creature — Dinosaur, 5/4
//!
//! This creature can't be blocked except by three or more creatures.
// End of the generated card header.
// Provisional (unread 34e76ca99033, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampagingCeratops
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::AtLeast(3),
    ))])
    .card();
