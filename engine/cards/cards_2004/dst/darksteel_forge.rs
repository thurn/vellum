// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Forge {9}
//! Artifact
//!
//! Artifacts you control have indestructible. (Effects that say "destroy" don't destroy them.
//! Artifact creatures with indestructible can't be destroyed by damage.)
// End of the generated card header.
// Provisional (unread 9e5028b990bd, rulings, ui): `just set debt` says what is left to settle.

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
