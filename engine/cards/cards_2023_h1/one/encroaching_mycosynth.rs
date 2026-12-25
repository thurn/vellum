// Generated from the card store by `just card header`: notes go below the end marker.
//! Encroaching Mycosynth {3}{U}
//! Artifact
//!
//! Nonland permanents you control are artifacts in addition to their other types. The same is true
//! for permanent spells you control and nonland permanent cards you own that aren't on the
//! battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EncroachingMycosynth
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(Filter::All(&[
            Filter::Types(Types::PERMANENT),
            nonland(),
            yours(),
        ])),
        condition: None,
        modifications: &[Modification::AddTypes(Types::ARTIFACT)],
    })])
    .card();
