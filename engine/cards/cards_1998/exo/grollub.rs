// Generated from the card store by `just card header`: notes go below the end marker.
//! Grollub {2}{B}
//! Creature — Beast, 3/3
//!
//! Whenever this creature is dealt damage, each opponent gains that much life.
// End of the generated card header.
// Provisional (unread d3e65461964b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Grollub
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::GainLife {
            player: each_opponent(),
            amount: Amount::Carried,
        }),
    ])
    .card();
