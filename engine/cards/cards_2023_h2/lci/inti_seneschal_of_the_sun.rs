// Generated from the card store by `just card header`: notes go below the end marker.
//! Inti, Seneschal of the Sun {1}{R}
//! Legendary Creature — Human Knight, 2/2
//!
//! Whenever you attack, you may discard a card. When you do, put a +1/+1 counter on target
//! attacking creature. It gains trample until end of turn.
//! Whenever you discard one or more cards, exile the top card of your library. You may play that
//! card until your next end step.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntiSeneschalOfTheSun
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Attacking,
            ])))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::triggered(&Trigger::discards(Players::You).batched()).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::UntilYourNextEndStep,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INTI: &str = Card::IntiSeneschalOfTheSun;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "attacking and discarding puts a counter on target attacker and exiles a card playable in main phase 2",
        )
        .battlefield(P0, &[INTI, Prop::Vanilla, Card::Forest, Card::Forest])
        .hand(P0, &[Card::Mountain])
        .library(P0, &[Prop::GreenCreature, Card::Island, Card::Island])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(INTI),
            ME.done_attacking(),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve, // Attack trigger resolves: choose to discard Mountain.
            ME.yes(),
            // Now both the reflexive trigger and the discard trigger are on the stack.
            ME.chooses(DecisionKind::TriggerOrder, INTI),
            Resolve, // Resolve top trigger (discard trigger or reflexive trigger).
            Resolve,
            ME.pt(INTI, 3, 3),
            ME.has(Zone::Exile, Prop::GreenCreature, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(Prop::GreenCreature),
            Resolve,
            ME.controls(Prop::GreenCreature, 1),
        ]),
        Scenario::new("the exiled creature is available in the second main phase")
            .battlefield(P0, &[INTI, Card::Forest, Card::Forest])
            .hand(P0, &[Card::Mountain])
            .library(P0, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(INTI),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                ME.yes(),
                ME.chooses(DecisionKind::TriggerOrder, INTI),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Exile, Prop::GreenCreature, 1),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: Prop::GreenCreature,
                    available: true,
                }),
            ]),
        Scenario::new("declining the discard creates no reflexive trigger")
            .battlefield(P0, &[INTI])
            .hand(P0, &[Card::Mountain])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(INTI),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                ME.no(),
                stack(0),
                ME.pt(INTI, 2, 2),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("exiled land can't be played during the end step")
            .battlefield(P0, &[INTI])
            .hand(P0, &[Card::Mountain])
            .library(P0, &[Card::Forest, Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(INTI),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                ME.yes(),
                ME.chooses(DecisionKind::TriggerOrder, INTI),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::End),
                // Only passing: a land can only be played in a main phase.
                ME.deciding(DecisionKind::Priority, 1),
            ]),
        Scenario::new("the trample from Inti's counter trigger is gone on a later turn")
            .battlefield(P0, &[INTI, Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Card::Mountain])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                ME.yes(),
                ME.chooses(DecisionKind::TriggerOrder, INTI),
                Resolve,
                Resolve,
                ME.pt(Prop::Vanilla, 3, 2),
                ME.passes(),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                advance_to(3, TurnStep::DeclareAttackers),
                Resolve,
                ME.no(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(3, TurnStep::EndOfCombat),
                THEM.life(17),
            ]),
    ];
}
