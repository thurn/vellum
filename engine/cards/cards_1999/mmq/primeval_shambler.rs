// Generated from the card store by `just card header`: notes go below the end marker.
//! Primeval Shambler {4}{B}
//! Creature — Horror Mercenary, 3/3
//!
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 5295a69fd894: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimevalShambler
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
