// Generated from the card store by `just card header`: notes go below the end marker.
//! Boulderfall {6}{R}{R}
//! Instant
//!
//! Boulderfall deals 5 damage divided as you choose among any number of targets.
// End of the generated card header.
// Provisional (unread 2c54c144c1a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Boulderfall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(0, 5))
        .effect(&deal_divided(5))])
    .card();
