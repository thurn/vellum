// Generated from the card store by `just card header`: notes go below the end marker.
//! Primary Unimatrix Adjunct {3}{W}
//! Artifact Creature — Borg, 2/3
//!
//! Artifact creatures you control have double strike.
// End of the generated card header.
// Phase draft b5db039d481e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
