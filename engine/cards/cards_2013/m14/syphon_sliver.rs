// Generated from the card store by `just card header`: notes go below the end marker.
//! Syphon Sliver {2}{B}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control have lifelink. (Damage dealt by a Sliver creature you control also
//! causes you to gain that much life.)
// End of the generated card header.
// Phase draft f87003ed8ce5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyphonSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
    })])
    .card();
