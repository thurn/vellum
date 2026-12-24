// Generated from the card store by `just card header`: notes go below the end marker.
//! Moorland Inquisitor {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! {2}{W}: This creature gains first strike until end of turn. (It deals combat damage before
//! creatures without first strike.)
// End of the generated card header.
// Provisional (unread 2413366bcf85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoorlandInquisitor
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
