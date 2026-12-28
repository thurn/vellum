// Generated from the card store by `just card header`: notes go below the end marker.
//! Bombur, Gentle Dreamer {2}{R}
//! Legendary Creature — Dwarf Bard, 5/3
//!
//! Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring
//! story for the rest of the game.)
//! Bombur doesn't untap during your untap step unless you have an enduring story.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BomburGentleDreamer
    .keywords(Keywords::STORIED)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UntapInUntapStep(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Holds(
        you(),
        vellum_card::PlayerDesignation::EnduringStory,
    )))])
    .card();
