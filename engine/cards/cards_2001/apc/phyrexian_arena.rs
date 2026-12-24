// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Arena {1}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, you draw a card and lose 1 life.
// End of the generated card header.
// Provisional (unread bfb7082daaf4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianArena
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .card();
