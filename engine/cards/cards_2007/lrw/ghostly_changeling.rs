// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostly Changeling {2}{B}
//! Creature — Shapeshifter, 2/2
//!
//! Changeling (This card is every creature type.)
//! {1}{B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 3c99c87ec5ce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostlyChangeling
    .keywords(Keywords::CHANGELING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
