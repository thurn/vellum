// Generated from the card store by `just card header`: notes go below the end marker.
//! Roofstalker Wight {1}{B}
//! Creature — Zombie, 2/1
//!
//! {1}{U}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 4441b547bcd4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoofstalkerWight
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
