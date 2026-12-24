// Generated from the card store by `just card header`: notes go below the end marker.
//! Awakening Zone {2}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, you may create a 0/1 colorless Eldrazi Spawn creature token. It
//! has "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (unread 422c97a801ab, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::AwakeningZone
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &create_tokens(you(), &ELDRAZI_SPAWN, 1))),
    ])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
