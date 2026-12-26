// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning-Rune Demon {4}{B}{B}
//! Creature — Demon Berserker, 6/6
//!
//! Flying
//! When this creature enters, you may search your library for exactly two cards not named
//! Burning-Rune Demon that have different names. If you do, reveal those cards. An opponent chooses
//! one of them. Put the chosen card into your hand and the other into your graveyard, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningRuneDemon
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&may(
        you(),
        &Effect::Search {
            player: you(),
            filter: Filter::Not(&Filter::Named(Card::BurningRuneDemon)),
            count: Amount::Fixed(2),
            found: Found::DifferentNamesOpponentSplitToHand,
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEMON: &str = Card::BurningRuneDemon;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const LANDS: &[&str] = &[
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an opponent chooses which of the two cards goes to hand")
            .interaction(&[GIANT])
            .hand(P0, &[DEMON])
            .battlefield(P0, LANDS)
            .library(P0, &[BEARS, GIANT, DEMON])
            .actions(&[
                ME.casts(DEMON),
                Resolve,
                Resolve,
                ME.yes(),
                // The second card is the only one with another name, so it is found too.
                ME.picks_up_to(BEARS),
                THEM.picks(GIANT),
                ME.has(Zone::Hand, GIANT, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
        // "Exactly two cards" with different names: with one name there is nothing to find.
        Scenario::new("cards of one name only are not found")
            .hand(P0, &[DEMON])
            .battlefield(P0, LANDS)
            .library(P0, &[BEARS, BEARS, DEMON])
            .actions(&[
                ME.casts(DEMON),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, BEARS, 0),
                ME.has(Zone::Graveyard, BEARS, 0),
            ]),
    ];
}
