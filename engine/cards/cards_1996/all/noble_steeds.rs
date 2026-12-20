// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble Steeds {2}{W}
//! Enchantment
//!
//! {1}{W}: Target creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft a4d9e26987b8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NobleSteeds
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
