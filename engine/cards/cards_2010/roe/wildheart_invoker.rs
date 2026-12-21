// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildheart Invoker {2}{G}{G}
//! Creature — Elf Shaman, 4/3
//!
//! {8}: Target creature gets +5/+5 and gains trample until end of turn. (It can deal excess combat
//! damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Phase draft 700e36af8a04: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildheartInvoker
    .abilities(&[Ability::activated(Cost::mana(mana("{8}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(5, 5),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
