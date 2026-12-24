// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Dawn {1}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! First strike
//! {W}{W}: This creature gains protection from the color of your choice until end of turn.
// End of the generated card header.
// Provisional (unread 4569ce248c51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfDawn
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}{W}"))).effect(&modify(
            this(),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
