// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Visionary {2}{G}
//! Creature — Elf Druid, 2/2
//!
//! When this creature enters, draw a card.
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft f0a590253f44: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarVisionary
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();
