// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirri's Guile {G}
//! Enchantment
//!
//! At the beginning of your upkeep, you may look at the top three cards of your library, then put
//! them back in any order.
// End of the generated card header.
// Provisional (unread 096e6d034039, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrisGuile
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &reorder_top(you(), 3))),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
