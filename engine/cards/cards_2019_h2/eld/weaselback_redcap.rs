// Generated from the card store by `just card header`: notes go below the end marker.
//! Weaselback Redcap {R}
//! Creature — Goblin Knight, 1/1
//!
//! {1}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft cd528c0805ea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeaselbackRedcap
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
