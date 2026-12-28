// Generated from the card store by `just card header`: notes go below the end marker.
//! Parallel Evolution {3}{G}{G}
//! Sorcery
//!
//! For each creature token on the battlefield, its controller creates a token that's a copy of that
//! creature.
//! Flashback {4}{G}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParallelEvolution
    .abilities(&[
        Ability::spell().effect(&create_copies_for_controllers(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Token,
        ])))),
    ])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{G}{G}{G}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("each player copies their own creature tokens")
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::GrizzlyBears,
                    ],
                )
                .permanents(P0, &[Permanent::token("Soldier Token")])
                .permanents(P1, &[Permanent::token("Soldier Token")])
                .hand(P0, &[Card::ParallelEvolution])
                .library(P0, &[Card::RaiseTheAlarm])
                .interaction(&[Card::RaiseTheAlarm, "Soldier Token"])
                .actions(&[
                    ME.casts(Card::ParallelEvolution),
                    Resolve,
                    ME.controls("Soldier Token", 2),
                    ME.controls(Card::GrizzlyBears, 1),
                    THEM.controls("Soldier Token", 2),
                ]),
        ];
}
