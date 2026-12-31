// Generated from the card store by `just card header`: notes go below the end marker.
//! Satoru, the Infiltrator {U}{B}
//! Legendary Creature — Human Ninja Rogue, 2/3
//!
//! Menace
//! Whenever Satoru and/or one or more other nontoken creatures you control enter, if none of them
//! were cast or no mana was spent to cast them, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::SatoruTheInfiltrator
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(
        &Trigger::of(
            TriggerEvent::Enters,
            Subject::ThisOr(Filter::All(&[
                Filter::Not(&Filter::Token),
                creature(),
                yours(),
            ])),
        )
        .batched(),
    )
    .only_if(&Condition::Compare(
        Amount::Paid(PaidAmount::ManaSpentOnEntrants),
        Comparison::Equal,
        Amount::Fixed(0),
    ))
    .effect(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Satoru draws when a blinked Freestrider Commando returns uncast")
            .interaction(&[Card::Savannah, Card::FreestriderCommando, Card::Ephemerate])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::SatoruTheInfiltrator,
                    Card::Savannah,
                    Card::Savannah,
                    Card::Savannah,
                    Card::Savannah,
                ],
            )
            .hand(P0, &[Card::FreestriderCommando, Card::Ephemerate])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::FreestriderCommando),
                Action::pass(P0),
                Action::cast(P0, Card::Ephemerate),
                Action::choose(P0, DecisionKind::Target, Card::FreestriderCommando),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::FreestriderCommando,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
        Scenario::new("a token copy of Satoru draws because no mana was spent on it")
            .interaction(&[Card::TropicalIsland, Card::DoubleMajor])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::TropicalIsland,
                    Card::TropicalIsland,
                    Card::TropicalIsland,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::SatoruTheInfiltrator, Card::DoubleMajor])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::SatoruTheInfiltrator),
                Action::cast(P0, Card::DoubleMajor),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::SatoruTheInfiltrator,
                    count: 2,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
        Scenario::new("Satoru does not draw when mana was spent to cast it")
            .interaction(&[Card::UndergroundSea])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::UndergroundSea, Card::UndergroundSea])
            .hand(P0, &[Card::SatoruTheInfiltrator])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::SatoruTheInfiltrator),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::SatoruTheInfiltrator,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 0,
                }),
            ]),
        Scenario::new("Satoru draws one card for creatures Storm of Souls returns together")
            .interaction(&[Card::StormOfSouls, Card::FreestriderCommando])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::SatoruTheInfiltrator,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::StormOfSouls])
            .graveyard(
                P0,
                &[
                    Card::FreestriderCommando,
                    Card::FreestriderCommando,
                    Card::FreestriderCommando,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::StormOfSouls),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::FreestriderCommando,
                    count: 3,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
        Scenario::new("Satoru draws once when Living Death returns it with others")
            .interaction(&[Card::LivingDeath, Card::FreestriderCommando])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::LivingDeath])
            .graveyard(
                P0,
                &[
                    Card::SatoruTheInfiltrator,
                    Card::FreestriderCommando,
                    Card::FreestriderCommando,
                    Card::FreestriderCommando,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::LivingDeath),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::FreestriderCommando,
                    count: 3,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::SatoruTheInfiltrator,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
    ];
}
