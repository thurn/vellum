// Generated from the card store by `just card header`: notes go below the end marker.
//! Sighted-Caste Sorcerer {1}{W}
//! Creature — Human Wizard Sorcerer, 1/1
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! {U}: This creature gains shroud until end of turn. (It can't be the target of spells or
//! abilities.)
// End of the generated card header.
// Provisional (unread ca5355ae1c5f, rulings, ui): `just set debt` says what is left to settle.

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
