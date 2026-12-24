// Generated from the card store by `just card header`: notes go below the end marker.
//! Emerald Dragonfly {1}{G}
//! Creature — Insect, 1/1
//!
//! Flying
//! {G}{G}: This creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 7dd6b016f4cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmeraldDragonfly
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
