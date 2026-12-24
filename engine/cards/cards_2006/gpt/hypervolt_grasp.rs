// Generated from the card store by `just card header`: notes go below the end marker.
//! Hypervolt Grasp {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: This creature deals 1 damage to any target."
//! {1}{U}: Return this Aura to its owner's hand.
// End of the generated card header.
// Provisional (unread 5bbe5bbc7349, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HypervoltGrasp
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&return_to_hand(this())),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
