// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraven the Hunter {1}{B}{G}
//! Legendary Creature — Human Warrior Villain, 4/3
//!
//! Trample
//! Whenever a creature an opponent controls with the greatest power among creatures that player
//! controls dies, draw a card and put a +1/+1 counter on Kraven the Hunter.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KravenTheHunter
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Dies,
        vellum_card::Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
            Filter::GreatestOfController(Stat::Power, Types::CREATURE),
        ])),
    ))
    .effect(&sequence(&[
        draw(you(), 1),
        add_counters(this(), CounterKind::PlusOne, 1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Fell destroys Kraven the Hunter's victim without Kraven dealing damage")
                .interaction(&[Card::Fell])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &["Kraven the Hunter", "Swamp", "Swamp"])
                .hand(P0, &["Fell"])
                .library(P0, &["Island"; 20])
                .battlefield(P1, &["Balduvian Bears"])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::cast(P0, "Fell"),
                    Action::choose(P0, DecisionKind::Target, "Balduvian Bears"),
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
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Kraven the Hunter",
                        token: false,
                        power: 5,
                        toughness: 4,
                    }),
                ]),
        ];
}
