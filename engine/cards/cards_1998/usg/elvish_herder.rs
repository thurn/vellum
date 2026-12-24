// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Herder {G}
//! Creature — Elf, 1/1
//!
//! {G}: Target creature gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 7ed78a9d08b0, rulings, ui): `just set debt` says what is left to settle.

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
