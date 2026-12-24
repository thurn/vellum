// Generated from the card store by `just card header`: notes go below the end marker.
//! Loch Korrigan {3}{B}
//! Creature — Spirit, 1/1
//!
//! {U/B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft dfa18dae9d3a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LochKorrigan
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U/B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
