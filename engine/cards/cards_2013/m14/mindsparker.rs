// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindsparker {1}{R}{R}
//! Creature — Elemental, 3/2
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! Whenever an opponent casts a white or blue instant or sorcery spell, this creature deals 2
//! damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WHITE_OR_BLUE_INSTANT_OR_SORCERY: Filter = Filter::All(&[
    instant_or_sorcery(),
    Filter::Colors(Colors::WHITE.union(Colors::BLUE)),
]);

pub static CARD: CardDef = Printed::Mindsparker
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        WHITE_OR_BLUE_INSTANT_OR_SORCERY,
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Players(that_player()),
        amount: Amount::Fixed(2),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
