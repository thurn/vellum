// Generated from the card store by `just card header`: notes go below the end marker.
//! Archon of Justice {3}{W}{W}
//! Creature — Archon, 4/4
//!
//! Flying
//! When this creature dies, exile target permanent.
// End of the generated card header.
// Phase draft 44db5a93b449: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchonOfJustice
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&exile(target()))])
    .card();
