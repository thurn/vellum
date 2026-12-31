// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpha Brawl {6}{R}{R}
//! Sorcery
//!
//! Target creature an opponent controls deals damage equal to its power to each other creature that
//! player controls, then each of those creatures deals damage equal to its power to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other creature that player controls".
const OTHERS: Objects = permanents_controlled_by(
    &Players::ControllerOf(target()),
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::OneOf(&target())),
    ]),
);

pub static CARD: CardDef = Printed::AlphaBrawl
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&sequence(&[
            damage_from(
                target(),
                &Recipients::Permanents(OTHERS),
                Amount::Power(target()),
            ),
            damage_from(
                OTHERS,
                &Recipients::Permanents(target()),
                Amount::Power(OTHERS),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Alpha Brawl has each other creature deal damage back to the first")
                .interaction(&[Card::AirElemental])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::AlphaBrawl])
                .library(P0, &[Card::Island; 20])
                .battlefield(
                    P1,
                    &[
                        Card::AirElemental,
                        Card::HornedTurtle,
                        Card::HornedTurtle,
                        Card::HornedTurtle,
                        Card::HornedTurtle,
                    ],
                )
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::AlphaBrawl),
                    Action::choose(P0, DecisionKind::Target, Card::AirElemental),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::AirElemental,
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::HornedTurtle,
                        count: 0,
                    }),
                ]),
        ];
}
