// Generated from the card store by `just card header`: notes go below the end marker.
//! Malachite Golem {6}
//! Artifact Creature — Golem, 5/3
//!
//! {1}{G}: This creature gains trample until end of turn.
// End of the generated card header.
// Phase draft 591e6cdcc7ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalachiteGolem
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
