// Generated from the card store by `just card header`: notes go below the end marker.
//! Unable to Scream {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature loses all abilities and is a Toy artifact creature with base power and
//! toughness 0/2 in addition to its other types.
//! As long as enchanted creature is face down, it can't be turned face up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnableToScream
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(2)),
                Modification::AddSubtype(Subtype::Toy),
            ],
        }),
        Ability::rule_change(&ATTACHED_CANT_BE_TURNED_FACE_UP),
    ])
    .card();
