// Generated from the card store by `just card header`: notes go below the end marker.
//! Mourning Thrull {1}{W/B}
//! Creature — Thrull, 1/1
//!
//! ({W/B} can be paid with either {W} or {B}.)
//! Flying
//! Whenever this creature deals damage, you gain that much life.
// End of the generated card header.
// Phase draft 6f9f82826193: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MourningThrull
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
