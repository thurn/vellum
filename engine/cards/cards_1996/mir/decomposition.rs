// Generated from the card store by `just card header`: notes go below the end marker.
//! Decomposition {1}{G}
//! Enchantment — Aura
//!
//! Enchant black creature
//! Enchanted creature has "Cumulative upkeep—Pay 1 life." (At the beginning of its controller's
//! upkeep, that player puts an age counter on it, then sacrifices it unless they pay its upkeep
//! cost for each age counter on it.)
//! When enchanted creature dies, its controller loses 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Decomposition
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::BLACK),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&lose_life(Players::ControllerOf(Objects::TriggeredOn), 2)),
    ])
    .grants(&[Ability::cumulative_upkeep(Cost::of_parts(&[
        CostPart::Life(1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
