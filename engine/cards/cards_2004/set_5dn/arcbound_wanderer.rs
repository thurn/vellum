// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Wanderer {6}
//! Artifact Creature — Golem, 0/0
//!
//! Modular—Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent
//! to cast it. When it dies, you may put its +1/+1 counters on target artifact creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundWanderer
    .abilities(&[Ability::sunburst(), Ability::modular_dies()])
    .card();
