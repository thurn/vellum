// Generated from the card store by `just card header`: notes go below the end marker.
//! Spreading Flames {6}{R}
//! Instant
//!
//! Spreading Flames deals 6 damage divided as you choose among any number of target creatures.
// End of the generated card header.
// Provisional (unread b177c5edd41d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpreadingFlames
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(0, 6))
        .effect(&deal_divided(6))])
    .card();
