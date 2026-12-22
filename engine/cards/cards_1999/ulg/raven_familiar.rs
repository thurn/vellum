// Generated from the card store by `just card header`: notes go below the end marker.
//! Raven Familiar {2}{U}
//! Creature — Bird, 1/2
//!
//! Flying
//! Echo {2}{U} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, look at the top three cards of your library. Put one of them into
//! your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Phase draft b3dd27ef4cb1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::echo(mana("{2}{U}")),
        when_enters(&dig(you(), 3, taken_into_hand(1), LibraryOrder::Any)),
    ])
    .card();
