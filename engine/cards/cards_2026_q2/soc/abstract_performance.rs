// Generated from the card store by `just card header`: notes go below the end marker.
//! Abstract Performance {5}{U}
//! Sorcery
//!
//! Exile the top four cards of your library in a face-down pile, then exile the top four cards of
//! your library in a face-up pile. An opponent chooses one of those piles. Put that pile into your
//! graveyard. Look at the cards in the other pile. You may cast a spell from among them without
//! paying its mana cost. Put the rest into your hand.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAST_AND_TAKE: Effect = sequence(&[
    may_cast_free(you(), those()),
    return_to_hand(exiled_with_this()),
]);

pub static CARD: CardDef = Printed::AbstractPerformance
    .abilities(&[
        Ability::spell().effect(&Effect::Choice(ChoiceEffect::ExilePiles {
            down: 4,
            up: 4,
            then: &CAST_AND_TAKE,
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::AbstractPerformance;
    const BASE: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .hand(P0, &[SPELL]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Abstract Performance: opponent sends face-down pile to graveyard")
            .library(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.has(Zone::Graveyard, Card::Plains, 4),
                ME.has(Zone::Hand, Card::Island, 4),
            ]),
        BASE.titled("Abstract Performance: short library leaves face-up pile empty")
            .library(P0, &[Card::Plains, Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.has(Zone::Graveyard, Card::Plains, 3),
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Exile, 0),
            ]),
    ];
}
