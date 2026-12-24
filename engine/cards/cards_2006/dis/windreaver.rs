// Generated from the card store by `just card header`: notes go below the end marker.
//! Windreaver {3}{W}{U}
//! Creature — Elemental, 1/3
//!
//! Flying
//! {W}: This creature gains vigilance until end of turn.
//! {W}: This creature gets +0/+1 until end of turn.
//! {U}: Switch this creature's power and toughness until end of turn.
//! {U}: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread b10e81c2a8bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Windreaver
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&return_to_hand(this())),
    ])
    .card();
