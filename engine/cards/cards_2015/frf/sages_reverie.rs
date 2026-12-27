// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage's Reverie {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card for each Aura you control that's attached to a creature.
//! Enchanted creature gets +1/+1 for each Aura you control that's attached to a creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each Aura you control that's attached to a creature": whoever controls the creature.
const AURAS_ON_CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    Filter::Whose(&Players::You),
    Filter::AttachedTo(&permanents(Filter::Types(Types::CREATURE))),
])));

pub static CARD: CardDef = Printed::SagesReverie
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Draw {
            player: you(),
            count: AURAS_ON_CREATURES,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &AURAS_ON_CREATURES,
                &AURAS_ON_CREATURES,
            )],
        }),
    ])
    .card();
