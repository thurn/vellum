// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulgorger Orgg {3}{R}{R}
//! Creature — Nightmare Orgg, 6/6
//!
//! Trample
//! When this creature enters, you lose all but 1 life.
//! When this creature leaves the battlefield, you gain life equal to the life you lost when it
//! entered.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulgorgerOrgg
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
            Effect::LoseLife {
                player: Players::You,
                amount: Amount::Difference(&Amount::Life(Players::You), &Amount::Fixed(1)),
            },
            Effect::NoteLifeLost,
        ])),
        Ability::triggered(&Trigger::LEAVES).effect(&Effect::GainLinkedLife),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
