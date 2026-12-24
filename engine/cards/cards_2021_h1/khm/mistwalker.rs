// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistwalker {2}{U}
//! Creature — Shapeshifter, 1/4
//!
//! Changeling (This card is every creature type.)
//! Flying
//! {1}{U}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Phase draft 3d3bff82e23d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mistwalker
    .keywords(Keywords::CHANGELING.union(Keywords::FLYING))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
