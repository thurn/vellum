// Generated from the card store by `just card header`: notes go below the end marker.
//! Network Disruptor {U}
//! Artifact Creature — Moonfolk Rogue, 1/1
//!
//! Flying
//! When this creature enters, tap target permanent.
// End of the generated card header.
// Phase draft 7f10d72cf0ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NetworkDisruptor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&Effect::Tap(target()))])
    .card();
