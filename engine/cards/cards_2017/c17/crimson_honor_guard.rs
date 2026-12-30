// Generated from the card store by `just card header`: notes go below the end marker.
//! Crimson Honor Guard {3}{R}{R}
//! Creature — Vampire Knight, 4/5
//!
//! Trample
//! At the beginning of each player's end step, this creature deals 4 damage to that player unless
//! they control a commander.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrimsonHonorGuard
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(&if_then(
            Condition::Not(&exists(&permanents(Filter::All(&[
                Filter::Commander,
                Filter::Whose(&ACTIVE_PLAYER),
            ])))),
            &Effect::DealDamage {
                to: Recipients::Players(Players::ThatPlayer),
                amount: Amount::Fixed(4),
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
