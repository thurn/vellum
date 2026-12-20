// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyre Charger {R}{R}
//! Creature — Elemental Warrior, 1/1
//!
//! Haste
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 082febb5c0d1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyreCharger
    .keywords(Keywords::HASTE)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
