// Generated from the card store by `just card header`: notes go below the end marker.
//! Tranquil Path {4}{G}
//! Sorcery
//!
//! Destroy all enchantments.
//! Draw a card.
// End of the generated card header.
// Phase draft e082971c0c16: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranquilPath
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::ENCHANTMENT))),
        draw(you(), 1),
    ]))])
    .card();
