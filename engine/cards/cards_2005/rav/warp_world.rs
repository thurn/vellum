// Generated from the card store by `just card header`: notes go below the end marker.
//! Warp World {5}{R}{R}{R}
//! Sorcery
//!
//! Each player shuffles all permanents they own into their library, then reveals that many cards
//! from the top of their library. Each player puts all artifact, creature, and land cards revealed
//! this way onto the battlefield, then does the same for enchantment cards, then puts all cards
//! revealed this way that weren't put onto the battlefield on the bottom of their library.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The cards revealed this way that are still in a library.
static REVEALED: Objects = Objects::RevealedBy(&Players::EachPlayer);

pub static CARD: CardDef = Printed::WarpWorld
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ShuffleTogether {
            players: each_player(),
            cards: permanents(Filter::Any),
        },
        for_each_player(
            each_player(),
            &reveal(Objects::LibraryTop {
                players: &Players::ThatPlayer,
                count: &Amount::ShuffledFor(Players::ThatPlayer),
            }),
        ),
        // One that enters is a new object, so it is no longer among those revealed.
        return_to_battlefield(Objects::Matching(
            &REVEALED,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ]),
        )),
        return_to_battlefield(Objects::Matching(
            &REVEALED,
            Filter::Types(Types::ENCHANTMENT),
        )),
        put_into_library(REVEALED, LibraryPosition::BottomAnyOrder),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Every card their owners shuffle is a permanent, so all of them come back. Pacifism
        // enters after the creature, and so has something to enchant.
        Scenario::new("Warp World puts creatures down before the enchantments that enchant them")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .library(P0, &[])
            .library(P1, &[])
            .hand(P0, &[Card::Pacifism, Card::WarpWorld])
            .battlefield(P1, &[Card::Watchwolf])
            .interaction(&[Card::Pacifism])
            .actions(&[
                ME.casts(Card::Pacifism),
                Resolve,
                ME.casts(Card::WarpWorld),
                Resolve,
                ME.has(Zone::Battlefield, Card::Pacifism, 1),
                ME.has(Zone::Battlefield, Card::Mountain, 8),
                THEM.has(Zone::Battlefield, Card::Watchwolf, 1),
                ME.has_cards(Zone::Library, 0),
            ]),
        // A token counts for the cards revealed and never returns. The one card revealed is no
        // permanent, so it goes to the bottom of the library.
        Scenario::new("Warp World counts a token and bottoms an instant revealed for it")
            .battlefield(P0, &[Card::Mountain; 8])
            .library(P0, &[])
            .hand(P0, &[Card::WarpWorld])
            .hand(P1, &[Card::MasterOfTheWildHunt])
            .permanents(P1, &[Permanent::token("Wolf Token")])
            .library(P1, &[Card::Counterspell])
            .interaction(&[Card::MasterOfTheWildHunt, "Wolf Token"])
            .actions(&[
                ME.casts(Card::WarpWorld),
                Resolve,
                ME.has(Zone::Battlefield, Card::Mountain, 8),
                THEM.has(Zone::Battlefield, "Wolf Token", 0),
                THEM.has_cards(Zone::Library, 1),
                THEM.has_cards(Zone::Graveyard, 0),
            ]),
    ];
}
