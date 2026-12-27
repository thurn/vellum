// Generated from the card store by `just card header`: notes go below the end marker.
//! Clip Wings {1}{G}
//! Instant
//!
//! Each opponent sacrifices a creature of their choice with flying.
// End of the generated card header.
// Provisional (unread 9f045f78ba9b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClipWings
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(
        each_opponent(),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ]),
        1,
    ))])
    .card();
