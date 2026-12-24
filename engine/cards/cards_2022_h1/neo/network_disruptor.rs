// Generated from the card store by `just card header`: notes go below the end marker.
//! Network Disruptor {U}
//! Artifact Creature — Moonfolk Rogue, 1/1
//!
//! Flying
//! When this creature enters, tap target permanent.
// End of the generated card header.
// Provisional (unread 7f10d72cf0ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NetworkDisruptor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&Effect::Tap(target()))])
    .card();
