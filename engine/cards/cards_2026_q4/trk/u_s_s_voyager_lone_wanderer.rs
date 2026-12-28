// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Voyager, Lone Wanderer {3}{G}
//! Legendary Artifact — Spacecraft, 3/3
//!
//! When U.S.S. Voyager enters, reveal cards from the top of your library until you reveal two land
//! cards. Put those land cards onto the battlefield tapped and the rest on the bottom of your
//! library in a random order.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
//! 8+ | Flying, vigilance
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::USSVoyagerLoneWanderer
    .abilities(&[
        when_enters(&reveal_until_then(
            you(),
            land(),
            &Revealed::new(
                PutTo::Battlefield { tapped: true },
                LibraryRest::Bottom(LibraryOrder::Random),
            )
            .matching(2),
        )),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Voyager puts the first two lands onto the battlefield tapped")
                .hand(P0, &[Card::USSVoyagerLoneWanderer])
                .battlefield(P0, &[Card::Forest; 4])
                .library(
                    P0,
                    &[
                        Prop::Vanilla,
                        Card::Mountain,
                        Prop::Instant,
                        Card::Mountain,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.casts(Card::USSVoyagerLoneWanderer),
                    Resolve,
                    Resolve,
                    ME.tapped(Card::Mountain, 2),
                    ME.has(Zone::Library, Prop::Vanilla, 1),
                    ME.has(Zone::Library, Card::Island, 1),
                ]),
        ];
}
