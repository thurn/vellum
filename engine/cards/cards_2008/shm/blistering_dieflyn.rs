// Generated from the card store by `just card header`: notes go below the end marker.
//! Blistering Dieflyn {3}{R}
//! Creature — Imp, 0/1
//!
//! Flying
//! {B/R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 103a8fd9a590: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlisteringDieflyn
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B/R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
