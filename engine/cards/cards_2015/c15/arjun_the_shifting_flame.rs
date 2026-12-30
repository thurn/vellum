// Generated from the card store by `just card header`: notes go below the end marker.
//! Arjun, the Shifting Flame {4}{U}{R}
//! Legendary Creature — Sphinx Wizard, 5/5
//!
//! Flying
//! Whenever you cast a spell, put the cards in your hand on the bottom of your library in any
//! order, then draw that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArjunTheShiftingFlame
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&sequence(&[
            put_into_library(hand_of(&Players::You), LibraryPosition::BottomAnyOrder),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARJUN: &str = Card::ArjunTheShiftingFlame;

    const fn cast_with_hand(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[ARJUN, Card::Plains])
            .hand(
                P0,
                &[Prop::Artifact, Card::Island, Card::Mountain, Card::Swamp],
            )
            .library(P0, &[Card::Forest])
    }

    pub const SCENARIOS: &[Scenario] = &[
        cast_with_hand("Arjun puts three cards on the bottom in the chosen order and draws three")
            .actions(&[
                ME.casts(Prop::Artifact),
                Resolve,
                ME.picks(Card::Island),
                ME.picks(Card::Mountain),
                ME.has_cards(Zone::Hand, 3),
                ME.library_top(&[Card::Swamp]),
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
        cast_with_hand("Arjun's other order leaves another card on the bottom").actions(&[
            ME.casts(Prop::Artifact),
            Resolve,
            ME.picks(Card::Swamp),
            ME.picks(Card::Mountain),
            ME.has_cards(Zone::Hand, 3),
            ME.library_top(&[Card::Island]),
        ]),
        Scenario::new("Arjun with an empty hand and library moves and draws nothing")
            .battlefield(P0, &[ARJUN, Card::Plains])
            .hand(P0, &[Prop::Artifact])
            .library(P0, &[])
            .actions(&[
                ME.casts(Prop::Artifact),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Library, 0),
            ]),
    ];
}
