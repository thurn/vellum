// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent of Atlas {1}{W}
//! Creature — Human Spy Hero, 2/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread 6b61e0e3b65f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentOfAtlas
    .abilities(&[Ability::prowess()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Heroic Return is cheaper after an attack and counters a returned Hero")
                .interaction(&["Heroic Return"])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Plains", "Plains", "Plains", "Plains"])
                .hand(P0, &["Heroic Return"])
                .graveyard(P0, &["Agent of Atlas"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .battlefield(P1, &["Grizzly Bears"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::pass(P1),
                    Action::choose(P1, DecisionKind::Attacker, "Grizzly Bears"),
                    Action::pass(P0),
                    Action::cast(P0, "Heroic Return"),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Agent of Atlas",
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Agent of Atlas",
                        kind: CounterKind::PlusOne,
                        count: 2,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: "Plains",
                        count: 4,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: "Plains",
                        count: 0,
                    }),
                ]),
        ];
}
