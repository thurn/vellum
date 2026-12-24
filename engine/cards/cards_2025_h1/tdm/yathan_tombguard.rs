// Generated from the card store by `just card header`: notes go below the end marker.
//! Yathan Tombguard {2}{B}
//! Creature — Human Warrior, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever a creature you control with a counter on it deals combat damage to a player, you draw a
//! card and you lose 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::YathanTombguard
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_any_counter(),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
