// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Crescendo {3}{G}
//! Sorcery
//!
//! Search your library for a basic land card and put it onto the battlefield tapped. Search your
//! library and graveyard for a card named Nissa, Nature's Artisan, reveal it, put it into your
//! hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NISSA: &str = "Nissa, Nature's Artisan";

pub static CARD: CardDef = Printed::VerdantCrescendo
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTappedWithoutShuffle,
        ),
        Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named(NISSA),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: false,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CRESCENDO: &str = Card::VerdantCrescendo;
    const FORESTS: &[&str] = &[Card::Forest; 4];

    const NISSA: &str = Card::NissaNaturesArtisan;

    pub const SCENARIOS: &[Scenario] = &[
        // Both searches find their card: the land enters tapped, and Nissa goes to the hand.
        Scenario::new("Verdant Crescendo finds a basic land and Nissa in the library")
            .interaction(&[NISSA])
            .battlefield(P0, FORESTS)
            .hand(P0, &[CRESCENDO, Card::Island])
            .library(P0, &[Card::Plains, NISSA, Prop::Instant])
            .actions(&[
                ME.casts(CRESCENDO),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.picks_up_to(NISSA),
                ME.controls(Card::Plains, 1),
                ME.has(Zone::Hand, NISSA, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
        // The second search looks in the graveyard too, and the library is shuffled even
        // though Nissa was not in it.
        Scenario::new("Verdant Crescendo returns Nissa from the graveyard")
            .interaction(&[NISSA])
            .battlefield(P0, FORESTS)
            .hand(P0, &[CRESCENDO, Card::Island])
            .graveyard(P0, &[NISSA])
            .library(P0, &[Card::Plains, Prop::Instant])
            .actions(&[
                ME.casts(CRESCENDO),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.picks_up_to(NISSA),
                ME.controls(Card::Plains, 1),
                ME.has(Zone::Hand, NISSA, 1),
                ME.has(Zone::Graveyard, NISSA, 0),
                ME.has_cards(Zone::Library, 1),
            ]),
        // The basic land enters tapped. With no Nissa to find, the library is still
        // shuffled and the hand gets nothing.
        Scenario::new("Verdant Crescendo with no Nissa gets only the tapped basic land")
            .battlefield(P0, FORESTS)
            .hand(P0, &[CRESCENDO, Card::Island])
            .graveyard(P0, &[Prop::Planeswalker])
            .library(P0, &[Card::Plains, Prop::Planeswalker])
            .actions(&[
                ME.casts(CRESCENDO),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.controls(Card::Plains, 1),
                ME.has_cards(Zone::Hand, 1),
                ME.has_cards(Zone::Library, 1),
                ME.has(Zone::Graveyard, Prop::Planeswalker, 1),
            ]),
        // A search of a library with no basic land in it finds nothing.
        Scenario::new(
            "Verdant Crescendo with no basic land in the library puts none onto the battlefield",
        )
        .battlefield(P0, FORESTS)
        .hand(P0, &[CRESCENDO, Card::Island])
        .library(P0, &[Prop::Planeswalker, Prop::Instant])
        .actions(&[
            ME.casts(CRESCENDO),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.has_cards(Zone::Library, 2),
            ME.has(Zone::Graveyard, CRESCENDO, 1),
        ]),
    ];
}
