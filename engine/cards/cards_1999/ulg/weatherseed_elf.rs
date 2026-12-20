// Generated from the card store by `just card header`: notes go below the end marker.
//! Weatherseed Elf {G}
//! Creature — Elf, 1/1
//!
//! {T}: Target creature gains forestwalk until end of turn. (It can't be blocked as long as
//! defending player controls a Forest.)
// End of the generated card header.
// Phase draft f7d08233cf9a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeatherseedElf
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FORESTWALK)],
            Duration::EndOfTurn,
        ))])
    .card();
