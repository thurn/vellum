// Generated from the card store by `just card header`: notes go below the end marker.
//! Casting of Bones {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, draw three cards, then discard one of them.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastingOfBones
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[
            draw(you(), 3),
            choose_cards_among(you(), those(), 1),
            discard_cards(those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
