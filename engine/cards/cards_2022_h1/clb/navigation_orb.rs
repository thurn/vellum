// Generated from the card store by `just card header`: notes go below the end marker.
//! Navigation Orb {3}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Search your library for up to two basic land cards and/or
//! Gate cards, reveal those cards, put one onto the battlefield tapped and the other into your
//! hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NavigationOrb
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &Effect::Search {
                player: Players::You,
                filter: Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Filter::Subtype(Subtype::Gate),
                ]),
                count: Amount::Fixed(2),
                found: Found::Split {
                    first: PutTo::Battlefield { tapped: true },
                    rest: PutTo::Hand { reveal: true },
                },
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ORB: &str = Card::NavigationOrb;
    const GATE: &str = Card::AzoriusGuildgate;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Navigation Orb finds a Gate and a basic land and divides them")
            .interaction(&[GATE])
            .battlefield(P0, &[ORB, Card::Plains, Card::Plains])
            .library(P0, &[Card::Island, GATE, Prop::NonbasicLand])
            .actions(&[
                ME.activates(ORB, 0),
                Resolve,
                ME.picks_up_to(Card::Island),
                ME.picks_up_to(GATE),
                ME.picks(GATE),
                ME.controls(GATE, 1),
                ME.tapped(GATE, 1),
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
        Scenario::new("Navigation Orb with no card to find only shuffles")
            .battlefield(P0, &[ORB, Card::Plains, Card::Plains])
            .library(P0, &[Prop::NonbasicLand])
            .actions(&[
                ME.activates(ORB, 0),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Library, 1),
            ]),
    ];
}
