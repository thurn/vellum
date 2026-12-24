// Generated from the card store by `just card header`: notes go below the end marker.
//! Innocent Blood {B}
//! Sorcery
//!
//! Each player sacrifices a creature of their choice.
// End of the generated card header.
// Phase draft 5bb1adc6c183: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InnocentBlood
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(
        each_player(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
