// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Curator {1}{W}
//! Creature — Angel Spirit, 1/1
//!
//! Flying, protection from artifacts
// End of the generated card header.
// Phase draft 04605547e123: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicCurator
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            SourceClass::Artifacts,
        ))],
    })])
    .card();
