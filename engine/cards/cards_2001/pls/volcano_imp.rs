// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcano Imp {3}{B}
//! Creature — Imp, 2/2
//!
//! Flying
//! {1}{R}: This creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 5a3c35ac34b1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanoImp
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
