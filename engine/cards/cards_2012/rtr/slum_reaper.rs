// Generated from the card store by `just card header`: notes go below the end marker.
//! Slum Reaper {3}{B}
//! Creature — Horror, 4/2
//!
//! When this creature enters, each player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread c691d3c14e1e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlumReaper
    .abilities(&[when_enters(&sacrifice_chosen(
        each_player(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
