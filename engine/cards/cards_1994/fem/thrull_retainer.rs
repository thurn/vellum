// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrull Retainer {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1.
//! Sacrifice this Aura: Regenerate enchanted creature.
// End of the generated card header.
// Provisional (unread 571f49ca1bdf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrullRetainer
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
