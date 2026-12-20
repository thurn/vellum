// Generated from the card store by `just card header`: notes go below the end marker.
//! Migrating Ketradon {4}{G}{G}
//! Creature — Dinosaur, 6/6
//!
//! Reach
//! When this creature enters, you gain 4 life.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 1182b7d92fcd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MigratingKetradon
    .keywords(Keywords::REACH)
    .abilities(&[
        when_enters(&gain_life(you(), 4)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
