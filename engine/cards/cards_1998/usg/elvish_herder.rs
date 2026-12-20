// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Herder {G}
//! Creature — Elf, 1/1
//!
//! {G}: Target creature gains trample until end of turn.
// End of the generated card header.
// Phase draft 7ed78a9d08b0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishHerder
    .abilities(&[Ability::activated(Cost::mana(mana("{G}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ))])
    .card();
