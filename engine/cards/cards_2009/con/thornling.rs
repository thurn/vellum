// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornling {3}{G}{G}
//! Creature — Elemental Shapeshifter, 4/4
//!
//! {G}: This creature gains haste until end of turn.
//! {G}: This creature gains trample until end of turn.
//! {G}: This creature gains indestructible until end of turn.
//! {1}: This creature gets +1/-1 until end of turn.
//! {1}: This creature gets -1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 76ef98a9d68e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thornling
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(-1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
