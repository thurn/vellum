// Generated from the card store by `just card header`: notes go below the end marker.
//! Wishful Merfolk {1}{U}
//! Creature — Merfolk, 3/2
//!
//! Defender
//! {1}{U}: This creature loses defender and becomes a Human until end of turn.
// End of the generated card header.
// Provisional (unread 57f0dd7b7741, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WishfulMerfolk
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&modify(
            this(),
            &[
                Modification::LoseKeywords(Keywords::DEFENDER),
                Modification::SetSubtype(Subtype::Human),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
