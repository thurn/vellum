// Generated from the card store by `just card header`: notes go below the end marker.
//! Steal Artifact {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant artifact
//! You control enchanted artifact.
// End of the generated card header.
// Provisional (unread fc785101b298, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StealArtifact
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();
