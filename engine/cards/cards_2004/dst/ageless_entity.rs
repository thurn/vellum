// Generated from the card store by `just card header`: notes go below the end marker.
//! Ageless Entity {3}{G}{G}
//! Creature — Elemental, 4/4
//!
//! Whenever you gain life, put that many +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgelessEntity
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dosan's Oldest Chant's life puts six counters on Ageless Entity")
            .interaction(&[Card::DosansOldestChant])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::AgelessEntity,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::DosansOldestChant])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::DosansOldestChant),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 26,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::AgelessEntity,
                    kind: CounterKind::PlusOne,
                    count: 6,
                }),
            ]),
        Scenario::new("Child of Night's lifelink puts counters on Ageless Entity")
            .interaction(&[Card::ChildOfNight])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::AgelessEntity, Card::ChildOfNight])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, Card::ChildOfNight),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 22,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::AgelessEntity,
                    kind: CounterKind::PlusOne,
                    count: 2,
                }),
            ]),
    ];
}
