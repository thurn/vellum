// Generated from the card store by `just card header`: notes go below the end marker.
//! Fracturing Gust {2}{G/W}{G/W}{G/W}
//! Instant
//!
//! Destroy all artifacts and enchantments. You gain 2 life for each permanent destroyed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FracturingGust
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]))),
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(2, &Amount::DestroyedThisWay),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Fracturing Gust destroys Witch Hunt and gains 2 life for it")
            .interaction(&[Card::WitchHunt])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &[Card::Forest; 5])
            .hand(P0, &[Card::FracturingGust])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::WitchHunt])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::FracturingGust),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::FracturingGust),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::WitchHunt),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 22,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
            ]),
        Scenario::new("Guardian Automaton's death trigger adds to the life Fracturing Gust gains")
            .interaction(&[Card::GuardianAutomaton])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::GuardianAutomaton,
                ],
            )
            .hand(P0, &[Card::FracturingGust])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::FracturingGust),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::FracturingGust),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::GuardianAutomaton),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 25,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
            ]),
        Scenario::new("Fracturing Gust gains no life for a Darksteel Gargoyle that survives it")
            .interaction(&[Card::DarksteelGargoyle])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &[Card::Forest; 5])
            .hand(P0, &[Card::FracturingGust])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::DarksteelGargoyle])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::FracturingGust),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::FracturingGust),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::DarksteelGargoyle,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
            ]),
        Scenario::new("Fracturing Gust counts permanents that Rest in Peace sends to exile")
            .interaction(&[Card::RestInPeace])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &[Card::Forest; 5])
            .hand(P0, &[Card::FracturingGust])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Ornithopter, Card::RestInPeace])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::FracturingGust),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::FracturingGust),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::Ornithopter),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::Ornithopter),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 24,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
            ]),
    ];
}
