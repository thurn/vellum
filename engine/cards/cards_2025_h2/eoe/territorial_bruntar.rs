// Generated from the card store by `just card header`: notes go below the end marker.
//! Territorial Bruntar {4}{R}{R}
//! Creature — Beast, 6/6
//!
//! Reach
//! Landfall — Whenever a land you control enters, exile cards from the top of your library until
//! you exile a nonland card. You may cast that card this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerritorialBruntar
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .landfall()
    .effect(&Effect::ExileUntil {
        player: Players::You,
        matching: ExileMatch::Card {
            filter: nonland(),
            below: None,
        },
        when_found: &permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.worded_this_turn(),
        ),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Territorial Bruntar finds Lightning Bolt past the lands on landfall")
                .interaction(&[Card::LightningBolt])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::TerritorialBruntar])
                .hand(P0, &[Card::Mountain])
                .library(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::LightningBolt,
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
                    Action::PlayLand {
                        player: P0,
                        card: Card::Mountain,
                    },
                    Action::cast(P0, Card::LightningBolt),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Mountain,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Mountain,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::Forest),
                        count: 8,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 17,
                    }),
                ]),
        ];
}
