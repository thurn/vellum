// Generated from the card store by `just card header`: notes go below the end marker.
//! Warlord's Elite {2}{W}
//! Creature — Human Soldier, 4/4
//!
//! As an additional cost to cast this spell, tap two untapped artifacts, creatures, and/or lands
//! you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarlordsElite
    .additional_cost(&[CostPart::tap_n(
        Filter::Types(Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND)),
        2,
    )])
    .card();
