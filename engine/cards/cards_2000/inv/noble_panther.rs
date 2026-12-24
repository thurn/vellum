// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble Panther {1}{G}{W}
//! Creature — Cat, 3/3
//!
//! {1}: This creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 94b95d4f59d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoblePanther
    .abilities(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
