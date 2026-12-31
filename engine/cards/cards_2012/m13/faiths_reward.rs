// Generated from the card store by `just card header`: notes go below the end marker.
//! Faith's Reward {3}{W}
//! Instant
//!
//! Return to the battlefield all permanent cards in your graveyard that were put there from the
//! battlefield this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaithsReward
    .abilities(&[Ability::spell().effect(&return_to_battlefield(cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::All(&[
            Filter::Types(Types::PERMANENT),
            Filter::PutIntoGraveyardThisTurn {
                from: Some(Zone::Battlefield),
            },
        ]),
    )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Faith's Reward returns a creature destroyed this turn")
                .interaction(&[Card::LightningBolt, Card::WhiteKnight])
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
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::WhiteKnight,
                    ],
                )
                .hand(P0, &[Card::LightningBolt, Card::FaithsReward])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::LightningBolt),
                    Action::choose(P0, DecisionKind::Target, Card::WhiteKnight),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::FaithsReward),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::WhiteKnight,
                        count: 1,
                    }),
                ]),
        ];
}
