// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Stinger {2}
//! Artifact Creature — Insect, 0/0
//!
//! Flying
//! Modular 1 (This creature enters with a +1/+1 counter on it. When it dies, you may put its +1/+1
//! counters on target artifact creature.)
// End of the generated card header.
// Provisional (unread ff6a807b8695, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundStinger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::modular(1), Ability::modular_dies()])
    .card();
