// Generated from the card store by `just card header`: notes go below the end marker.
//! Satyr Enchanter {1}{G}{W}
//! Creature — Satyr Druid, 2/2
//!
//! Whenever you cast an enchantment spell, draw a card.
// End of the generated card header.
// Provisional (unread a2fbc341c0bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SatyrEnchanter
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&draw(you(), 1))])
    .card();
