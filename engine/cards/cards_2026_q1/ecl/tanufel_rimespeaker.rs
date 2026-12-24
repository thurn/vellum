// Generated from the card store by `just card header`: notes go below the end marker.
//! Tanufel Rimespeaker {3}{U}
//! Creature — Elemental Wizard, 2/4
//!
//! Whenever you cast a spell with mana value 4 or greater, draw a card.
// End of the generated card header.
// Provisional (unread 19d750b68234, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TanufelRimespeaker
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::You, mana_value_at_least(4)) },
    )
    .effect(&draw(you(), 1))])
    .card();
