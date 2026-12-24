// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Feud {4}{R}{R}
//! Sorcery
//!
//! Target creature fights another target creature. (Each deals damage equal to its power to the
//! other.)
// End of the generated card header.
// Provisional (unread 92a65af5efe5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodFeud
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&fight(target(), nth_target(1)))])
    .card();
