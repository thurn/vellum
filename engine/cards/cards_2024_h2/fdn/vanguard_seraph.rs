// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanguard Seraph {3}{W}
//! Creature — Angel Warrior, 3/3
//!
//! Flying
//! Whenever you gain life for the first time each turn, surveil 1. (Look at the top card of your
//! library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread b36ff7f0fa2c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VanguardSeraph
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::YOU_GAIN_LIFE)
        .first_time_each_turn()
        .effect(&surveil(you(), 1))])
    .card();
