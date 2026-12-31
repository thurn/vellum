// Generated from the card store by `just card header`: notes go below the end marker.
//! Venarian Gold {X}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature and put X sleep counters on it.
//! Enchanted creature doesn't untap during its controller's untap step if it has a sleep counter on
//! it.
//! At the beginning of the upkeep of enchanted creature's controller, remove a sleep counter from
//! that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Objects;

pub static CARD: CardDef =
    Printed::VenarianGold
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            when_enters(&sequence(&[
                Effect::Tap(Objects::AttachedTo),
                Effect::AddCounters {
                    objects: Objects::AttachedTo,
                    kind: CounterKind::Sleep,
                    count: Amount::X,
                },
            ])),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::UntapInUntapStep(Objects::AttachedTo),
                when: When::Never,
            })
            .only_if(&Condition::Is(
                Objects::AttachedTo,
                Filter::WithCounter(Some(CounterKind::Sleep)),
            )),
            Ability::triggered(&Trigger::step_of_the_host(TurnStep::Upkeep)).effect(
                &remove_counters(Objects::TriggeredOn, CounterKind::Sleep, 1),
            ),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
