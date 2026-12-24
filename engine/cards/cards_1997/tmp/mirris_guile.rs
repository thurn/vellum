// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirri's Guile {G}
//! Enchantment
//!
//! At the beginning of your upkeep, you may look at the top three cards of your library, then put
//! them back in any order.
// End of the generated card header.
// Provisional (unread 10e590ec1826, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrisGuile
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .joined(&[vellum_card::Join::Then])
            .effect(&may(you(), &reorder_top(you(), 3))),
    ])
    .card();
