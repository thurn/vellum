// Generated from the card store by `just card header`: notes go below the end marker.
//! Animal Sanctuary
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Put a +1/+1 counter on target Bird, Cat, Dog, Goat, Ox, or Snake.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnimalSanctuary
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Bird),
                    Filter::Subtype(Subtype::Cat),
                    Filter::Subtype(Subtype::Dog),
                    Filter::Subtype(Subtype::Goat),
                    Filter::Subtype(Subtype::Ox),
                    Filter::Subtype(Subtype::Snake),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Animal Sanctuary puts a counter on a Bird")
            .interaction(&[Card::BirdsOfParadise])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::AnimalSanctuary,
                    Card::Plains,
                    Card::Plains,
                    Card::BirdsOfParadise,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::AnimalSanctuary, 1),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::BirdsOfParadise,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
        Scenario::new("Animal Sanctuary puts a counter on a Cat")
            .interaction(&[Card::AjanisPridemate])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::AnimalSanctuary,
                    Card::Plains,
                    Card::Plains,
                    Card::AjanisPridemate,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::AnimalSanctuary, 1),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::AjanisPridemate,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
        Scenario::new("Animal Sanctuary puts a counter on a Dog")
            .interaction(&[Card::WildMongrel])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::AnimalSanctuary,
                    Card::Plains,
                    Card::Plains,
                    Card::WildMongrel,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::AnimalSanctuary, 1),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::WildMongrel,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
        Scenario::new("Animal Sanctuary puts a counter on a Goat")
            .interaction(&["Mountain Goat"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::AnimalSanctuary,
                    Card::Plains,
                    Card::Plains,
                    "Mountain Goat",
                ],
            )
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::AnimalSanctuary, 1),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Mountain Goat",
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
        Scenario::new("Animal Sanctuary puts a counter on a Snake")
            .interaction(&["Anaconda"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::AnimalSanctuary,
                    Card::Plains,
                    Card::Plains,
                    "Anaconda",
                ],
            )
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::AnimalSanctuary, 1),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Anaconda",
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
    ];
}
