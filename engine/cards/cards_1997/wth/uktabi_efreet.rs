// Generated from the card store by `just card header`: notes go below the end marker.
//! Uktabi Efreet {2}{G}{G}
//! Creature — Efreet, 5/4
//!
//! Cumulative upkeep {G} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Phase draft 7d6085108196: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UktabiEfreet
    .abilities(&[Ability::cumulative_upkeep(Cost::mana(mana("{G}")))])
    .card();
