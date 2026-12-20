// Generated from the card store by `just card header`: notes go below the end marker.
//! Capashen Templar {2}{W}
//! Creature — Human Knight, 2/2
//!
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft c15bead646c2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapashenTemplar
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
