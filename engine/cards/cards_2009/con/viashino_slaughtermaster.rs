// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Slaughtermaster {1}{R}
//! Creature — Lizard Warrior, 1/1
//!
//! Double strike
//! {B}{G}: This creature gets +1/+1 until end of turn. Activate only once each turn.
// End of the generated card header.
// Phase draft 615a48a31353: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoSlaughtermaster
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
