// Generated from the card store by `just card header`: notes go below the end marker.
//! Watchful Automaton {3}
//! Artifact Creature — Construct, 2/2
//!
//! {2}{U}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread a54ecf230f4b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WatchfulAutomaton
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&scry(you(), 1))])
    .card();
