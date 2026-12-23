// Generated from the card store by `just card header`: notes go below the end marker.
//! El-Hajjâj {1}{B}{B}
//! Creature — Human Wizard, 1/1
//!
//! Whenever this creature deals damage, you gain that much life.
// End of the generated card header.
// Phase draft d7eb2f5e2281: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElHajjaj
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
