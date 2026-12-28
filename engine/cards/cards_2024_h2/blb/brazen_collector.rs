// Generated from the card store by `just card header`: notes go below the end marker.
//! Brazen Collector {1}{R}
//! Creature — Raccoon Rogue, 2/1
//!
//! First strike
//! Whenever this creature attacks, add {R}. Until end of turn, you don't lose this mana as steps
//! and phases end.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrazenCollector
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&Effect::Mana(ManaGain::Kept {
            player: Players::You,
            color: ManaColor::Red,
            amount: Amount::Fixed(1),
            until: Duration::EndOfTurn,
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
