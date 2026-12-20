// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Feud {4}{R}{R}
//! Sorcery
//!
//! Target creature fights another target creature. (Each deals damage equal to its power to the
//! other.)
// End of the generated card header.
// Phase draft 92a65af5efe5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodFeud
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&fight(target(), nth_target(1)))])
    .card();
