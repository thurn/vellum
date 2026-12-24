// Generated from the card store by `just card header`: notes go below the end marker.
//! Fynn, the Fangbearer {1}{G}
//! Legendary Creature — Human Warrior, 1/3
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Whenever a creature you control with deathtouch deals combat damage to a player, that player
//! gets two poison counters. (A player with ten or more poison counters loses the game.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::FynnTheFangbearer
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Keywords(Keywords::DEATHTOUCH),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&add_player_counters(that_player(), CounterKind::Poison, 2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
