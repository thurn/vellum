// Generated from the card store by `just card header`: notes go below the end marker.
//! Zamriel, Seraph of Steel {2}{W}{W}
//! Legendary Creature — Angel, 3/4
//!
//! Flying
//! During your turn, equipped creatures you control have indestructible.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZamrielSeraphOfSteel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[creature(), yours(), Filter::Equipped])),
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])
    .card();
