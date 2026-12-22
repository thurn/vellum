// Generated from the card store by `just card header`: notes go below the end marker.
//! Arctic Wolves {3}{G}{G}
//! Creature — Wolf, 4/5
//!
//! Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 9d0e9157176e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcticWolves
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{2}"))),
        when_enters(&draw(you(), 1)),
    ])
    .card();
