// Generated from the card store by `just card header`: notes go below the end marker.
//! Descendants' Fury {3}{R}
//! Enchantment
//!
//! Whenever one or more creatures you control deal combat damage to a player, you may sacrifice one
//! of them. If you do, reveal cards from the top of your library until you reveal a creature card
//! that shares a creature type with the sacrificed creature. Put that card onto the battlefield and
//! the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DescendantsFury
    .abilities(&[Ability::triggered(&Trigger::combat_damage_batch(
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Players::EachPlayer,
    ))
    .effect(&Effect::Choice(ChoiceEffect::SacrificeFromHitThenReveal))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
