// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Flock {4}{W}
//! Creature — Bird Soldier, 2/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft 5faabb17f8a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenFlock
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
