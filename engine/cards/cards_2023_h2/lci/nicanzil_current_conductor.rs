// Generated from the card store by `just card header`: notes go below the end marker.
//! Nicanzil, Current Conductor {G}{U}
//! Legendary Creature — Merfolk Scout, 2/3
//!
//! Whenever a creature you control explores a land card, you may put a land card from your hand
//! onto the battlefield tapped.
//! Whenever a creature you control explores a nonland card, put a +1/+1 counter on Nicanzil.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NicanzilCurrentConductor
    .abilities(&[
        Ability::triggered(&Trigger::explores_land(vellum_card::Subject::A(
            creature_you_control(),
        )))
        .effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ])),
        Ability::triggered(&Trigger::explores_nonland(vellum_card::Subject::A(
            creature_you_control(),
        )))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Exploring with an empty library still triggers explore abilities")
                .interaction(&["Merfolk Branchwalker", "Wildgrowth Walker"])
                .seed(0)
                .battlefield(
                    P0,
                    &[
                        "Wildgrowth Walker",
                        "Nicanzil, Current Conductor",
                        "Forest",
                        "Forest",
                    ],
                )
                .library(P0, &[])
                .hand(P0, &["Merfolk Branchwalker"])
                .actions(&[
                    Action::cast(P0, "Merfolk Branchwalker"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Merfolk Branchwalker",
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Wildgrowth Walker",
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Nicanzil, Current Conductor",
                        kind: CounterKind::PlusOne,
                        count: 0,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 23,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 0,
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
