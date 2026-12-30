// Generated from the card store by `just card header`: notes go below the end marker.
//! Topography Tracker {2}{G}
//! Creature — Merfolk Scout, 2/2
//!
//! When this creature enters, create a Map token. (It's an artifact with "{1}, {T}, Sacrifice this
//! token: Target creature you control explores. Activate only as a sorcery.")
//! If a creature you control would explore, instead it explores, then it explores again.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MAP;

static YOURS: Filter = creature_you_control();

pub static CARD: CardDef = Printed::TopographyTracker
    .abilities(&[
        when_enters(&create_tokens(you(), &MAP, 1)),
        Ability::replacing(&Replacement::explores_twice(&YOURS)),
    ])
    .card()
    .creating(&[&MAP]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRACKER: &str = Card::TopographyTracker;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a creature that would explore explores twice")
                .interaction(&[Card::MerfolkBranchwalker])
                .battlefield(P0, &[TRACKER, Card::Forest, Card::Forest])
                .hand(P0, &[Card::MerfolkBranchwalker])
                .library(P0, &[Card::Island, Card::Plains, Card::Swamp])
                .actions(&[
                    ME.casts(Card::MerfolkBranchwalker),
                    Resolve,
                    Resolve,
                    ME.has_cards(Zone::Hand, 2),
                ]),
        ];
}
