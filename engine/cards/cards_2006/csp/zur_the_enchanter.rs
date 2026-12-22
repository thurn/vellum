// Generated from the card store by `just card header`: notes go below the end marker.
//! Zur the Enchanter {1}{W}{U}{B}
//! Legendary Creature — Human Wizard, 1/4
//!
//! Flying
//! Whenever Zur attacks, you may search your library for an enchantment card with mana value 3 or
//! less, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Phase draft 6a2ed489da64: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZurTheEnchanter
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&may(
        you(),
        &search(
            you(),
            Filter::All(&[Filter::Types(Types::ENCHANTMENT), mana_value_at_most(3)]),
            Found::OntoBattlefield,
        ),
    ))])
    .card();
