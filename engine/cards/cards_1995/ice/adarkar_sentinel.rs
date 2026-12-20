// Generated from the card store by `just card header`: notes go below the end marker.
//! Adarkar Sentinel {5}
//! Artifact Creature — Soldier, 3/3
//!
//! {1}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft e563aa0fcbf4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdarkarSentinel
    .abilities(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
