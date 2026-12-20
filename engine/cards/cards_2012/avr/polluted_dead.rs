// Generated from the card store by `just card header`: notes go below the end marker.
//! Polluted Dead {4}{B}
//! Creature — Zombie, 3/3
//!
//! When this creature dies, destroy target land.
// End of the generated card header.
// Phase draft 207a00395bad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PollutedDead
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
