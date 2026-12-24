// Generated from the card store by `just card header`: notes go below the end marker.
//! Juzám Djinn {2}{B}{B}
//! Creature — Djinn, 5/5
//!
//! At the beginning of your upkeep, this creature deals 1 damage to you.
// End of the generated card header.
// Provisional (unread 9a075882a1ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JuzamDjinn
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 1)),
    ])
    .card();
