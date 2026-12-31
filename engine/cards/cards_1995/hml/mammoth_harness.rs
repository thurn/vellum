// Generated from the card store by `just card header`: notes go below the end marker.
//! Mammoth Harness {3}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature loses flying.
//! Whenever enchanted creature blocks or becomes blocked by a creature, the other creature gains
//! first strike until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MammothHarness
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::LoseKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BlocksOrBecomesBlocked {
                        by: Some(&Filter::Types(Types::CREATURE)),
                    },
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
