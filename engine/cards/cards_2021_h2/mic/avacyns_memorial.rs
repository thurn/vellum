// Generated from the card store by `just card header`: notes go below the end marker.
//! Avacyn's Memorial {5}{W}{W}{W}
//! Legendary Artifact
//!
//! Indestructible
//! Other legendary permanents you control have indestructible.
// End of the generated card header.
// Phase draft 61708d5b6c09: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvacynsMemorial
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Supertypes(Supertypes::LEGENDARY),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])
    .card();
