// Generated from the card store by `just card header`: notes go below the end marker.
//! Syphon Sliver {2}{B}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control have lifelink. (Damage dealt by a Sliver creature you control also
//! causes you to gain that much life.)
// End of the generated card header.
// Provisional (unread f87003ed8ce5, rulings, ui): `just set debt` says what is left to settle.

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
