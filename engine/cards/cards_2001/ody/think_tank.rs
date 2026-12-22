// Generated from the card store by `just card header`: notes go below the end marker.
//! Think Tank {2}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put
//! that card into your graveyard.)
// End of the generated card header.
// Phase draft 38b57a82b3f6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThinkTank
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&surveil(you(), 1)),
    ])
    .card();
