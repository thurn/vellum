// Generated from the card store by `just card header`: notes go below the end marker.
//! Foul Spirit {2}{B}
//! Creature — Spirit, 3/2
//!
//! Flying
//! When this creature enters, sacrifice a land.
// End of the generated card header.
// Provisional (unread 30a9451d5d97, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoulSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sacrifice_chosen(
        you(),
        Filter::Types(Types::LAND),
        1,
    ))])
    .card();
