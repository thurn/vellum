// Generated from the card store by `just card header`: notes go below the end marker.
//! Venom {1}{G}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature blocks or becomes blocked by a non-Wall creature, destroy the other
//! creature at end of combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NON_WALL: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Subtype(Subtype::Wall)),
]);

pub static CARD: CardDef = Printed::Venom
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BlocksOrBecomesBlocked {
                        by: Some(&NON_WALL),
                    },
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&delay_with(2, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(Objects::Carried)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
