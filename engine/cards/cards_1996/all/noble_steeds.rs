// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble Steeds {2}{W}
//! Enchantment
//!
//! {1}{W}: Target creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread a4d9e26987b8, rulings, ui): `just set debt` says what is left to settle.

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
