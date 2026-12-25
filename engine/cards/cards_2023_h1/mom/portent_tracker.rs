// Generated from the card store by `just card header`: notes go below the end marker.
//! Portent Tracker {1}{G}
//! Creature — Satyr Scout, 1/1
//!
//! {T}: Untap target land.
//! {T}: Choose target battle. If an opponent protects it, remove a defense counter from it.
//! Otherwise, put a defense counter on it. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PortentTracker
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::permanent(Filter::Types(Types::LAND)))
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::permanent(Filter::Types(Types::BATTLE)))
            .effect(&if_else(
                Condition::Is(target(), Filter::ProtectedBy(&Players::EachOpponent)),
                &remove_counters(target(), CounterKind::Defense, 1),
                &add_counters(target(), CounterKind::Defense, 1),
            ))
            .as_a_sorcery(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRACKER: &str = Card::PortentTracker;
    const SIEGE: &str = Card::InvasionOfErgamon;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a battle an opponent protects loses a defense counter")
            .interaction(&[SIEGE])
            .battlefield(P0, &[TRACKER])
            .permanents(P0, &[Permanent::new(SIEGE)])
            .actions(&[
                ME.activates(TRACKER, 1),
                Resolve,
                ME.counters(SIEGE, CounterKind::Defense, 4),
            ]),
        Scenario::new("a battle you protect gets a defense counter")
            .interaction(&[SIEGE])
            .battlefield(P0, &[TRACKER])
            .permanents(P1, &[Permanent::new(SIEGE)])
            .actions(&[
                ME.activates(TRACKER, 1),
                Resolve,
                THEM.counters(SIEGE, CounterKind::Defense, 6),
            ]),
    ];
}
