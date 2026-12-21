// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Knuckleblade {G}{U}{R}
//! Creature — Ogre Warrior, 4/4
//!
//! {2}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
//! {2}{U}: Return this creature to its owner's hand.
//! {R}: This creature gains haste until end of turn.
// End of the generated card header.
// Phase draft 808778bace7c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageKnuckleblade
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}")))
            .once_each_turn()
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&return_to_hand(this())),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
