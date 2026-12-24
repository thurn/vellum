// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanitation Automaton {2}
//! Artifact Creature — Construct, 2/1
//!
//! When this creature enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
// End of the generated card header.
// Provisional (unread d9d310990b90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanitationAutomaton
    .abilities(&[when_enters(&surveil(you(), 1))])
    .card();
