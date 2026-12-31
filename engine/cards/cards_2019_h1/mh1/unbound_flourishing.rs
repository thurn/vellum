// Generated from the card store by `just card header`: notes go below the end marker.
//! Unbound Flourishing {2}{G}
//! Enchantment
//!
//! Whenever you cast a permanent spell with a mana cost that contains {X}, double the value of X.
//! Whenever you cast an instant or sorcery spell or activate an ability, if that spell's mana cost
//! or that ability's activation cost contains {X}, copy that spell or ability. You may choose new
//! targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A mana ability with {X} in its cost, which only Wizard's Rockets has, is activated too, but
/// doesn't trigger this yet.
const ACTIVATES: Trigger = Trigger::activates(Players::You);

pub static CARD: CardDef = Printed::UnboundFlourishing
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::casts(
                    Players::You,
                    Filter::All(&[Filter::Types(Types::PERMANENT), Filter::ManaCostHasX]),
                )
            },
        )
        .effect(&double_x(Objects::TriggeredOn)),
        Ability::triggered(
            &const { Trigger::casts(Players::You, instant_or_sorcery()).also(&ACTIVATES) },
        )
        .only_if(&Condition::ActivationCostHasX)
        .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an X ability is copied")
            .interaction(&["Helix Pinnacle"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Unbound Flourishing",
                    "Helix Pinnacle",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                ],
            )
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Helix Pinnacle",
                    kind: CounterKind::Tower,
                    count: 0,
                }),
                Action::activate(P0, "Helix Pinnacle", 0),
                Action::answer(P0, DecisionKind::X, Pick::Number { n: 3 }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Helix Pinnacle",
                    kind: CounterKind::Tower,
                    count: 6,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
            ]),
        Scenario::new("X in an additional cost is not doubled")
            .interaction(&["Bond of Agony"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &["Unbound Flourishing", "Swamp", "Swamp", "Swamp", "Swamp"],
            )
            .hand(P0, &["Bond of Agony"])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "Bond of Agony"),
                Action::answer(P0, DecisionKind::X, Pick::Number { n: 3 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 17,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 14,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
            ]),
        Scenario::new("Unbound Flourishing doubles the X of Wan Shi Tong, Librarian")
            .interaction(&[Card::WanShiTongLibrarian])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::UnboundFlourishing,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::WanShiTongLibrarian])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::WanShiTongLibrarian),
                Action::answer(P0, DecisionKind::X, Pick::Number { n: 2 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::WanShiTongLibrarian,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::WanShiTongLibrarian,
                    token: false,
                    power: 5,
                    toughness: 5,
                }),
            ]),
    ];
}
