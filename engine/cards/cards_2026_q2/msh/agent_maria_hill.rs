// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent Maria Hill {W}
//! Legendary Creature — Human Spy Hero, 2/1
//!
//! Whenever Agent Maria Hill becomes tapped to pay a teamwork cost, put a +1/+1 counter on her and
//! draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentMariaHill
    .abilities(&[
        Ability::triggered(&Trigger::tapped_for_teamwork(vellum_card::Subject::This)).effect(
            &sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                draw(you(), 1),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Go Nuts! without teamwork takes one mode and leaves Agent Maria Hill alone",
    )
    .interaction(&[Card::GoNuts, Card::EliteVanguard])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[Card::Forest, Card::AgentMariaHill, Card::GrizzlyBears],
    )
    .hand(P0, &[Card::GoNuts])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::EliteVanguard])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::GoNuts),
        Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 0 }),
        Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Tapped {
            player: P0,
            card: Card::AgentMariaHill,
            count: 0,
        }),
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::AgentMariaHill,
            kind: CounterKind::PlusOne,
            count: 0,
        }),
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::GrizzlyBears,
            kind: CounterKind::PlusOne,
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P1,
            card: Card::EliteVanguard,
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Go Nuts!"),
            count: 1,
        }),
    ])];
}
