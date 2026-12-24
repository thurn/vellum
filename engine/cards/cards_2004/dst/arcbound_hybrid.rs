// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Hybrid {4}
//! Artifact Creature — Beast, 0/0
//!
//! Haste
//! Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
// End of the generated card header.
// Provisional (unread 61d75766956e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundHybrid
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::modular(2), Ability::modular_dies()])
    .card();
