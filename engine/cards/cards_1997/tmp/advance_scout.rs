// Generated from the card store by `just card header`: notes go below the end marker.
//! Advance Scout {1}{W}
//! Creature — Human Soldier Scout, 1/1
//!
//! First strike
//! {W}: Target creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 4e3e1cf8817b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdvanceScout
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{W}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
