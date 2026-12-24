// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderous Snapper {G/U}{G/U}{G/U}{G/U}
//! Creature — Turtle Hydra, 4/4
//!
//! Whenever you cast a spell with mana value 5 or greater, draw a card.
// End of the generated card header.
// Provisional (unread a4d26d614166, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderousSnapper
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::You, mana_value_at_least(5)) },
    )
    .effect(&draw(you(), 1))])
    .card();
