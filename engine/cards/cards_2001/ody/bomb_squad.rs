// Generated from the card store by `just card header`: notes go below the end marker.
//! Bomb Squad {3}{R}
//! Creature — Dwarf, 1/1
//!
//! {T}: Put a fuse counter on target creature.
//! At the beginning of your upkeep, put a fuse counter on each creature with a fuse counter on it.
//! Whenever a creature has four or more fuse counters on it, remove all fuse counters from it and
//! destroy it. That creature deals 4 damage to its controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BombSquad
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::Fuse, 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                with_counter(CounterKind::Fuse),
            ])),
            CounterKind::Fuse,
            1,
        )),
        Ability::triggered(&Trigger::permanent_state(
            &Filter::Types(Types::CREATURE),
            &Condition::Compare(
                Amount::Counters(Objects::TriggeredOn, CounterKind::Fuse),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
        ))
        .effect(&sequence(&[
            Effect::Counters(CounterEffect::RemoveCounters {
                objects: Objects::TriggeredOn,
                kind: Some(CounterKind::Fuse),
                count: Amount::AllCounters(&Objects::TriggeredOn),
                up_to: false,
            }),
            destroy(Objects::TriggeredOn),
            damage_from(
                Objects::TriggeredOn,
                &Recipients::Players(Players::ControllerOf(Objects::TriggeredOn)),
                Amount::Fixed(4),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
