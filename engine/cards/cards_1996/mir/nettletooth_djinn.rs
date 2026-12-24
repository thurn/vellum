// Generated from the card store by `just card header`: notes go below the end marker.
//! Nettletooth Djinn {3}{G}
//! Creature — Djinn, 4/4
//!
//! At the beginning of your upkeep, this creature deals 1 damage to you.
// End of the generated card header.
// Provisional (unread 80dd2dda6725, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NettletoothDjinn
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 1)),
    ])
    .card();
