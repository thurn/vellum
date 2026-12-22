// Generated from the card store by `just card header`: notes go below the end marker.
//! Sighted-Caste Sorcerer {1}{W}
//! Creature — Human Wizard Sorcerer, 1/1
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! {U}: This creature gains shroud until end of turn. (It can't be the target of spells or
//! abilities.)
// End of the generated card header.
// Phase draft ca5355ae1c5f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SightedCasteSorcerer
    .abilities(&[
        Ability::exalted(),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
