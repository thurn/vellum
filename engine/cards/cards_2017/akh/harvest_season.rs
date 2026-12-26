// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvest Season {2}{G}
//! Sorcery
//!
//! Search your library for up to X basic land cards, where X is the number of tapped creatures you
//! control, put those cards onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarvestSeason
    .abilities(&[Ability::spell().where_x().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Tapped,
        ]))),
        found: Found::OntoBattlefieldTapped,
    })])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Harvest Season shuffles with no tapped creatures")
            .interaction(&[Card::CosisTrickster])
            .battlefield(P0, &[Card::Forest; 3])
            .battlefield(P1, &[Card::CosisTrickster])
            .hand(P0, &[Card::HarvestSeason])
            .library(P0, &[Card::Mountain, Card::Swamp])
            .actions(&[
                ME.casts(Card::HarvestSeason),
                Resolve,
                stack(1),
                ME.has_cards(Zone::Library, 2),
            ]),
        Scenario::new("Harvest Season searches with no tapped creatures")
            .interaction(&[Card::ArchivistOfOghma])
            .battlefield(P0, &[Card::Forest; 3])
            .battlefield(P1, &[Card::ArchivistOfOghma])
            .hand(P0, &[Card::HarvestSeason])
            .library(P0, &[Card::Mountain, Card::Swamp])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.casts(Card::HarvestSeason),
                Resolve,
                Resolve,
                THEM.life(21),
            ]),
    ];
}
