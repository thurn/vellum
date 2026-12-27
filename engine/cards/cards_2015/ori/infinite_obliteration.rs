// Generated from the card store by `just card header`: notes go below the end marker.
//! Infinite Obliteration {1}{B}{B}
//! Sorcery
//!
//! Choose a creature card name. Search target opponent's graveyard, hand, and library for any
//! number of cards with that name and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE: Filter = Filter::Types(Types::CREATURE);

pub static CARD: CardDef = Printed::InfiniteObliteration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_name_among(you(), &CREATURE),
            search_zones(
                you(),
                &target_player(),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::Chosen(ChosenKind::CardName),
                Found::Exile,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Infinite Obliteration exiles matching creatures from target opponent's graveyard, hand, and library",
        )
        .battlefield(P0, &[Card::Swamp; 3])
        .hand(P0, &[Card::InfiniteObliteration])
        .graveyard(P1, &[Card::RuneclawBear])
        .hand(P1, &[Card::RuneclawBear])
        .library(P1, &[Card::RuneclawBear, Card::Forest])
        .battlefield(P1, &[Card::RuneclawBear])
        .actions(&[
            ME.casts(Card::InfiniteObliteration),
            Resolve,
            ME.chooses_named(Card::RuneclawBear),
            ME.picks_up_to(Card::RuneclawBear),
            ME.picks_up_to(Card::RuneclawBear),
            ME.picks_up_to(Card::RuneclawBear),
            THEM.has(Zone::Exile, Card::RuneclawBear, 3),
            THEM.controls(Card::RuneclawBear, 1),
            THEM.has(Zone::Hand, Card::Forest, 1),
        ]),
        Scenario::new("Infinite Obliteration can choose zero matching cards")
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(P0, &[Card::InfiniteObliteration])
            .hand(P1, &[Card::RuneclawBear])
            .library(P1, &[Card::Forest])
            .actions(&[
                ME.casts(Card::InfiniteObliteration),
                Resolve,
                ME.chooses_named(Card::RuneclawBear),
                ME.done_picking(),
                THEM.has(Zone::Hand, Card::RuneclawBear, 1),
                THEM.has(Zone::Exile, Card::RuneclawBear, 0),
            ]),
        Scenario::new("Infinite Obliteration can target an opponent other than the next seat")
            .seats(3)
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(P0, &[Card::InfiniteObliteration])
            .hand(P1, &[Card::RuneclawBear])
            .library(P1, &[Card::Forest])
            .hand(P2, &[Card::RuneclawBear])
            .library(P2, &[Card::RuneclawBear, Card::Forest])
            .actions(&[
                ME.casts(Card::InfiniteObliteration),
                ME.targets_player(Player(P2)),
                Resolve,
                ME.chooses_named(Card::RuneclawBear),
                ME.picks_up_to(Card::RuneclawBear),
                ME.picks_up_to(Card::RuneclawBear),
                Player(P2).has(Zone::Exile, Card::RuneclawBear, 2),
                THEM.has(Zone::Hand, Card::RuneclawBear, 1),
            ]),
    ];
}
