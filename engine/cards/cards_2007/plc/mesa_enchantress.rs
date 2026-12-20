// Generated from the card store by `just card header`: notes go below the end marker.
//! Mesa Enchantress {1}{W}{W}
//! Creature — Human Druid, 0/2
//!
//! Whenever you cast an enchantment spell, you may draw a card.
// End of the generated card header.
// Phase draft 9357167ff605: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MesaEnchantress
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&may(you(), &draw(you(), 1)))])
    .card();
