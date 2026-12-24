// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhox Pikemaster {2}{W}{W}
//! Creature — Rhino Soldier, 3/3
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! Other Soldier creatures you control have first strike.
// End of the generated card header.
// Provisional (unread 40708185a459, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhoxPikemaster
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Soldier),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
