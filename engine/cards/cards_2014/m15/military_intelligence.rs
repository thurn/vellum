// Generated from the card store by `just card header`: notes go below the end marker.
//! Military Intelligence {1}{U}
//! Enchantment
//!
//! Whenever you attack with two or more creatures, draw a card.
// End of the generated card header.
// Provisional (unread 2278a59ea411, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MilitaryIntelligence
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        creature(),
        Declared::at_least(2),
    ))
    .effect(&draw(you(), 1))])
    .card();
