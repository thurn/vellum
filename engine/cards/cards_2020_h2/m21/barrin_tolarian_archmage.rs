// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrin, Tolarian Archmage {1}{U}{U}
//! Legendary Creature — Human Wizard, 2/2
//!
//! When Barrin enters, return up to one other target creature or planeswalker to its owner's hand.
//! At the beginning of your end step, if a permanent was put into your hand from the battlefield
//! this turn, draw a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrinTolarianArchmage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                )
                .other(),
            )
            .effect(&return_to_hand(target())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::ZoneMoves(ZoneMoves::put_into_hand(&Filter::Any)),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Barrin returns your own planeswalker and you draw at your end step")
                .interaction(&[Card::BasriKet])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[Card::Island, Card::Island, Card::Island, Card::BasriKet],
                )
                .hand(P0, &[Card::BarrinTolarianArchmage])
                .library(
                    P0,
                    &[
                        Card::Forest,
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
                    Action::cast(P0, Card::BarrinTolarianArchmage),
                    Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 2,
                    }),
                ]),
        ];
}
