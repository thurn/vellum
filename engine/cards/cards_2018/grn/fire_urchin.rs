// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Urchin {1}{R}
//! Creature — Elemental, 1/3
//!
//! Trample
//! Whenever you cast an instant or sorcery spell, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 55a33dd418ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::FireUrchin
        .keywords(Keywords::TRAMPLE)
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
            ),
        ])
        .card();
