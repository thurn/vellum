// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallowbraid {3}{B}{B}
//! Legendary Creature — Phyrexian Horror, 5/5
//!
//! Trample
//! Cumulative upkeep—Pay 1 life. (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Phase draft 51d303fc920f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gallowbraid
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::cumulative_upkeep(Cost::of_parts(&[
        CostPart::Life(1),
    ]))])
    .card();
