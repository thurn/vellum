// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwhelming Instinct {2}{G}
//! Enchantment
//!
//! Whenever you attack with three or more creatures, draw a card.
// End of the generated card header.
// Provisional (unread af254f7f3910, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverwhelmingInstinct
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        creature(),
        Declared::at_least(3),
    ))
    .effect(&draw(you(), 1))])
    .card();
