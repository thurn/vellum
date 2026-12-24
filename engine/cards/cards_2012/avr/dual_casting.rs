// Generated from the card store by `just card header`: notes go below the end marker.
//! Dual Casting {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{R}, {T}: Copy target instant or sorcery spell you control. You may
//! choose new targets for the copy."
// End of the generated card header.
// Provisional (unread f890f3a38a92, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DualCasting
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(
        &[Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
            ))
            .effect(&copy_spell(target()))],
    )
    .card();
