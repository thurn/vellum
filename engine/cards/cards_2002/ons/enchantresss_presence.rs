// Generated from the card store by `just card header`: notes go below the end marker.
//! Enchantress's Presence {2}{G}
//! Enchantment
//!
//! Whenever you cast an enchantment spell, draw a card.
// End of the generated card header.
// Provisional (unread 524fb9ff5006, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnchantresssPresence
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&draw(you(), 1))])
    .card();
