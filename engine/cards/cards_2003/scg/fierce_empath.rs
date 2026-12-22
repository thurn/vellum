// Generated from the card store by `just card header`: notes go below the end marker.
//! Fierce Empath {2}{G}
//! Creature — Elf, 1/1
//!
//! When this creature enters, you may search your library for a creature card with mana value 6 or
//! greater, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft 36d3f335da53: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FierceEmpath
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_least(6)]),
            Found::RevealToHand,
        ),
    ))])
    .card();
