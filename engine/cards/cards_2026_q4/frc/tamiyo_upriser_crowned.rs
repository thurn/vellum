// Generated from the card store by `just card header`: notes go below the end marker.
//! Tamiyo, Upriser Crowned {4}{R}{W}
//! Legendary Creature — Moonfolk Warrior, 3/5
//!
//! Flying, double strike, haste
//! When Tamiyo enters, you become the monarch.
//! Whenever one or more creatures deal combat damage to you while you're the monarch, tap those
//! creatures and put a stun counter on each of them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOU_ARE_MONARCH: Condition = Condition::Holds(Players::You, PlayerDesignation::Monarch);

static HITS_YOU: Trigger = Trigger::combat_damage_batch(creature(), Players::You);

pub static CARD: CardDef = Printed::TamiyoUpriserCrowned
    .keywords(
        Keywords::DOUBLE_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::HASTE),
    )
    .abilities(&[
        when_enters(&become_monarch(you())),
        HITS_YOU.while_(&YOU_ARE_MONARCH).effect(&sequence(&[
            Effect::Tap(Objects::Carried),
            Effect::AddCounters {
                objects: Objects::Carried,
                kind: CounterKind::Stun,
                count: Amount::Fixed(1),
            },
        ])),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tamiyo taps and stuns every creature that hit the monarch")
                .hand(P0, &[Card::TamiyoUpriserCrowned])
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .battlefield(P1, &[Prop::Vanilla, Prop::Vanilla])
                .library(
                    P0,
                    &[Card::Island, Card::Island, Card::Island, Card::Island],
                )
                .library(
                    P1,
                    &[Card::Island, Card::Island, Card::Island, Card::Island],
                )
                .actions(&[
                    ME.casts(Card::TamiyoUpriserCrowned),
                    Resolve,
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.passes(),
                    THEM.attacks_with(Prop::Vanilla),
                    THEM.attacks_with(Prop::Vanilla),
                    ME.answers(DecisionKind::Blocker, Pick::Done),
                    ME.chooses(DecisionKind::TriggerOrder, Card::TamiyoUpriserCrowned),
                    ME.answers(
                        DecisionKind::TriggerOrder,
                        Pick::Trigger {
                            card: "The Monarch",
                            ability: 1,
                        },
                    ),
                    advance_to(2, TurnStep::PostcombatMain),
                    advance_to(3, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(4, TurnStep::Upkeep),
                    THEM.tapped(Prop::Vanilla, 2),
                ]),
        ];
}
