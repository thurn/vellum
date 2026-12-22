// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant's Dragoons {3}{W}
//! Creature — Human Soldier, 2/5
//!
//! Echo {3}{W} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, you gain 5 life.
// End of the generated card header.
// Phase draft 449f521a7914: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadiantsDragoons
    .abilities(&[
        Ability::echo(mana("{3}{W}")),
        when_enters(&gain_life(you(), 5)),
    ])
    .card();
