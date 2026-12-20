// Generated from the card store by `just card header`: notes go below the end marker.
//! Fetid Horror {3}{B}
//! Creature — Shade Horror, 1/2
//!
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 03cc99064e47: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FetidHorror
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
