// Generated from the card store by `just card header`: notes go below the end marker.
//! Honor Guard {W}
//! Creature — Human Soldier, 1/1
//!
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft fd1f759fd877: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HonorGuard
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
