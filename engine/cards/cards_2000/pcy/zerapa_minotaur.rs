// Generated from the card store by `just card header`: notes go below the end marker.
//! Zerapa Minotaur {2}{R}{R}
//! Creature — Minotaur, 3/3
//!
//! First strike
//! {2}: This creature loses first strike until end of turn. Any player may activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZerapaMinotaur
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .any_player()
        .effect(&modify(
            this(),
            &[Modification::LoseKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
