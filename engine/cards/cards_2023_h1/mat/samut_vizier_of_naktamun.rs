// Generated from the card store by `just card header`: notes go below the end marker.
//! Samut, Vizier of Naktamun {1}{R}{G}
//! Legendary Creature — Human Warrior Cleric, 2/3
//!
//! First strike, vigilance, haste
//! Whenever a creature you control deals combat damage to a player, if that creature entered this
//! turn, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SamutVizierOfNaktamun
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::VIGILANCE)
            .union(Keywords::HASTE),
    )
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::EnteredThisTurn,
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
