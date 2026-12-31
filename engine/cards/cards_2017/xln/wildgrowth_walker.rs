// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildgrowth Walker {1}{G}
//! Creature — Elemental, 1/3
//!
//! Whenever a creature you control explores, put a +1/+1 counter on this creature and you gain 3
//! life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildgrowthWalker
    .abilities(&[
        Ability::triggered(&Trigger::explores(vellum_card::Subject::A(
            creature_you_control(),
        )))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            gain_life(you(), 3),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Exploring a land still triggers Wildgrowth Walker")
                .interaction(&["Merfolk Branchwalker", "Quicksand"])
                .seed(0)
                .battlefield(P0, &["Wildgrowth Walker", "Forest", "Forest"])
                .hand(P0, &["Merfolk Branchwalker"])
                .library(P0, &["Quicksand"])
                .actions(&[
                    Action::cast(P0, "Merfolk Branchwalker"),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Merfolk Branchwalker",
                        kind: CounterKind::PlusOne,
                        count: 0,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Wildgrowth Walker",
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 23,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: Some("Quicksand"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Library,
                        card: None,
                        count: 0,
                    }),
                ]),
        ];
}
