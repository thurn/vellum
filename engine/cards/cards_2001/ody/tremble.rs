// Generated from the card store by `just card header`: notes go below the end marker.
//! Tremble {1}{R}
//! Sorcery
//!
//! Each player sacrifices a land of their choice.
// End of the generated card header.
// Provisional (unread d64c53c4e614, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tremble
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(
        each_player(),
        Filter::Types(Types::LAND),
        1,
    ))])
    .card();
