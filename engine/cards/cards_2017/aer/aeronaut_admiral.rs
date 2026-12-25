// Generated from the card store by `just card header`: notes go below the end marker.
//! Aeronaut Admiral {3}{W}
//! Creature — Human Pilot, 3/1
//!
//! Flying
//! Vehicles you control have flying.
// End of the generated card header.
// Provisional (unread c6546e28462f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AeronautAdmiral
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Vehicle),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
