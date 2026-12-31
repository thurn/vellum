// Generated from the card store by `just card header`: notes go below the end marker.
//! Don't Move {3}{W}{W}
//! Sorcery
//!
//! Destroy all tapped creatures. Until your next turn, whenever a creature becomes tapped, destroy
//! it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::DontMove
        .abilities(&[
            Ability::spell().effect(&sequence(&[
                destroy(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Tapped,
                ]))),
                grant_trigger(1),
            ])),
            Ability::triggered(
                &const {
                    Trigger::becomes_tapped(vellum_card::Subject::A(Filter::Types(Types::CREATURE)))
                }
                .until(Duration::UntilYourNextTurn),
            )
            .effect(&destroy(that_card())),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Don't Move destroys Soulmender when it taps later that turn")
                .interaction(&[Card::Soulmender])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Soulmender,
                    ],
                )
                .hand(P0, &[Card::DontMove])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::DontMove),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::activate(P0, Card::Soulmender, 0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 21,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Soulmender"),
                        count: 1,
                    }),
                ]),
        ];
}
