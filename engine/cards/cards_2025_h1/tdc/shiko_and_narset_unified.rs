// Generated from the card store by `just card header`: notes go below the end marker.
//! Shiko and Narset, Unified {1}{U}{R}{W}
//! Legendary Creature — Human Spirit Dragon, 4/4
//!
//! Flying, vigilance
//! Flurry — Whenever you cast your second spell each turn, copy that spell if it targets a
//! permanent or player, and you may choose new targets for the copy. If you don't copy a spell this
//! way, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShikoAndNarsetUnified
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&if_else(
        Condition::Is(
            Objects::TriggeredOn,
            Filter::Targets {
                what: &Recipients::Both(Players::EachPlayer, permanents(Filter::Any)),
                only: false,
            },
        ),
        &copy_spell(Objects::TriggeredOn),
        &draw(you(), 1),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Flurry")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
