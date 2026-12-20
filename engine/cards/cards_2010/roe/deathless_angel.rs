// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathless Angel {4}{W}{W}
//! Creature — Angel, 5/7
//!
//! Flying
//! {W}{W}: Target creature gains indestructible until end of turn.
// End of the generated card header.
// Phase draft fa334b846c82: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
