// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Gargoyle {5}{W}
//! Creature — Gargoyle, 3/3
//!
//! Flying, first strike
//! Whenever this creature deals damage, you gain that much life.
// End of the generated card header.
// Phase draft 33d00c7f7724: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
