// Generated from the card store by `just card header`: notes go below the end marker.
//! Capashen Knight {1}{W}
//! Creature — Human Knight, 1/1
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! {1}{W}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 8d76e44b88a0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapashenKnight
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
