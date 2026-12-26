// Generated from the card store by `just card header`: notes go below the end marker.
//! Embodiment of Agonies {1}{B}{B}
//! Creature — Demon, 0/0
//!
//! Flying, deathtouch
//! This creature enters with a +1/+1 counter on it for each different mana cost among nonland cards
//! in your graveyard. (For example, {2}{B} and {1}{B}{B} are different mana costs.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmbodimentOfAgonies
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Distinct(
            Quality::ManaCost,
            &cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Not(&Filter::Types(Types::LAND)),
            ),
        ),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EMBODIMENT: &str = Card::EmbodimentOfAgonies;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        // Two Counterspells share a cost, a Forest has none, and {G} and {2} are two more.
        Scenario::new("Embodiment of Agonies counts each mana cost in the graveyard once")
            .interaction(&[Card::LlanowarElves, Card::GoldMyr])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
            .hand(P0, &[EMBODIMENT])
            .graveyard(
                P0,
                &[
                    Card::Counterspell,
                    Card::Counterspell,
                    Card::LlanowarElves,
                    Card::GoldMyr,
                    Card::Forest,
                ],
            )
            .actions(&[ME.casts(EMBODIMENT), Resolve, ME.pt(EMBODIMENT, 3, 3)]),
    ];
}
