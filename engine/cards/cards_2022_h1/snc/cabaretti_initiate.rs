// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabaretti Initiate {G}
//! Creature — Raccoon Citizen, 1/2
//!
//! {2}{R/W}: This creature gains double strike until end of turn.
// End of the generated card header.
// Provisional (unread 470c157006c6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabarettiInitiate
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R/W}{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
