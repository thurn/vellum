// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Forge {9}
//! Artifact
//!
//! Artifacts you control have indestructible. (Effects that say "destroy" don't destroy them.
//! Artifact creatures with indestructible can't be destroyed by damage.)
// End of the generated card header.
// Phase draft 9e5028b990bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelForge
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])
    .card();
