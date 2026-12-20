// Generated from the card store by `just card header`: notes go below the end marker.
//! Harbinger of the Seas {1}{U}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! Nonbasic lands are Islands.
// End of the generated card header.
// Phase draft a65ed49f6c61: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarbingerOfTheSeas
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
        ])),
        condition: None,
        modifications: &[Modification::SetLandTypes(BasicLandTypes::ISLAND)],
    })])
    .card();
