// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Librarian {1}{R}
//! Creature — Orc, 1/1
//!
//! {R}, {T}: Look at the top eight cards of your library. Exile four of them at random, then put
//! the rest on top of your library in any order.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOP: Objects = top_of_library(&Players::You, 8);

pub static CARD: CardDef = Printed::OrcishLibrarian
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP])).effect(&sequence(&[
            look_at(you(), TOP),
            choose_random_up_to(TOP, Amount::Fixed(4)),
            exile(those()),
            // Only the other four of the eight remain on top, or the whole library if it is
            // smaller than that.
            reorder_top(you(), 4),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Orcish Librarian exiles four of eight and keeps the rest on top")
            .battlefield(P0, &[Card::OrcishLibrarian, Card::Mountain])
            .library(
                P0,
                &[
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
            .actions(&[
                ME.activates(Card::OrcishLibrarian, 0),
                Resolve,
                ME.has(Zone::Exile, Card::Island, 4),
                ME.has_cards(Zone::Library, 6),
            ]),
        Scenario::new("Orcish Librarian with a short library still exiles four")
            .battlefield(P0, &[Card::OrcishLibrarian, Card::Mountain])
            .library(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.activates(Card::OrcishLibrarian, 0),
                Resolve,
                ME.has(Zone::Exile, Card::Island, 4),
                ME.has_cards(Zone::Library, 1),
            ]),
    ];
}
