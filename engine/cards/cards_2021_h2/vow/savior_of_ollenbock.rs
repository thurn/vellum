// Generated from the card store by `just card header`: notes go below the end marker.
//! Savior of Ollenbock {1}{W}{W}
//! Creature — Human Soldier, 1/2
//!
//! Training (Whenever this creature attacks with another creature with greater power, put a +1/+1
//! counter on this creature.)
//! Whenever this creature trains, exile up to one other target creature from the battlefield or
//! creature card from a graveyard.
//! When this creature leaves the battlefield, put the exiled cards onto the battlefield under their
//! owners' control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// If Savior of Ollenbock leaves before the ability of its training resolves, what that ability
/// exiles stays exiled: the two abilities are linked and resolve independently ([CR 607.2a]).
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
pub static CARD: CardDef = Printed::SaviorOfOllenbock
    .abilities(&[
        Ability::TRAINING,
        Ability::triggered(&Trigger::of(
            TriggerEvent::Trains,
            vellum_card::Subject::This,
        ))
        .target(
            &TargetSpec::up_to_one(
                TargetKind::PermanentOrGraveyardCard,
                Filter::Types(Types::CREATURE),
            )
            .other(),
        )
        .effect(&exile_linked(target())),
        when_leaves(&return_to_battlefield(exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAVIOR: &str = Card::SaviorOfOllenbock;
    const BEARS: &str = Prop::GreenCreature;
    const WOLF: &str = Prop::GreenWhiteCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Savior of Ollenbock trains, exiles a creature and gives it back")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[SAVIOR, BEARS])
            .battlefield(P1, &[WOLF, Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(SAVIOR),
                ME.attacks_with(BEARS),
                stack(1),
                Resolve,
                ME.pt(SAVIOR, 2, 3),
                ME.target_count(1),
                ME.targets(WOLF),
                Resolve,
                THEM.has(Zone::Exile, WOLF, 1),
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(SAVIOR),
                Resolve,
                THEM.controls(WOLF, 1),
            ]),
        // Its ruling: a creature trains when its training ability puts the counter on it, so a
        // counter that a spell puts there makes nothing trigger.
        Scenario::new("Savior of Ollenbock doesn't train as a spell puts a counter on it")
            .interaction(&[Card::Battlegrowth])
            .hand(P0, &[Card::Battlegrowth])
            .battlefield(P0, &[SAVIOR, Card::Forest])
            .battlefield(P1, &[WOLF])
            .actions(&[
                ME.casts(Card::Battlegrowth),
                ME.targets(SAVIOR),
                Resolve,
                ME.pt(SAVIOR, 2, 3),
                stack(0),
                THEM.controls(WOLF, 1),
            ]),
        Scenario::new("Murdering Savior of Ollenbock returns the card it exiled to its owner")
            .interaction(&[Card::Murder])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::SaviorOfOllenbock,
                    "Silvercoat Lion",
                ],
            )
            .hand(P0, &[Card::Murder])
            .library(P0, &[Card::Island; 20])
            .graveyard(P1, &["Grizzly Bears"])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, Card::SaviorOfOllenbock),
                Action::choose(P0, DecisionKind::Attacker, "Silvercoat Lion"),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Murder),
                Action::choose(P0, DecisionKind::Target, Card::SaviorOfOllenbock),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::SaviorOfOllenbock,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Silvercoat Lion",
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Grizzly Bears",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Murder),
                    count: 1,
                }),
            ]),
    ];
}
