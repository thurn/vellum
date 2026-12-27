// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Summons {1}{W}
//! Sorcery
//!
//! Manifest the top card of your library. (Put it onto the battlefield face down as a 2/2 creature.
//! Turn it face up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulSummons
    .abilities(&[Ability::spell().effect(&Effect::manifest_top(&Players::You, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("With an empty library, nothing is manifested")
                .hand(P0, &[Card::SoulSummons])
                .battlefield(P0, &[Card::Plains, Card::Plains])
                .library(P0, &[])
                .actions(&[
                    ME.casts(Card::SoulSummons),
                    Resolve,
                    ME.has(Zone::Graveyard, Card::SoulSummons, 1),
                    stack(0),
                ]),
        ];
}
