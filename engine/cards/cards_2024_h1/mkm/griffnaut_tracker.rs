// Generated from the card store by `just card header`: notes go below the end marker.
//! Griffnaut Tracker {3}{W}
//! Creature — Human Detective, 3/2
//!
//! Flying
//! When this creature enters, exile up to two target cards from a single graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GriffnautTracker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any).same_owner())
        .effect(&exile(target()))])
    .card();
