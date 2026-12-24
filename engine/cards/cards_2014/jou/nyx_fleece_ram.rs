// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyx-Fleece Ram {1}{W}
//! Enchantment Creature — Sheep, 0/5
//!
//! At the beginning of your upkeep, you gain 1 life.
// End of the generated card header.
// Provisional (unread 3e9d906fdcf2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NyxFleeceRam
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&gain_life(you(), 1)),
    ])
    .card();
