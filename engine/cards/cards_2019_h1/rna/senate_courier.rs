// Generated from the card store by `just card header`: notes go below the end marker.
//! Senate Courier {2}{U}
//! Creature — Bird, 1/4
//!
//! Flying
//! {1}{W}: This creature gains vigilance until end of turn.
// End of the generated card header.
// Provisional (unread 3fda83c840cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SenateCourier
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
