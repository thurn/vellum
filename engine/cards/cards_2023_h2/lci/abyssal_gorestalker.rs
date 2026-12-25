// Generated from the card store by `just card header`: notes go below the end marker.
//! Abyssal Gorestalker {4}{B}{B}
//! Creature — Horror, 6/6
//!
//! When this creature enters, each player sacrifices two creatures of their choice.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbyssalGorestalker
    .abilities(&[when_enters(&sacrifice_chosen(
        each_player(),
        Filter::Types(Types::CREATURE),
        2,
    ))])
    .card();
