// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror of Fate {5}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Choose up to seven face-up exiled cards you own. Exile all the
//! cards from your library, then put the chosen cards on top of your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MY_LIBRARY: Objects = Objects::CardsIn {
    players: &Players::You,
    zones: &[Zone::Library],
};

pub static CARD: CardDef = Printed::MirrorOfFate
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[
                Effect::ChooseCards {
                    player: you(),
                    among: Objects::All {
                        zone: Zone::Exile,
                        filter: Filter::All(&[
                            Filter::Owned(&Players::You),
                            Filter::Not(&Filter::FaceDown),
                        ]),
                    },
                    count: Amount::Fixed(7),
                    limit: PickLimit::UpTo,
                    prompt: Prompt::new(Purpose::Choose),
                },
                // The chosen cards go on top first and the rest of the library is exiled from
                // under them, which leaves what exiling the library first would.
                put_into_library(those(), LibraryPosition::TopAnyOrder),
                exile(except_those(&MY_LIBRARY)),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // One of two exiled cards is chosen and the three cards of the library are exiled, so
        // the library is exactly the one chosen.
        Scenario::new("Mirror of Fate swaps the library for chosen exiled cards")
            .battlefield(P0, &[Card::MirrorOfFate])
            .exile(P0, &[Card::Counterspell, Card::Plains])
            .library(P0, &[Card::Island, Card::Island, Card::Tundra])
            .actions(&[
                ME.activates(Card::MirrorOfFate, 0),
                Resolve,
                ME.picks_up_to(Card::Counterspell),
                ME.done_picking(),
                ME.library_top(&[Card::Counterspell]),
                ME.has_cards(Zone::Library, 1),
                ME.has(Zone::Exile, Card::Plains, 1),
                ME.has(Zone::Exile, Card::Island, 2),
                ME.has(Zone::Exile, Card::Tundra, 1),
                ME.has(Zone::Graveyard, Card::MirrorOfFate, 1),
            ]),
        // Choosing none still exiles the library.
        Scenario::new("Mirror of Fate with no card chosen empties the library")
            .battlefield(P0, &[Card::MirrorOfFate])
            .exile(P0, &[Card::Counterspell])
            .library(P0, &[Card::Island, Card::Tundra])
            .actions(&[
                ME.activates(Card::MirrorOfFate, 0),
                Resolve,
                ME.done_picking(),
                ME.has_cards(Zone::Library, 0),
                ME.has(Zone::Exile, Card::Counterspell, 1),
                ME.has(Zone::Exile, Card::Island, 1),
                ME.has(Zone::Exile, Card::Tundra, 1),
            ]),
    ];
}
