// Generated from the card store by `just card header`: notes go below the end marker.
//! Etched Host Doombringer {4}{B}
//! Creature — Phyrexian Demon, 3/5
//!
//! When this creature enters, choose one —
//! • Target opponent loses 2 life and you gain 2 life.
//! • Choose target battle. If an opponent protects it, remove three defense counters from it.
//! Otherwise, put three defense counters on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtchedHostDoombringer
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &sequence(&[lose_life(target_player(), 2), gain_life(you(), 2)]),
                &[TargetSpec::opponent()],
            ),
            Mode::new(
                &if_else(
                    Condition::Is(target(), Filter::ProtectedBy(&Players::EachOpponent)),
                    &remove_counters(target(), CounterKind::Defense, 3),
                    &add_counters(target(), CounterKind::Defense, 3),
                ),
                &[TargetSpec::permanent(Filter::Types(Types::BATTLE))],
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEMON: &str = Card::EtchedHostDoombringer;
    const SIEGE: &str = Card::InvasionOfErgamon;
    const LANDS: &[&str] = &[Card::Swamp; 5];

    pub const SCENARIOS: &[Scenario] = &[
        // Its controller's opponent protects a Siege.
        Scenario::new("a battle an opponent protects loses three defense counters")
            .interaction(&[SIEGE])
            .battlefield(P0, LANDS)
            .permanents(P0, &[Permanent::new(SIEGE)])
            .hand(P0, &[DEMON])
            .actions(&[
                ME.casts(DEMON),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.counters(SIEGE, CounterKind::Defense, 2),
            ]),
        Scenario::new("a battle you protect gets three defense counters")
            .interaction(&[SIEGE])
            .battlefield(P0, LANDS)
            .permanents(P1, &[Permanent::new(SIEGE)])
            .hand(P0, &[DEMON])
            .actions(&[
                ME.casts(DEMON),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                THEM.counters(SIEGE, CounterKind::Defense, 8),
            ]),
    ];
}
