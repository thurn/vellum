// Generated from the card store by `just card header`: notes go below the end marker.
//! Daredevil Dragster {3}
//! Artifact — Vehicle, 4/4
//!
//! At end of combat, if this Vehicle attacked or blocked this combat, put a velocity counter on it.
//! Then if it has two or more velocity counters on it, sacrifice it and draw two cards.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaredevilDragster
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer))
            .only_if(&Condition::AttackedOrBlockedThisCombat(this()))
            .effect(&sequence(&[
                Effect::AddCounters {
                    objects: this(),
                    kind: CounterKind::Velocity,
                    count: Amount::Fixed(1),
                },
                if_then(
                    Condition::Compare(
                        Amount::Counters(this(), CounterKind::Velocity),
                        Comparison::AtLeast,
                        Amount::Fixed(2),
                    ),
                    &sequence(&[sacrifice(this()), draw(you(), 2)]),
                ),
            ])),
        Ability::crew(2),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen, Join::And])
        .refers(&[(0, Reference::Name), (1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAR: &str = Card::DaredevilDragster;
    const BEAR: &str = Card::GrizzlyBears;
    const LAND: &str = Card::Plains;
    const CREW: &str = Card::BalthierAndFran;
    const BLINK: &str = Card::MomentaryBlink;
    const CHANGE: &str = Card::SwiftReconfiguration;
    const ENGINE: &str = Card::LithoformEngine;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Losing creature status leaves the declaration intact")
            .interaction(&[CHANGE])
            .battlefield(P0, &[CAR, BEAR, LAND])
            .hand(P0, &[CHANGE])
            .actions(&[
                ME.activates(CAR, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAR),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.casts(CHANGE),
                ME.targets(CAR),
                Resolve,
                ME.attacking(CAR, 0),
                advance_to(1, TurnStep::EndOfCombat),
                stack(1),
                Resolve,
                ME.counters(CAR, CounterKind::Velocity, 1),
            ]),
        Scenario::new("The returned Vehicle did not attack")
            .interaction(&[BLINK])
            .battlefield(P0, &[CAR, BEAR, LAND, LAND])
            .hand(P0, &[BLINK])
            .actions(&[
                ME.activates(CAR, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAR),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.casts(BLINK),
                ME.targets(CAR),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(CAR, 1),
                ME.counters(CAR, CounterKind::Velocity, 0),
            ]),
        Scenario::new("An extra combat without a declaration adds no second counter")
            .interaction(&[CREW])
            .battlefield(
                P0,
                &[CAR, CREW, Card::Mountain, Card::Mountain, Card::Forest],
            )
            .actions(&[
                ME.activates(CAR, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAR),
                Resolve,
                ME.yes(),
                advance_to(1, TurnStep::EndOfCombat),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.counters(CAR, CounterKind::Velocity, 1),
            ]),
        Scenario::new("Two resolutions each count the velocity counters after adding one")
            .interaction(&[ENGINE])
            .battlefield(P0, &[CAR, BEAR, LAND, LAND, ENGINE])
            .library(P0, &[LAND, LAND, LAND])
            .actions(&[
                ME.activates(CAR, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAR),
                advance_to(1, TurnStep::EndOfCombat),
                ME.activates(ENGINE, 0),
                Resolve,
                stack(2),
                Resolve,
                ME.counters(CAR, CounterKind::Velocity, 1),
                Resolve,
                ME.has(Zone::Graveyard, CAR, 1),
                ME.has(Zone::Hand, LAND, 2),
            ]),
    ];
}
