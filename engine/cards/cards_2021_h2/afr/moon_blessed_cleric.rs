// Generated from the card store by `just card header`: notes go below the end marker.
//! Moon-Blessed Cleric {2}{W}
//! Creature — Human Elf Cleric, 3/2
//!
//! Divine Intervention — When this creature enters, you may search your library for an enchantment
//! card, reveal it, then shuffle and put that card on top.
// End of the generated card header.
// Phase draft 949f942f8ea1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonBlessedCleric
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::Types(Types::ENCHANTMENT),
            Found::RevealOnTopAfterShuffle,
        ),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Divine Intervention")])
    .card();
