// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodshot Trainee {3}{R}
//! Creature — Goblin Warrior, 2/3
//!
//! {T}: This creature deals 4 damage to target creature. Activate only if this creature's power is
//! 4 or greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodshotTrainee
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::Is(this(), power_at_least(4)))
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
