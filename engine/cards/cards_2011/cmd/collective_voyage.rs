// Generated from the card store by `just card header`: notes go below the end marker.
//! Collective Voyage {G}
//! Sorcery
//!
//! Join forces — Starting with you, each player may pay any amount of mana. Each player searches
//! their library for up to X basic land cards, where X is the total amount of mana paid this way,
//! puts them onto the battlefield tapped, then shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollectiveVoyage
    .abilities(&[
        Ability::spell().effect(&Effect::join_mana(&for_each_player(
            each_player(),
            &Effect::Search {
                player: that_player(),
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                count: Amount::ThatMany,
                found: Found::OntoBattlefieldTapped,
            },
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Both players search for as many basic lands as both paid")
            .battlefield(P0, &[Card::Forest; 2])
            // A land in hand holds priority after the spell, before anyone untaps.
            .hand(P0, &[Card::CollectiveVoyage, Card::Wastes])
            .library(P0, &[Card::Plains, Card::Swamp, Card::Island])
            .battlefield(P1, &[Card::Mountain])
            .library(P1, &[Card::Mountain, Card::Forest])
            .actions(&[
                ME.casts(Card::CollectiveVoyage),
                Resolve,
                ME.chooses_number(1),
                THEM.chooses_number(1),
                ME.picks_up_to(Card::Plains),
                ME.picks_up_to(Card::Swamp),
                THEM.picks_up_to(Card::Mountain),
                THEM.picks_up_to(Card::Forest),
                ME.tapped(Card::Plains, 1),
                ME.tapped(Card::Swamp, 1),
                THEM.tapped(Card::Forest, 1),
                THEM.controls(Card::Mountain, 2),
            ]),
        Scenario::new("A total of zero puts no land onto the battlefield")
            .battlefield(P0, &[Card::Forest])
            // A land in hand holds priority after the spell, before anyone untaps.
            .hand(P0, &[Card::CollectiveVoyage, Card::Wastes])
            .library(P0, &[Card::Plains])
            .actions(&[
                ME.casts(Card::CollectiveVoyage),
                Resolve,
                ME.controls(Card::Plains, 0),
                ME.has(Zone::Library, Card::Plains, 1),
                stack(0),
            ]),
    ];
}
