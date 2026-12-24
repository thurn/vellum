// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathless Angel {4}{W}{W}
//! Creature — Angel, 5/7
//!
//! Flying
//! {W}{W}: Target creature gains indestructible until end of turn.
// End of the generated card header.
// Provisional (unread fa334b846c82, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathlessAngel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{W}{W}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ))])
    .card();
