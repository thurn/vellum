// Generated from the card store by `just card header`: notes go below the end marker.
//! Sixth Sense {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever this creature deals combat damage to a player, you may draw a
//! card."
// End of the generated card header.
// Provisional (unread e0c36e9cc4b2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SixthSense
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
