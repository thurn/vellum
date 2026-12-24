// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Lancer {7}
//! Artifact Creature — Beast, 0/0
//!
//! First strike
//! Modular 4 (This creature enters with four +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
// End of the generated card header.
// Provisional (unread 0db16bb04688, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundLancer
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::modular(4), Ability::modular_dies()])
    .card();
