// Generated from the card store by `just card header`: notes go below the end marker.
//! Scholarship Sponsor {3}{W}
//! Creature — Human Advisor, 3/3
//!
//! When this creature enters, each player who controls fewer lands than the player who controls the
//! most lands searches their library for a number of basic land cards less than or equal to the
//! difference, puts those cards onto the battlefield tapped, then shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LANDS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
]));

/// "The number of lands controlled by the player who controls the most."
static MOST: Amount = Amount::Most(Players::EachPlayer, &Amount::Count(&LANDS));

static BEHIND: Condition = Condition::Compare(Amount::Count(&LANDS), Comparison::LessThan, MOST);

pub static CARD: CardDef = Printed::ScholarshipSponsor
    .abilities(&[when_enters(&for_each_player(
        Players::Who(&Players::EachPlayer, &BEHIND),
        &Effect::Search {
            player: that_player(),
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Difference(
                &MOST,
                &Amount::Most(Players::ThatPlayer, &Amount::Count(&LANDS)),
            ),
            found: Found::OntoBattlefieldTapped,
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPONSOR: &str = Card::ScholarshipSponsor;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A player with as many lands as anyone never searches")
                .battlefield(
                    P0,
                    &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
                )
                .battlefield(
                    P1,
                    &[Card::Forest, Card::Forest, Card::Forest, Card::Forest],
                )
                .hand(P0, &[SPONSOR])
                .library(P0, &[Card::Island])
                .library(P1, &[Card::Island])
                .actions(&[
                    ME.casts(SPONSOR),
                    Resolve,
                    Resolve,
                    ME.has(Zone::Library, Card::Island, 1),
                    THEM.has(Zone::Library, Card::Island, 1),
                    ME.controls(Card::Island, 0),
                    THEM.controls(Card::Island, 0),
                ]),
        ];
}
