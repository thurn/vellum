// Generated from the card store by `just card header`: notes go below the end marker.
//! Engulfing Slagwurm {5}{G}{G}
//! Creature — Wurm, 7/7
//!
//! Whenever this creature blocks or becomes blocked by a creature, destroy that creature. You gain
//! life equal to that creature's toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EngulfingSlagwurm
    .abilities(&[Ability::triggered(
        &const { Trigger::blocks_or_becomes_blocked_by(&const { creature() }) },
    )
    .effect(&sequence(&[
        destroy(that_card()),
        Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(that_card()),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
