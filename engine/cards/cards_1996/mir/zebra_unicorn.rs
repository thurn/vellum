// Generated from the card store by `just card header`: notes go below the end marker.
//! Zebra Unicorn {2}{G}{W}
//! Creature — Unicorn, 2/2
//!
//! Whenever this creature deals damage, you gain that much life.
// End of the generated card header.
// Phase draft e6be8fbfc324: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZebraUnicorn
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
