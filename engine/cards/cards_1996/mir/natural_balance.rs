// Generated from the card store by `just card header`: notes go below the end marker.
//! Natural Balance {2}{G}{G}
//! Sorcery
//!
//! Each player who controls six or more lands chooses five lands they control and sacrifices the
//! rest. Each player who controls four or fewer lands may search their library for up to X basic
//! land cards and put them onto the battlefield, where X is five minus the number of lands they
//! control. Then each player who searched their library this way shuffles.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each player who controls six or more lands".
const SIX_OR_MORE: Players = Players::Who(
    &Players::EachPlayer,
    &Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            land(),
            Filter::Whose(&Players::You),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(6),
    ),
);

/// "Each player who controls four or fewer lands".
const SHORT_OF_LANDS: Players = Players::Who(
    &Players::EachPlayer,
    &Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            land(),
            Filter::Whose(&Players::You),
        ]))),
        Comparison::AtMost,
        Amount::Fixed(4),
    ),
);

/// "Five minus the number of lands they control".
const X: Amount = Amount::Difference(
    &Amount::Fixed(5),
    &Amount::Count(&permanents_controlled_by(&Players::ThatPlayer, land())),
);

pub static CARD: CardDef = Printed::NaturalBalance
    .abilities(&[Ability::spell().effect(&sequence(&[
        keep_amount_and_sacrifice_rest(SIX_OR_MORE, land(), Amount::Fixed(5)),
        for_each_player(
            SHORT_OF_LANDS,
            &may(
                that_player(),
                &Effect::Search {
                    player: that_player(),
                    filter: Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]),
                    count: X,
                    found: Found::OntoBattlefield,
                },
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Exactly five lands does nothing. Three lands searches for up to two, and may find one.
        Scenario::new("Natural Balance lets the player short of lands find fewer than X")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Card::NaturalBalance])
            .library(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.casts(Card::NaturalBalance),
                Resolve,
                THEM.yes(),
                THEM.picks_up_to(Card::Swamp),
                THEM.done_picking(),
                THEM.controls(Card::Swamp, 1),
                THEM.controls(Card::Island, 3),
                ME.controls(Card::Forest, 5),
            ]),
    ];
}
