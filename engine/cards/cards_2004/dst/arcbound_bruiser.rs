// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Bruiser {5}
//! Artifact Creature — Golem, 0/0
//!
//! Modular 3 (This creature enters with three +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
// End of the generated card header.
// Provisional (unread 2aac6bf767f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundBruiser
    .abilities(&[Ability::modular(3), Ability::modular_dies()])
    .card();
