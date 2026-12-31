// Generated from the card store by `just card header`: notes go below the end marker.
//! Seizures {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature becomes tapped, this Aura deals 3 damage to that creature's
//! controller unless that player pays {3}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Seizures
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&unless_pays(
                &deal_damage_to(controller_of(that_card()), 3),
                controller_of(that_card()),
                mana("{3}"),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
