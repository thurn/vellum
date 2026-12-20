// Generated from the card store by `just card header`: notes go below the end marker.
//! Argothian Enchantress {1}{G}
//! Creature — Human Druid, 0/1
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! Whenever you cast an enchantment spell, draw a card.
// End of the generated card header.
// Phase draft 28733b548099: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgothianEnchantress
    .keywords(Keywords::SHROUD)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&draw(you(), 1))])
    .card();
