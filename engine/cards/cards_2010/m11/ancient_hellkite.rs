// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Hellkite {4}{R}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Flying
//! {R}: This creature deals 1 damage to target creature defending player controls. Activate only if
//! this creature is attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .only_if(&Condition::Is(this(), Filter::Attacking))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::DefendingPlayer),
        ])))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
