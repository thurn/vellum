// Generated from the card store by `just card header`: notes go below the end marker.
//! Twin Bolt {1}{R}
//! Instant
//!
//! Twin Bolt deals 2 damage divided as you choose among one or two targets.
// End of the generated card header.
// Phase draft ed92911d211f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwinBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(1, 2))
        .effect(&deal_divided(2))])
    .card();
