// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortal Wound {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature is dealt damage, destroy it.
// End of the generated card header.
// Provisional (unread 19848c05f417, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MortalWound
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::is_dealt_damage(
            vellum_card::Subject::AttachedTo,
            false,
        ))
        .effect(&destroy(that_card())),
    ])
    .card();
