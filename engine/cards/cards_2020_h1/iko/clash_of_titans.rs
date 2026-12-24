// Generated from the card store by `just card header`: notes go below the end marker.
//! Clash of Titans {3}{R}{R}
//! Instant
//!
//! Target creature fights another target creature. (Each deals damage equal to its power to the
//! other.)
// End of the generated card header.
// Provisional (unread 2294dd7a611b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClashOfTitans
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&fight(target(), nth_target(1)))])
    .card();
