// Generated from the card store by `just card header`: notes go below the end marker.
//! Innocent Blood {B}
//! Sorcery
//!
//! Each player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread 5bb1adc6c183, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InnocentBlood
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(
        each_player(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
