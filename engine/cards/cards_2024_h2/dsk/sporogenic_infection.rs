// Generated from the card store by `just card header`: notes go below the end marker.
//! Sporogenic Infection {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, target player sacrifices a creature of their choice other than enchanted
//! creature.
//! When enchanted creature is dealt damage, destroy it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_THE_ENCHANTED_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::OneOf(&Objects::AttachedTo)),
]);

pub static CARD: CardDef = Printed::SporogenicInfection
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS)
            .target(&const { TargetSpec::player() })
            .effect(&sacrifice_chosen(
                target_player(),
                NOT_THE_ENCHANTED_CREATURE,
                1,
            )),
        Ability::triggered(&Trigger::is_dealt_damage(
            vellum_card::Subject::AttachedTo,
            false,
        ))
        .effect(&destroy(Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
