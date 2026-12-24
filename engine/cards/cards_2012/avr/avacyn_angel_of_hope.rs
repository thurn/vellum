// Generated from the card store by `just card header`: notes go below the end marker.
//! Avacyn, Angel of Hope {5}{W}{W}{W}
//! Legendary Creature — Angel, 8/8
//!
//! Flying, vigilance, indestructible
//! Other permanents you control have indestructible.
// End of the generated card header.
// Provisional (unread fe699f10f169, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvacynAngelOfHope
    .keywords(
        Keywords::FLYING
            .union(Keywords::INDESTRUCTIBLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::Whose(&Players::You))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])
    .card();
