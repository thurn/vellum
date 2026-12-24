// Generated from the card store by `just card header`: notes go below the end marker.
//! Yawning Fissure {4}{R}
//! Sorcery
//!
//! Each opponent sacrifices a land of their choice.
// End of the generated card header.
// Provisional (unread 1a5b95dc82a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YawningFissure
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(
        each_opponent(),
        Filter::Types(Types::LAND),
        1,
    ))])
    .card();
