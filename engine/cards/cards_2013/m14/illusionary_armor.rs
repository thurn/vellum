// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusionary Armor {4}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +4/+4.
//! When enchanted creature becomes the target of a spell or ability, sacrifice this Aura.
// End of the generated card header.
// Provisional (unread be15b9c6accc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusionaryArmor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 4)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sacrifice(this())),
    ])
    .card();
