// Generated from the card store by `just card header`: notes go below the end marker.
//! Insatiable Souleater {4}
//! Artifact Creature — Phyrexian Beast, 5/1
//!
//! {G/P}: This creature gains trample until end of turn. ({G/P} can be paid with either {G} or 2
//! life.)
// End of the generated card header.
// Phase draft 77351029bda5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsatiableSouleater
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G/P}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
