// Generated from the card store by `just card header`: notes go below the end marker.
//! Mire Blight {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature is dealt damage, destroy it.
// End of the generated card header.
// Provisional (unread 15d4d2f2b575, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MireBlight
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::is_dealt_damage(
            vellum_card::Subject::AttachedTo,
            false,
        ))
        .effect(&destroy(that_card())),
    ])
    .card();
