// Generated from the card store by `just card header`: notes go below the end marker.
//! Titanium Golem {5}
//! Artifact Creature — Golem, 3/3
//!
//! {1}{W}: This creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 806fdc2beca9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitaniumGolem
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
