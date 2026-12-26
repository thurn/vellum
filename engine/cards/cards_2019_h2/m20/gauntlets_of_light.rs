// Generated from the card store by `just card header`: notes go below the end marker.
//! Gauntlets of Light {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +0/+2 and assigns combat damage equal to its toughness rather than its
//! power.
//! Enchanted creature has "{2}{W}: Untap this creature."
// End of the generated card header.
// Provisional (unread 980f128987da, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GauntletsOfLight
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
        Ability::rule_change(&assigns_combat_damage(
            Objects::AttachedTo,
            Assigns::Toughness,
        ))
        .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::And]),
        Wording::of(2).joined(&[Join::And]),
    ])
    .grants(&[Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&Effect::Untap(this()))])
    .card();
