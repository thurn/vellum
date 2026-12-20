// Generated from the card store by `just card header`: notes go below the end marker.
//! Pearl Dragon {4}{W}{W}
//! Creature — Dragon, 4/4
//!
//! Flying
//! {1}{W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft 92c1ee66a2b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PearlDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
