// Generated from the card store by `just card header`: notes go below the end marker.
//! Vega, the Watcher {1}{W}{U}
//! Legendary Creature — Bird Spirit, 2/2
//!
//! Flying
//! Whenever you cast a spell from anywhere other than your hand, draw a card.
// End of the generated card header.
// Provisional (unread 6522bcd18b56, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VegaTheWatcher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_outside_hand(Players::You, Filter::Any) },
    )
    .effect(&draw(you(), 1))])
    .card();
