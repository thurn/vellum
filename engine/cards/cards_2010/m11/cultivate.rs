// Generated from the card store by `just card header`: notes go below the end marker.
//! Cultivate {2}{G}
//! Sorcery
//!
//! Search your library for up to two basic land cards, reveal those cards, put one onto the
//! battlefield tapped and the other into your hand, then shuffle.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cultivate
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::Fixed(2),
        found: Found::Split {
            first: PutTo::Battlefield { tapped: true },
            rest: PutTo::Hand { reveal: true },
        },
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CULTIVATE: &str = Card::Cultivate;

    const fn cast_cultivate(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Forest; 3])
            .hand(P0, &[CULTIVATE])
    }

    pub const SCENARIOS: &[Scenario] = &[
        cast_cultivate(
            "Two basic lands found put one onto the battlefield tapped and the other into hand",
        )
        .library(
            P0,
            &[
                Card::Island,
                Card::Mountain,
                Card::Plains,
                Prop::NonbasicLand,
            ],
        )
        .actions(&[
            ME.casts(CULTIVATE),
            Resolve,
            ME.picks_up_to(Card::Island),
            ME.picks_up_to(Card::Mountain),
            ME.picks(Card::Island),
            ME.controls(Card::Island, 1),
            ME.tapped(Card::Island, 1),
            ME.has(Zone::Hand, Card::Mountain, 1),
        ]),
        cast_cultivate("One basic land found goes onto the battlefield tapped")
            .library(P0, &[Card::Island, Prop::NonbasicLand])
            .actions(&[
                ME.casts(CULTIVATE),
                Resolve,
                ME.picks_up_to(Card::Island),
                ME.controls(Card::Island, 1),
                ME.tapped(Card::Island, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        cast_cultivate("Finding no basic lands shuffles only")
            .library(P0, &[Prop::NonbasicLand, Prop::Instant])
            .actions(&[
                ME.casts(CULTIVATE),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                ME.controls(Card::Forest, 3),
                ME.has_cards(Zone::Library, 2),
            ]),
    ];
}
