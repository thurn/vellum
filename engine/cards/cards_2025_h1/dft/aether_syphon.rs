// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Syphon {1}{U}{U}
//! Artifact
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! {2}, {T}: Draw a card.
//! Max speed — Whenever you draw a card, each opponent mills two cards. (Each opponent puts the top
//! two cards of their library into their graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherSyphon
    .abilities(&[
        Ability::start_your_engines(),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&draw(you(), 1)),
        Ability::max_speed(
            Ability::triggered(&Trigger::draws(Players::You)).effect(&mill(each_opponent(), 2)),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
