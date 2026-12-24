// Generated from the card store by `just card header`: notes go below the end marker.
//! Renounce the Guilds {1}{W}
//! Instant
//!
//! Each player sacrifices a multicolored permanent of their choice.
// End of the generated card header.
// Provisional (unread b3a750950e85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenounceTheGuilds
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(
        each_player(),
        Filter::Multicolored,
        1,
    ))])
    .card();
