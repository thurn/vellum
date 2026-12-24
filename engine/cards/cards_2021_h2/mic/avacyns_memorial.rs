// Generated from the card store by `just card header`: notes go below the end marker.
//! Avacyn's Memorial {5}{W}{W}{W}
//! Legendary Artifact
//!
//! Indestructible
//! Other legendary permanents you control have indestructible.
// End of the generated card header.
// Provisional (unread 61708d5b6c09, rulings, ui): `just set debt` says what is left to settle.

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
