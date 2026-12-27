// Generated from the card store by `just card header`: notes go below the end marker.
//! Ensoul Artifact {1}{U}
//! Enchantment — Aura
//!
//! Enchant artifact
//! Enchanted artifact is a creature with base power and toughness 5/5 in addition to its other
//! types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnsoulArtifact
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            ],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
