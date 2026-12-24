// Generated from the card store by `just card header`: notes go below the end marker.
//! Primary Unimatrix Adjunct {3}{W}
//! Artifact Creature — Borg, 2/3
//!
//! Artifact creatures you control have double strike.
// End of the generated card header.
// Provisional (unread b5db039d481e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimaryUnimatrixAdjunct
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
