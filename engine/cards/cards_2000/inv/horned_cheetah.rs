// Generated from the card store by `just card header`: notes go below the end marker.
//! Horned Cheetah {2}{G}{W}
//! Creature — Cat, 2/2
//!
//! Whenever this creature deals damage, you gain that much life.
// End of the generated card header.
// Phase draft 5e6fe1699c62: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HornedCheetah
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
