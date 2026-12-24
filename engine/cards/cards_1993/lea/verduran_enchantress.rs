// Generated from the card store by `just card header`: notes go below the end marker.
//! Verduran Enchantress {1}{G}{G}
//! Creature — Human Druid, 0/2
//!
//! Whenever you cast an enchantment spell, you may draw a card.
// End of the generated card header.
// Provisional (unread f2b35b2a4d06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VerduranEnchantress
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&may(you(), &draw(you(), 1)))])
    .card();
