// Generated from the card store by `just card header`: notes go below the end marker.
//! Phabine, Boss's Confidant {3}{R}{G}{W}
//! Legendary Creature — Cat Advisor, 3/6
//!
//! Creature tokens you control have haste.
//! Parley — At the beginning of combat on your turn, each player reveals the top card of their
//! library. For each land card revealed this way, you create a 1/1 green and white Citizen creature
//! token. Then creatures you control get +1/+1 until end of turn for each nonland card revealed
//! this way. Then each player draws a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::PhabineBosssConfidant
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                // Both counts are read before the draws, which make each card a new object.
                reveal(top_of_library(&Players::EachPlayer, 1)),
                create_tokens_arriving(you(), &CITIZEN, LAND_REVEALED_COUNT, Arrival::NONE),
                modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::plus_pt_by(
                        &NONLAND_REVEALED_COUNT,
                        &NONLAND_REVEALED_COUNT,
                    )],
                    Duration::EndOfTurn,
                ),
                draw(each_player(), 1),
            ]),
        ),
    ])
    .flavor_words(&[FlavorWord::new(1, "Parley")])
    .card()
    .creating(&[&CITIZEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PHABINE: &str = Card::PhabineBosssConfidant;
    const CITIZEN: &str = "Citizen Token";

    pub const SCENARIOS: &[Scenario] = &[
        // Two lands make two Citizens at once, and the one nonland card pumps them.
        Scenario::new("Phabine counts lands for tokens and nonland cards for the bonus")
            .seats(3)
            .battlefield(P0, &[PHABINE])
            .library(P0, &[Card::Forest, Card::Swamp])
            .library(P1, &[Card::Forest, Card::Swamp])
            .library(P2, &[Prop::GreenCreature, Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.controls(CITIZEN, 2),
                ME.token_pt(CITIZEN, 2, 2),
                ME.pt(PHABINE, 4, 7),
                ME.has(Zone::Hand, Card::Forest, 1),
                THEM.has(Zone::Hand, Card::Forest, 1),
                Player(P2).has(Zone::Hand, Prop::GreenCreature, 1),
            ]),
        Scenario::new("a player with an empty library reveals nothing for Phabine")
            .seats(3)
            .battlefield(P0, &[PHABINE])
            .library(P0, &[Card::Forest, Card::Swamp])
            .library(P1, &[Prop::GreenCreature, Card::Swamp])
            .library(P2, &[])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.controls(CITIZEN, 1),
                ME.token_pt(CITIZEN, 2, 2),
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
    ];
}
