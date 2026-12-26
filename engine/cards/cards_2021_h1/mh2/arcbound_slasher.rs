// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Slasher {4}{R}
//! Artifact Creature — Cat, 0/0
//!
//! Modular 4 (This creature enters with four +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
//! Riot (This creature enters with your choice of an additional +1/+1 counter or haste.)
// End of the generated card header.
// Provisional (unread dbfa8fc1ce56, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundSlasher
    .abilities(&[
        Ability::modular(4),
        Ability::modular_dies(),
        Ability::riot(),
    ])
    .card();
