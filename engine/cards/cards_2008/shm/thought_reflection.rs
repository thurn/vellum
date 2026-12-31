// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Reflection {4}{U}{U}{U}
//! Enchantment
//!
//! If you would draw a card, draw two cards instead.
// End of the generated card header.
// Provisional (unread 8fcedb5a4203, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtReflection
    .abilities(&[Ability::replacing(&Replacement::draws(Players::You)).effect(&draw(you(), 2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ancient Excavation draws are doubled by Thought Reflection")
                .interaction(&[
                    Card::UndergroundSea,
                    Card::AncientExcavation,
                    Card::Shock,
                    Card::HealingSalve,
                    Card::GiantGrowth,
                ])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                        Card::ThoughtReflection,
                    ],
                )
                .hand(P0, &[Card::AncientExcavation, Card::Shock])
                .library(
                    P0,
                    &[
                        Card::GiantGrowth,
                        Card::HealingSalve,
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                    ],
                )
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::AncientExcavation),
                    Action::choose(P0, DecisionKind::ChooseObject, Card::Shock),
                    Action::choose(P0, DecisionKind::ChooseObject, Card::HealingSalve),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::AncientExcavation),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::Shock),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::HealingSalve),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: Some(Card::GiantGrowth),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 1,
                    }),
                ]),
        ];
}
