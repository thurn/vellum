// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Gargoyle {5}{W}
//! Creature — Gargoyle, 3/3
//!
//! Flying, first strike
//! Whenever this creature deals damage, you gain that much life.
// End of the generated card header.
// Provisional (unread 33d00c7f7724, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KjeldoranGargoyle
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
