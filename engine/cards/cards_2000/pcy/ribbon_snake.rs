// Generated from the card store by `just card header`: notes go below the end marker.
//! Ribbon Snake {1}{U}{U}
//! Creature — Snake, 2/3
//!
//! Flying
//! {2}: This creature loses flying until end of turn. Any player may activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RibbonSnake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .any_player()
        .effect(&modify(
            this(),
            &[Modification::LoseKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
