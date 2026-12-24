// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Privilege {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1.
//! Sacrifice a creature: Regenerate enchanted creature.
// End of the generated card header.
// Provisional (unread ce9d8c9b88ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkPrivilege
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
