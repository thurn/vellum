// Generated from the card store by `just card header`: notes go below the end marker.
//! Coils of the Medusa {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/-1.
//! Sacrifice this Aura: Destroy all non-Wall creatures blocking enchanted creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoilsOfTheMedusa
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, -1)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&destroy(permanents(
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Wall)),
                Filter::InCombatWith(CombatSide::Blocking, &Objects::AttachedTo),
            ]),
        ))),
    ])
    .card();
