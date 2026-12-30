// Generated from the card store by `just card header`: notes go below the end marker.
//! From the Ashes {3}{R}
//! Sorcery
//!
//! Destroy all nonbasic lands. For each land destroyed this way, its controller may search their
//! library for a basic land card and put it onto the battlefield. Then each player who searched
//! their library this way shuffles.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]);

/// Only a player who lost a land searches, and so only they shuffle.
const REPLACE: Effect = for_each_player(
    each_player(),
    &if_then(
        Condition::Compare(
            Amount::ThoseOf(that_player()),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &may(
            that_player(),
            &Effect::Search {
                player: that_player(),
                filter: BASIC_LAND,
                count: Amount::ThoseOf(that_player()),
                found: Found::OntoBattlefield,
            },
        ),
    ),
);

pub static CARD: CardDef = Printed::FromTheAshes
    .abilities(&[
        Ability::spell().effect(&sequence(&[destroy(permanents(nonbasic_land())), REPLACE]))
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // P1 loses three lands and may find three basics; P0 lost none and does not search.
        Scenario::new("From the Ashes: a basic land for each nonbasic land destroyed")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::FromTheAshes])
            .battlefield(P1, &[Card::Tundra, Card::Tundra, Card::Tundra])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island, Card::Plains, Card::Swamp, Card::Forest])
            .actions(&[
                ME.casts(Card::FromTheAshes),
                Resolve,
                THEM.yes(),
                THEM.picks_up_to(Card::Island),
                THEM.picks_up_to(Card::Plains),
                THEM.picks_up_to(Card::Swamp),
                THEM.controls(Card::Tundra, 0),
                THEM.controls(Card::Island, 1),
                THEM.controls(Card::Plains, 1),
                THEM.controls(Card::Swamp, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
    ];
}
