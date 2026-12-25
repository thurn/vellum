// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Lens {2}
//! Artifact
//!
//! All permanents are colorless.
// End of the generated card header.
// Provisional (unread 7977e2df0a6c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranLens
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[])),
        condition: None,
        modifications: &[Modification::SetColors(Colors::NONE)],
    })])
    .card();
