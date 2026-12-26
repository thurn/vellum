// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavamancer's Skill {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: This creature deals 1 damage to target creature."
//! As long as enchanted creature is a Wizard, it has "{T}: This creature deals 2 damage to target
//! creature."
// End of the generated card header.
// Provisional (unread a8f880740dd9, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavamancersSkill
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Subtype(Subtype::Wizard),
            )),
            modifications: &[Modification::grant(1)],
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .grants(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
