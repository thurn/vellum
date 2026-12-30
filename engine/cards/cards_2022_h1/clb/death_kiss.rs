// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Kiss {5}{R}
//! Creature — Beholder, 5/5
//!
//! Whenever a creature an opponent controls attacks one of your opponents, double its power until
//! end of turn.
//! {X}{X}{R}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it
//! becomes monstrous.)
//! When this creature becomes monstrous, goad up to X target creatures your opponents control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature an opponent controls."
const THEIR_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::DeathKiss
    .abilities(&[
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Attacks,
                vellum_card::Subject::A(THEIR_CREATURE),
            )
            .attacking(Players::EachOpponent),
        )
        .effect(&modify(
            Objects::TriggeredOn,
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: false,
            }],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{X}{X}{R}"))).effect(&Effect::Monstrosity(Amount::X)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS)
            .target(&TargetSpec::up_to_x(TargetKind::Permanent, THEIR_CREATURE))
            .effect(&goad(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KISS: &str = Card::DeathKiss;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("An attack on another opponent doubles the attacker's power")
            .seats(3)
            .battlefield(P0, &[KISS])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P1, &[Card::Swamp; 2])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                Player(P1).passes(),
                Player(P1).attacks_with(Prop::Vanilla),
                Player(P1).answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                Resolve,
                Player(P1).pt(Prop::Vanilla, 4, 1),
            ]),
        Scenario::new("An attack on an opponent's planeswalker doubles nothing")
            .seats(3)
            .battlefield(P0, &[KISS])
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P2, &[Prop::Planeswalker])
            .library(P1, &[Card::Swamp; 2])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                Player(P1).passes(),
                Player(P1).attacks_with(Prop::Vanilla),
                Player(P1).chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                stack(0),
                Player(P1).pt(Prop::Vanilla, 2, 1),
            ]),
    ];
}
