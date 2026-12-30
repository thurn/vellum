// Generated from the card store by `just card header`: notes go below the end marker.
//! Private Research {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, you may put a page counter on this Aura.
//! When enchanted creature dies, draw a card for each page counter on this Aura.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrivateResearch
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Page, 1))),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::Counters(Objects::This, CounterKind::Page),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
