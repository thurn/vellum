// Generated from the card store by `just card header`: notes go below the end marker.
//! Curator of Sun's Creation {3}{R}
//! Creature — Human Artificer, 3/3
//!
//! Whenever you discover, discover again for the same value. This ability triggers only once each
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CuratorOfSunsCreation
    .abilities(&[Ability::triggered(&Trigger::discovers(you()))
        .effect(&discover(Amount::Carried))
        .triggers_once_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Curator of Sun's Creation discovers again when Carnosaur discovers")
                .interaction(&[Card::TrumpetingCarnosaur, Card::GraveTitan])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(
                    P0,
                    &[
                        Card::CuratorOfSunsCreation,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::TrumpetingCarnosaur])
                .library(
                    P0,
                    &[
                        Card::GraveTitan,
                        Card::GrizzlyBears,
                        Card::GraveTitan,
                        Card::GrizzlyBears,
                        Card::GrizzlyBears,
                        Card::GrizzlyBears,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::TrumpetingCarnosaur),
                    Action::answer(
                        P0,
                        DecisionKind::CastOffer,
                        Pick::Cast {
                            card: Card::GrizzlyBears,
                            face: FaceIx::FRONT,
                            costs: Castings::NONE,
                        },
                    ),
                    Action::answer(
                        P0,
                        DecisionKind::CastOffer,
                        Pick::Cast {
                            card: Card::GrizzlyBears,
                            face: FaceIx::FRONT,
                            costs: Castings::NONE,
                        },
                    ),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::GrizzlyBears,
                        count: 2,
                    }),
                ]),
        ];
}
