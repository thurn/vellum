// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Despair {3}{W}{W}{B}{B}
//! Creature — Angel, 5/5
//!
//! Flying
//! When this creature enters, destroy target permanent.
// End of the generated card header.
// Phase draft 8b87972f928b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfDespair
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&destroy(target()))])
    .card();
