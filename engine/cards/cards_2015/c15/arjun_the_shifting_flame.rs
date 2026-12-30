// Generated from the card store by `just card header`: notes go below the end marker.
//! Arjun, the Shifting Flame {4}{U}{R}
//! Legendary Creature — Sphinx Wizard, 5/5
//!
//! Flying
//! Whenever you cast a spell, put the cards in your hand on the bottom of your library in any
//! order, then draw that many cards.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArjunTheShiftingFlame
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&sequence(&[
            put_into_library(hand_of(&Players::You), LibraryPosition::BottomAnyOrder),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
