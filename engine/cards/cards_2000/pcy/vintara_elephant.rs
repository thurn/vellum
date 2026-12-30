// Generated from the card store by `just card header`: notes go below the end marker.
//! Vintara Elephant {4}{G}
//! Creature — Elephant, 4/3
//!
//! Trample
//! {3}: This creature loses trample until end of turn. Any player may activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VintaraElephant
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .any_player()
        .effect(&modify(
            this(),
            &[Modification::LoseKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ))])
    .card();
