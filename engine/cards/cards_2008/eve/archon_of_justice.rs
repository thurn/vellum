// Generated from the card store by `just card header`: notes go below the end marker.
//! Archon of Justice {3}{W}{W}
//! Creature — Archon, 4/4
//!
//! Flying
//! When this creature dies, exile target permanent.
// End of the generated card header.
// Provisional (unread 44db5a93b449, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchonOfJustice
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&exile(target()))])
    .card();
